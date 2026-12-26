// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The band that reports the emergency stop and releases it (design system 16 §6).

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
        }
    }

    /// Says below the title, where it never scrolls away, what has become of the stop.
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

    /// Adds the band to `ui` over its whole width, above every dialog of the window, and returns
    /// whether the user activates its button.
    ///
    /// The focus then goes to the emergency-stop control.
    pub fn show(self, ui: &mut Ui, kit: &Kit, focus: StopBandFocus) -> bool {
        let id = Id::unique(("stop-band", ui.viewport_id()));
        let start = ui.cursor().min;
        let width = ui.available_width();
        let area = Area::new(id)
            .order(Order::TOP)
            .movable(false)
            .constrain(false)
            .fade_in(false)
            .fixed_pos(start)
            .show(ui, |ui| {
                ui.set_width(width);
                self.content(ui, kit, id, focus)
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

    fn content(self, ui: &mut Ui, kit: &Kit, id: Id, focus: StopBandFocus) -> bool {
        let gap = kit.length(LengthToken::Space2);
        let border = kit.stroke(LengthToken::StrokeFocus, ColourToken::StatusError);
        let frame = Frame::NONE
            .fill(kit.colour(ColourToken::StopBandFill))
            .stroke(border)
            .inner_margin(Margin::from(gap));
        let band = Container {
            id,
            role: Role::Group,
            name: self.name,
        };
        let content = |ui: &mut Ui| {
            ui.spacing_mut().item_spacing = vec2(gap, gap);
            let button = match self.action {
                Some(Action::Release(label)) => Button::new("release", label),
                Some(Action::Close(label)) => Button::new("close", label),
                None => {
                    self.report(ui, kit, id);
                    return false;
                }
            };
            ui.horizontal_top(|ui| {
                let width = ui.available_width() - gap - button.width(ui, kit);
                ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::default(), |ui| {
                    ui.set_width(width);
                    self.report(ui, kit, id);
                });
                if focus == StopBandFocus::Taken {
                    focus::move_to(ui, button.id(ui));
                }
                let response = button.show(ui, kit);
                // It appears where the button for the release was, under a pointer that may click
                // twice.
                let is_repeated = matches!(self.action, Some(Action::Close(_)))
                    && (response.double_clicked() || response.triple_clicked());
                response.clicked() && !is_repeated
            })
            .inner
        };
        frame.show(ui, |ui| band.show(ui, content)).inner
    }

    fn report(self, ui: &mut Ui, kit: &Kit, id: Id) {
        let title = id.with("title");
        let style = (TextToken::BodyStrong, ColourToken::StopBandText);
        let symbol = |ui: &Ui, place: Rect| {
            let size = LengthToken::SizeIcon;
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

        let most = ui.content_rect().height() * LINES_PART;
        ScrollArea::vertical()
            .auto_shrink([false, true])
            .max_height(most)
            .show(ui, |ui| {
                for (index, line) in self.lines.iter().enumerate() {
                    show_line(ui, kit, id.with(index), line);
                }
            });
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
mod tests {
    use eframe::egui::Event;
    use eframe::egui::Modifiers;
    use eframe::egui::PointerButton;
    use eframe::egui::pos2;
    use egui_kittest::Harness;
    use egui_kittest::kittest::NodeT;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::dialog::Dialog;
    use crate::emergency_stop_control::EmergencyStopControl;
    use crate::platform::Platform;
    use crate::safety_row::SafetyPlaces;
    use crate::safety_row::show_safety_row;
    use crate::test_kit::focused;
    use crate::test_kit::harness;

    /// What a test shows and sees.
    #[derive(Default)]
    struct Shown {
        focus: StopBandFocus,
        is_released: bool,
        /// What follows the release.
        after: After,
        below: f32,
    }

    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    enum After {
        #[default]
        Nothing,
        /// A band that says what is left to do.
        Warning,
    }

    fn open(shown: Shown) -> Harness<'static, Shown> {
        harness(Platform::Windows, shown, |ui, kit, shown| {
            show_safety_row(ui, kit, SafetyPlaces::Beside, |ui| {
                EmergencyStopControl::new("Stop", "Stop active", "").show(ui, kit)
            });
            if !shown.is_released {
                let line = |text: &str, progress| StopLine {
                    text: text.to_owned(),
                    progress,
                };
                let lines = [
                    line("One: sent", StopProgress::Awaited),
                    line("Two: confirmed", StopProgress::Confirmed),
                    line("Three: lost", StopProgress::Lost),
                ];
                let band = StopBand::new("Emergency stop", "Stopped", &lines)
                    .outcome(StopOutcome::Unconfirmed, "Trains may run")
                    .release("Release");
                shown.is_released = band.show(ui, kit, shown.focus);
            } else if shown.after == After::Warning {
                let band = StopBand::new("Emergency stop", "Not confirmed", &[]).close("Close");
                if band.show(ui, kit, StopBandFocus::Left) {
                    shown.after = After::Nothing;
                }
            }
            shown.below = ui.cursor().top();
            let _outcome = Dialog::<()>::new("dialog", "Question", "Cancel").show(ui, kit, |_| {});
        })
    }

    #[test]
    fn announces_the_stop_and_what_every_backend_does() {
        let harness = open(Shown::default());
        harness.get_by_role_and_label(Role::Group, "Emergency stop");
        for (text, live) in [
            ("Stopped", Live::Assertive),
            ("Trains may run", Live::Polite),
            ("One: sent", Live::Polite),
            ("Two: confirmed", Live::Polite),
            ("Three: lost", Live::Assertive),
        ] {
            let node = harness.get_by_value(text);
            assert_eq!(node.accesskit_node().live(), live, "{text}");
        }
        let band = harness.get_by_label("Emergency stop").rect();
        assert!(harness.state().below >= band.bottom());
    }

    #[test]
    fn is_released_with_its_button_above_a_dialog() {
        let mut harness = open(Shown {
            focus: StopBandFocus::Taken,
            ..Shown::default()
        });
        harness.run();
        assert_eq!(focused(&harness).as_deref(), Some("Release"));
        harness.get_by_label("Release").click();
        harness.run();
        assert!(harness.state().is_released);
        assert!(harness.query_by_label("Emergency stop").is_none());
        assert_eq!(focused(&harness).as_deref(), Some("Stop"));
    }

    #[test]
    fn says_what_is_left_to_do_until_the_user_closes_it() {
        let mut harness = open(Shown {
            is_released: true,
            after: After::Warning,
            ..Shown::default()
        });
        let title = harness.get_by_value("Not confirmed");
        assert_eq!(title.accesskit_node().live(), Live::Assertive);
        assert!(harness.query_by_label("Release").is_none());
        harness.get_by_label("Close").click();
        harness.run();
        assert!(harness.query_by_label("Emergency stop").is_none());
        assert_eq!(focused(&harness).as_deref(), Some("Stop"));
    }

    #[test]
    fn a_double_click_on_the_release_leaves_the_warning_open() {
        let mut harness = open(Shown {
            after: After::Warning,
            ..Shown::default()
        });
        // The harness gives every event a frame of a quarter of a second.
        harness
            .ctx
            .options_mut(|options| options.input_options.max_double_click_delay = 10.0);
        let release = harness.get_by_label("Release").rect();
        let place = pos2(release.right() - 4.0, release.center().y);
        for _ in 0..2 {
            for pressed in [true, false] {
                harness.event(Event::PointerMoved(place));
                harness.event(Event::PointerButton {
                    pos: place,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                });
                harness.step();
            }
        }
        assert!(harness.state().is_released);
        let close = harness.get_by_label("Close").rect();
        assert!(close.contains(place), "{close:?} {place:?}");
        assert_eq!(harness.state().after, After::Warning);
    }
}
