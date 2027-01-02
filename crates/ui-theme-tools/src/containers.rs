// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What holds or explains other elements.

use std::borrow::Cow;

use eframe::egui::Ui;
use eframe::egui::vec2;
use spwk_ports_platform::api::Availability;
use spwk_ports_platform::api::CommandId;
use spwk_ports_platform::api::ItemMark;
use spwk_ports_platform::api::Marked;
use spwk_ports_platform::api::Menu;
use spwk_ports_platform::api::MenuEntry;
use spwk_ports_platform::api::MenuItem;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::LengthToken;
use spwk_ui_kit::api::Column;
use spwk_ui_kit::api::ColumnKind;
use spwk_ui_kit::api::MenuBar;
use spwk_ui_kit::api::NoticeBand;
use spwk_ui_kit::api::PanelGroup;
use spwk_ui_kit::api::PanelState;
use spwk_ui_kit::api::PanelTab;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;
use spwk_ui_kit::api::ProgressBar;
use spwk_ui_kit::api::Separator;
use spwk_ui_kit::api::SeparatorLine;
use spwk_ui_kit::api::SortDirection;
use spwk_ui_kit::api::Sorting;
use spwk_ui_kit::api::Status;
use spwk_ui_kit::api::Table;
use spwk_ui_kit::api::TableRequest;
use spwk_ui_kit::api::TableRows;
use spwk_ui_kit::api::Tabs;
use spwk_ui_kit::api::ToolLine;
use spwk_ui_kit::api::paint_status;

use crate::samples::Samples;
use crate::stage::Stage;

/// The heights of the examples in controls.
const PANEL_HEIGHT: f32 = 4.0;
const TABLE_HEIGHT: f32 = 4.0;
const MENU_HEIGHT: f32 = 1.0;
const SEPARATOR_HEIGHT: f32 = 2.0;

/// How far the work of the example is, in per cent.
const SAMPLE_PROGRESS: u8 = 40;

pub(crate) fn show(ui: &mut Ui, stage: Stage<'_>, samples: &mut Samples) {
    let names = [
        MessageId::new("gallery-first"),
        MessageId::new("gallery-second"),
    ];
    let names = names.map(|name| stage.text(name));
    let names = names.each_ref().map(AsRef::as_ref);
    let menu = menu(stage);
    stage.poses(ui, MessageId::new("gallery-menu-bar"), |ui, kit, name| {
        let menus = [menu.clone()];
        stage.boxed(ui, MENU_HEIGHT, |ui| {
            let explain = stage.text(MessageId::new("menu-explain"));
            let dismiss = stage.text(MessageId::new("menu-dismiss-explanation"));
            MenuBar::new("menu", name, &menus, &explain, &dismiss).show(ui, kit);
        });
    });
    stage.poses(ui, MessageId::new("gallery-tabs"), |ui, kit, name| {
        let tabs = Tabs::new("tabs", name, &names);
        let chosen = tabs.show(ui, kit, samples.choice, |ui, _| {
            Paragraph::new("state", name).show(ui, kit);
        });
        samples.choice = chosen.unwrap_or(samples.choice);
    });
    panels(ui, stage, (&names, &menu), samples);
    separators(ui, stage, samples);
    tool_lines(ui, stage);
    progress(ui, stage);
    table(ui, stage, samples);
    texts(ui, stage);
}

/// A menu with every kind of item.
pub(crate) fn menu(stage: Stage<'_>) -> Menu {
    let obstacle = stage.text(MessageId::new("gallery-obstacle"));
    let item = |label: MessageId, mark, availability| {
        let is_unavailable = availability == Availability::Unavailable;
        MenuEntry::Item(MenuItem {
            command: CommandId::new(label.as_str()),
            label: stage.text(label).into_owned(),
            shortcut: None,
            mark,
            availability,
            obstacle: is_unavailable.then(|| obstacle.clone().into_owned()),
        })
    };
    let available = Availability::Available;
    let unavailable = Availability::Unavailable;
    let check = ItemMark::Check(Marked::Yes);
    let radio = ItemMark::Radio(Marked::Yes);
    let entries = vec![
        item(MessageId::new("gallery-item"), ItemMark::None, available),
        item(MessageId::new("gallery-item-check"), check, available),
        item(MessageId::new("gallery-item-radio"), radio, available),
        MenuEntry::Separator,
        item(
            MessageId::new("gallery-state-unavailable"),
            ItemMark::None,
            unavailable,
        ),
    ];
    Menu {
        title: stage.text(MessageId::new("gallery-menu")).into_owned(),
        entries,
    }
}

fn panels(
    ui: &mut Ui,
    stage: Stage<'_>,
    (names, menu): (&[&str; 2], &Menu),
    samples: &mut Samples,
) {
    for (title, state) in [
        (MessageId::new("gallery-panel-current"), PanelState::Current),
        (MessageId::new("gallery-panel-other"), PanelState::Other),
    ] {
        stage.poses(ui, title, |ui, kit, name| {
            let tabs = names.map(|tab| PanelTab::new((ui.unique_id(), tab), tab));
            stage.boxed(ui, PANEL_HEIGHT, |ui| {
                let group = PanelGroup::new(name, &tabs, samples.choice, menu).state(state);
                let input = group.show(ui, kit, |ui| {
                    Paragraph::new("state", name).show(ui, kit);
                });
                samples.choice = input.selected.unwrap_or(samples.choice);
            });
        });
    }
}

