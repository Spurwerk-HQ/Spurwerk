// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The list of the user's themes and languages (design system 13 §19).

use std::borrow::Cow;

use eframe::egui::Ui;
use eframe::egui::Vec2;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::LengthToken;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Button;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;
use spwk_ui_kit::api::TableRows;

use crate::dialog_table::DialogColumn;
use crate::dialog_table::DialogTable;
use crate::dialog_table::RowRequest;
use crate::pack_desk::InstalledPack;
use crate::pack_desk::PackKind;
use crate::pack_desk::PackState;
use crate::pack_text;

const COLUMNS: [DialogColumn; 4] = [
    DialogColumn::text(MessageId::new("packs-name"), 1.4),
    DialogColumn::text(MessageId::new("packs-kind"), 0.9),
    DialogColumn::text(MessageId::new("packs-version"), 0.9),
    DialogColumn::text(MessageId::new("packs-state"), 1.4),
];

/// What the user wants to do with the packs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PackChoice {
    Install,
    Remove(InstalledPack),
    Reload,
    Gallery,
    Template(PackKind),
}

/// The list with its current row.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PackDialog {
    current: usize,
}

struct Rows<'a> {
    packs: &'a [InstalledPack],
    current: usize,
    translator: &'a Translator,
}

impl TableRows for Rows<'_> {
    fn count(&self) -> usize {
        self.packs.len()
    }

    fn id(&self, row: usize) -> u64 {
        u64::try_from(row).unwrap_or(u64::MAX)
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let Some(pack) = self.packs.get(row) else {
            return Cow::default();
        };
        match column {
            0 => Cow::Borrowed(pack.name(self.translator.tag())),
            1 => self.translator.text(pack_text::kind(pack.kind)),
            2 => Cow::Borrowed(&pack.version),
            _ => match pack.state {
                PackState::Used => Cow::default(),
                PackState::Outdated(_) => self.translator.text(MessageId::new("packs-outdated")),
                PackState::Refused(_) => self.translator.text(MessageId::new("packs-refused")),
            },
        }
    }

    fn is_selected(&self, row: usize) -> bool {
        row == self.current
    }
}

impl PackDialog {
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        packs: &[InstalledPack],
    ) -> DialogOutcome<PackChoice> {
        let text = |id| translator.text(id);
        self.current = self.current.min(packs.len().saturating_sub(1));
        let title = text(MessageId::new("packs-title"));
        let close = text(MessageId::new("dialog-close"));
        let install = text(MessageId::new("packs-install"));
        let remove = text(MessageId::new("packs-remove"));
        let mut dialog = Dialog::new("packs", &title, &close)
            .kind(DialogKind::List)
            .action(ActionKind::Default, &install, PackChoice::Install);
        let chosen = packs.get(self.current);
        if let Some(pack) = chosen {
            let choice = PackChoice::Remove(pack.clone());
            dialog = dialog.action(ActionKind::Destructive, &remove, choice);
        }
        let mut choice = None;
        let outcome = dialog.show(ui, kit, |ui| {
            Paragraph::new("hint", &text(MessageId::new("packs-profile-hint"))).show(ui, kit);
            if packs.is_empty() {
                Paragraph::new("empty", &text(MessageId::new("packs-empty"))).show(ui, kit);
            } else {
                self.table(ui, kit, translator, packs);
            }
            if let Some(trouble) = chosen.and_then(|pack| trouble(pack, translator)) {
                let paragraph = Paragraph::new("trouble", &trouble).kind(ParagraphKind::Error);
                paragraph.show(ui, kit);
            }
            choice = author_buttons(ui, kit, translator);
        });
        choice.map_or(outcome, DialogOutcome::Chosen)
    }

    fn table(&mut self, ui: &mut Ui, kit: &Kit, translator: &Translator, packs: &[InstalledPack]) {
        let rows = Rows {
            packs,
            current: self.current,
            translator,
        };
        let table = DialogTable {
            id: "packs",
            label: MessageId::new("packs-title"),
            columns: &COLUMNS,
        };
        if let Some(RowRequest::Select(row) | RowRequest::Open(row)) =
            table.show(ui, (kit, translator), &rows, self.current)
        {
            self.current = row;
        }
    }
}

/// Why the files of `pack` are not used.
fn trouble(pack: &InstalledPack, translator: &Translator) -> Option<String> {
    let (id, cause) = match &pack.state {
        PackState::Used => return None,
        PackState::Outdated(cause) => (MessageId::new("packs-kept"), cause),
        PackState::Refused(cause) => (MessageId::new("packs-refusal"), cause),
    };
    let arguments = Arguments::new().text("cause", cause);
    Some(translator.text_with(id, &arguments))
}

/// What only authors of packs need.
fn author_buttons(ui: &mut Ui, kit: &Kit, translator: &Translator) -> Option<PackChoice> {
    let hint = translator.text(MessageId::new("packs-authors"));
    Paragraph::new("authors", &hint).show(ui, kit);
    ui.spacing_mut().item_spacing = Vec2::splat(kit.length(LengthToken::Space2));
    let buttons = [
        (MessageId::new("gallery-open"), PackChoice::Gallery),
        (
            MessageId::new("packs-theme-template"),
            PackChoice::Template(PackKind::Theme),
        ),
        (
            MessageId::new("packs-language-template"),
            PackChoice::Template(PackKind::Language),
        ),
        (MessageId::new("packs-reload"), PackChoice::Reload),
    ];
    let row = ui.horizontal_wrapped(|ui| {
        let mut chosen = None;
        for (index, (label, choice)) in buttons.into_iter().enumerate() {
            let label = translator.text(label);
            if Button::new(("author", index), &label)
                .show_in_dialog_row(ui, kit)
                .clicked()
            {
                chosen = Some(choice);
            }
        }
        chosen
    });
    row.inner
}

/// Asks before `pack` is removed.
pub(crate) fn confirm_removal(
    ui: &Ui,
    kit: &Kit,
    translator: &Translator,
    pack: &InstalledPack,
) -> DialogOutcome<()> {
    let text = |id| translator.text(id);
    let arguments = Arguments::new().text("name", pack.name(translator.tag()));
    let description = translator.text_with(MessageId::new("pack-remove-text"), &arguments);
    let title = text(MessageId::new("pack-remove-title"));
    let cancel = text(MessageId::new("dialog-cancel"));
    let remove = text(MessageId::new("pack-remove"));
    Dialog::new("pack-removal", &title, &cancel)
        .kind(DialogKind::Confirmation)
        .description(&description)
        .action(ActionKind::Destructive, &remove, ())
        .show(ui, kit, |_| ())
}
