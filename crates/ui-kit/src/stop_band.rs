// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The band that reports the emergency stop and releases it (design system 16 §6).

mod compact;

use eframe::egui::Area;
use eframe::egui::Frame;
use eframe::egui::Id;
use eframe::egui::Layout;
use eframe::egui::Margin;
use eframe::egui::Order;
use eframe::egui::Rect;
use eframe::egui::ScrollArea;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::accesskit::Live;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::button::Button;
use crate::container::Container;
use crate::emergency_stop_control;
use crate::focus;
use crate::kit::Kit;
use crate::mark;
use crate::mark::Mark;
use crate::safety_row;
use crate::safety_row::Occupant;
use crate::safety_symbol::SafetySymbol;
use crate::text;

/// The part of the window's height that the lines about the backends take at most.
const LINES_PART: f32 = 0.25;

/// How far the stop has come at one backend.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StopProgress {
    /// It is not confirmed yet.
    Awaited,
    /// The backend has confirmed it.
    Confirmed,
    /// The backend does not confirm it.
    Lost,
}

/// What the band says about one backend.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StopLine {
    /// The backend and its state, as a sentence.
    pub text: String,
    /// The state behind the text.
    pub progress: StopProgress,
}

/// Whether the stop has come through at every backend.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StopOutcome {
    /// Every backend has confirmed it.
    Confirmed,
    /// At least one backend has not, so that trains may still run.
    Unconfirmed,
}

/// Reports an emergency stop across the window until the user releases it, and after the release
/// what is left to do.
#[derive(Clone, Copy, Debug)]
#[must_use = "a band does nothing until it is shown"]
pub struct StopBand<'a> {
    name: &'a str,
    title: &'a str,
    lines: &'a [StopLine],
    outcome: Option<(StopOutcome, &'a str)>,
    action: Option<Action<'a>>,
    compact: Option<compact::Labels<'a>>,
}

/// The button of the band.
#[derive(Clone, Copy, Debug)]
enum Action<'a> {
    /// Releases the stop.
    Release(&'a str),
    /// Closes what is left to say after the release.
    Close(&'a str),
}

/// Whether the band takes the focus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StopBandFocus {
    /// The focus stays where it is.
    #[default]
    Left,
    /// Its button takes it.
    Taken,
}

impl<'a> StopBand<'a> {
    /// A band called `name` that says `title` and `lines`.
    pub const fn new(name: &'a str, title: &'a str, lines: &'a [StopLine]) -> Self {
        Self {
            name,
            title,
            lines,
            outcome: None,
            action: None,
            compact: None,
        }
    }

    /// Shows the outcome below the title or as a pinned summary with scrollable details.
    pub const fn outcome(mut self, outcome: StopOutcome, text: &'a str) -> Self {
        self.outcome = Some((outcome, text));
        self
    }

    /// Adds the button that releases the stop, labelled `label`.
    pub const fn release(mut self, label: &'a str) -> Self {
        self.action = Some(Action::Release(label));
        self
    }

    /// Adds the button that closes the band after the release, labelled `label`.
    pub const fn close(mut self, label: &'a str) -> Self {
        self.action = Some(Action::Close(label));
        self
    }

    /// Supplies a fixed summary and a short action caption for a confined window.
    pub const fn compact_labels(
        mut self,
        status: &'a str,
        action: &'a str,
        details: &'a str,
    ) -> Self {
        self.compact = Some(compact::Labels {
            status,
            action,
            details,
        });
        self
    }

    /// Adds the band to `ui` over its whole width, above every dialog of the window, and returns
    /// whether the user activates its button.
    ///
    /// The focus then goes to the emergency-stop control.
    pub fn show(self, ui: &mut Ui, kit: &Kit, focus: StopBandFocus) -> bool {
        let id = Id::unique(("stop-band", ui.viewport_id()));
        let start = ui.cursor().min;
        let width = ui.available_width();
        let available = ui.available_height();
        let area = Area::new(id)
            .order(Order::TOP)
            .movable(false)
            .constrain(false)
            .fade_in(false)
            .fixed_pos(start)
            .show(ui, |ui| {
                ui.set_width(width);
                self.content(ui, kit, id, focus, available)
            });
        let height = area.response.rect.height();
        let place = Rect::from_min_size(start, vec2(width, height));
        ui.allocate_rect(place, Sense::hover());
        safety_row::occupy(ui, Occupant::Band, place);
        if area.inner {
            focus::go_to(ui, emergency_stop_control::id(ui));
        }
        area.inner
    }