fn separators(ui: &mut Ui, stage: Stage<'_>, samples: &mut Samples) {
    let title = MessageId::new("gallery-separator");
    stage.poses(ui, title, |ui, kit, name| {
        Paragraph::new("state", name).show(ui, kit);
        let place = stage.space(ui, SEPARATOR_HEIGHT);
        let share = sample_share(samples);
        let line = kit.length(LengthToken::StrokeHairline);
        let gap = place.with_min_x(place.left() + place.width() * share);
        let gap = gap.with_max_x(gap.left() + line);
        let separator = Separator::new("separator", name, SeparatorLine::Vertical, share);
        if let Some(share) = separator.show(ui, kit, gap) {
            samples.share = share.clamp(0.0, 1.0).into();
        }
    });
}

fn tool_lines(ui: &mut Ui, stage: Stage<'_>) {
    let hint = stage.text(MessageId::new("gallery-tool-hint"));
    let end = stage.text(MessageId::new("tool-end"));
    let after = stage.text(MessageId::new("command-tool-select"));
    let title = MessageId::new("gallery-tool-line");
    stage.poses(ui, title, |ui, kit, name| {
        let size = vec2(ui.available_width(), ToolLine::height(kit));
        let (_, place) = ui.allocate_space(size);
        let line = ToolLine::new("tool-line", name, &hint).end(&end, &after);
        line.show(ui, kit, place);
    });
}

fn progress(ui: &mut Ui, stage: Stage<'_>) {
    let title = MessageId::new("gallery-progress");
    stage.section(ui, title, |ui| {
        let label = stage.text(title);
        let bar = ProgressBar::new("progress", &label, &label);
        bar.show(ui, stage.kit, SAMPLE_PROGRESS);
    });
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a share of a width on the screen"
)]
const fn sample_share(samples: &Samples) -> f32 {
    samples.share as f32
}

/// Three rows whose names are those of the choices.
struct Rows<'a> {
    names: [Cow<'a, str>; 3],
    selected: usize,
}

impl TableRows for Rows<'_> {
    fn count(&self) -> usize {
        self.names.len()
    }

    fn id(&self, row: usize) -> u64 {
        u64::try_from(row).unwrap_or(u64::MAX)
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        if column > 0 {
            return Cow::Owned((row + 1).to_string());
        }
        let name = self.names.get(row).map(AsRef::as_ref);
        Cow::Borrowed(name.unwrap_or_default())
    }

    fn is_selected(&self, row: usize) -> bool {
        row == self.selected
    }
}

fn table(ui: &mut Ui, stage: Stage<'_>, samples: &mut Samples) {
    let selected = stage.text(MessageId::new("piece-selected"));
    let sorted = stage.text(MessageId::new("gallery-table-sorted"));
    let title = stage.text(MessageId::new("gallery-column"));
    let number = stage.text(MessageId::new("gallery-column-number"));
    let names = [
        MessageId::new("gallery-first"),
        MessageId::new("gallery-second"),
        MessageId::new("gallery-third"),
    ];
    let mut rows = Rows {
        names: names.map(|name| stage.text(name)),
        selected: samples.row,
    };
    let columns = [
        Column {
            title: &title,
            kind: ColumnKind::Text,
            share: 1.0,
        },
        Column {
            title: &number,
            kind: ColumnKind::Number,
            share: 1.0,
        },
    ];
    let sorting = Sorting {
        column: 1,
        direction: SortDirection::Ascending,
        label: &sorted,
    };
    stage.poses(ui, MessageId::new("gallery-table"), |ui, kit, name| {
        rows.selected = samples.row;
        stage.boxed(ui, TABLE_HEIGHT, |ui| {
            let table = Table::new("table", name, &columns, &selected).sorting(sorting);
            if let Some(TableRequest::Focus(row) | TableRequest::Choose(row)) =
                table.show(ui, kit, &rows, Some(samples.row))
            {
                samples.row = row;
            }
        });
    });
}

fn texts(ui: &mut Ui, stage: Stage<'_>) {
    stage.section(ui, MessageId::new("gallery-notice"), |ui| {
        let label = stage.text(MessageId::new("gallery-notice"));
        let text = stage.text(MessageId::new("gallery-notice-text"));
        let action = stage.text(MessageId::new("gallery-notice-action"));
        NoticeBand::new("notice", &label, &text, &[&action]).show(ui, stage.kit);
    });
    stage.section(ui, MessageId::new("gallery-texts"), |ui| {
        for (text, kind) in [
            (MessageId::new("gallery-text-body"), ParagraphKind::Body),
            (MessageId::new("gallery-text-hint"), ParagraphKind::Hint),
            (MessageId::new("gallery-text-wrong"), ParagraphKind::Error),
        ] {
            let words = stage.text(text);
            let paragraph = Paragraph::new(text.as_str(), &words).kind(kind);
            paragraph.show(ui, stage.kit);
        }
    });
    stage.section(ui, MessageId::new("gallery-status"), |ui| {
        let all = [
            (MessageId::new("severity-error"), Status::Error),
            (MessageId::new("severity-warning"), Status::Warning),
            (MessageId::new("severity-note"), Status::Information),
        ];
        stage.cells(ui, &all, |ui, (name, status)| {
            let place = stage.space(ui, 1.0);
            paint_status(ui.painter(), stage.kit, place.center(), status);
            stage.caption(ui, name);
        });
    });
}