    fn content(self, ui: &mut Ui, kit: &Kit, id: Id, focus: StopBandFocus, available: f32) -> bool {
        let gap = kit.length(LengthToken::Space2);
        let border = kit.stroke(LengthToken::StrokeFocus, ColourToken::StatusError);
        let button = match self.action {
            Some(Action::Release(label)) => Some(Button::new("release", label)),
            Some(Action::Close(label)) => Some(Button::new("close", label)),
            None => None,
        };
        let compact = button.and_then(|button| {
            self.compact
                .filter(|_| compact::needed(ui, kit, available, button))
        });
        let inset = if compact.is_some() {
            kit.length(LengthToken::Space1)
        } else {
            gap
        };
        let frame = Frame::NONE
            .fill(kit.colour(ColourToken::StopBandFill))
            .stroke(border)
            .inner_margin(Margin::from(inset));
        let band = Container {
            id,
            role: Role::Group,
            name: self.name,
        };
        let content = |ui: &mut Ui| {
            ui.spacing_mut().item_spacing = vec2(gap, gap);
            let Some(button) = button else {
                self.report(ui, kit, id);
                return false;
            };
            let caption = compact.map(|labels| labels.action);
            let visible = caption.map_or(button, |label| Button::new("caption", label));
            ui.horizontal_top(|ui| {
                let width = (ui.available_width() - gap - visible.width(ui, kit)).max(0.0);
                ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::default(), |ui| {
                    ui.set_width(width);
                    if let Some(labels) = compact {
                        self.summary(ui, kit, id, labels);
                    } else {
                        self.report(ui, kit, id);
                    }
                });
                if focus == StopBandFocus::Taken {
                    focus::move_to(ui, button.id(ui));
                }
                let response = match caption {
                    Some(text) => button.show_caption(ui, kit, text),
                    None => button.show_fixed(ui, kit),
                };
                // It appears where the button for the release was, under a pointer that may click
                // twice.
                let is_repeated = matches!(self.action, Some(Action::Close(_)))
                    && (response.double_clicked() || response.triple_clicked());
                response.clicked() && !is_repeated
            })
            .inner
        };
        let shown = frame.show(ui, |ui| band.show(ui, content));
        if let Some(ground) = kit.safety_surface(ColourToken::StatusError) {
            let width = kit.length(LengthToken::StrokeContrastBorder);
            let inside = shown.response.rect.shrink(border.width);
            ui.painter().rect_stroke(
                inside,
                0.0,
                (width, ground),
                eframe::egui::StrokeKind::Inside,
            );
        }
        shown.inner
    }

    fn heading(self, ui: &mut Ui, kit: &Kit, id: Id) {
        let title = id.with("title");
        let style = (TextToken::BodyStrong, ColourToken::StopBandText);
        let symbol = |ui: &Ui, place: Rect| {
            let size = LengthToken::SizeIcon;
            kit.protect(ui.painter(), place, ColourToken::StatusError);
            let colour = kit.colour(ColourToken::StatusError);
            SafetySymbol::Stop.paint(ui.painter(), kit, place.center(), size, colour);
        };
        with_symbol(ui, kit, symbol, |ui| {
            text::paragraph(ui, kit, title, self.title, style);
        });
        ui.accesskit_node_builder(title, |node| node.set_live(Live::Assertive));
        if let Some((outcome, text)) = self.outcome {
            show_outcome(ui, kit, id.with("outcome"), outcome, text);
        }
    }

    fn report(self, ui: &mut Ui, kit: &Kit, id: Id) {
        self.heading(ui, kit, id);
        let most = ui.content_rect().height() * LINES_PART;
        ScrollArea::vertical()
            .auto_shrink([false, true])
            .max_height(most)
            .show(ui, |ui| {
                self.details(ui, kit, id);
            });
    }

    fn details(self, ui: &mut Ui, kit: &Kit, id: Id) {
        for (index, line) in self.lines.iter().enumerate() {
            show_line(ui, kit, id.with(index), line);
        }
    }
}

fn show_outcome(ui: &mut Ui, kit: &Kit, id: Id, outcome: StopOutcome, text: &str) {
    let symbol = |ui: &Ui, place: Rect| match outcome {
        StopOutcome::Confirmed => {
            let colour = kit.colour(ColourToken::StatusSuccess);
            mark::paint(ui.painter(), kit, place, Mark::Check, colour);
        }
        StopOutcome::Unconfirmed => {
            let size = LengthToken::SizeIcon;
            kit.protect(ui.painter(), place, ColourToken::StatusWarning);
            let colour = kit.colour(ColourToken::StatusWarning);
            SafetySymbol::Warning.paint(ui.painter(), kit, place.center(), size, colour);
        }
    };
    let style = (TextToken::BodyStrong, ColourToken::StopBandText);
    with_symbol(ui, kit, symbol, |ui| {
        text::paragraph(ui, kit, id, text, style);
    });
    // The title is read first.
    ui.accesskit_node_builder(id, |node| node.set_live(Live::Polite));
}

fn show_line(ui: &mut Ui, kit: &Kit, id: Id, line: &StopLine) {
    let (mark, colour, urgency) = match line.progress {
        StopProgress::Awaited => (Mark::Busy, ColourToken::StopBandText, Live::Polite),
        StopProgress::Confirmed => (Mark::Check, ColourToken::StatusSuccess, Live::Polite),
        StopProgress::Lost => (Mark::Error, ColourToken::StatusError, Live::Assertive),
    };
    let symbol = |ui: &Ui, place: Rect| {
        kit.protect(ui.painter(), place, colour);
        mark::paint(ui.painter(), kit, place, mark, kit.colour(colour));
    };
    let style = (TextToken::Body, ColourToken::StopBandText);
    with_symbol(ui, kit, symbol, |ui| {
        text::paragraph(ui, kit, id, &line.text, style);
    });
    ui.accesskit_node_builder(id, |node| node.set_live(urgency));
}

/// Adds a symbol and, beside it, a text that wraps.
fn with_symbol(ui: &mut Ui, kit: &Kit, symbol: impl FnOnce(&Ui, Rect), text: impl FnOnce(&mut Ui)) {
    ui.horizontal_top(|ui| {
        let size = kit.length(LengthToken::SizeIcon);
        let (_, place) = ui.allocate_space(vec2(size, size));
        symbol(ui, place);
        ui.vertical(text);
    });
}

#[cfg(test)]
mod tests;
