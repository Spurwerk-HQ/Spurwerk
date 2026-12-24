// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Joining two free ends: at once where they meet, by moving track or with new track (R-TRK-6).

use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_project::api::Command as Edit;
use spwk_project::api::Project;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;
use spwk_track::api::Bridge;
use spwk_track::api::ClosingMove;
use spwk_track::api::EndpointRef;
use spwk_track::api::Refusal;

use crate::join_dialog::JoinDialog;

/// How two free ends come together.
#[derive(Debug)]
pub(crate) enum Joining {
    /// They meet, or only one kind of track fits between them.
    Edit(Edit),
    /// Track moves until they meet.
    Move(ClosingMove),
    /// Several kinds of track fit between them.
    Choose(JoinDialog),
    /// Nothing fits.
    Refused(Refusal),
}

impl Joining {
    /// What fits the free ends `one` and `other`, or `None` if one of them has no place.
    pub(crate) fn of(project: &Project, ends: [EndpointRef; 2]) -> Option<Self> {
        let (track, settings) = (project.track(), project.settings());
        let [one, other] = ends;
        let tolerance = settings.tolerance();
        if tolerance.joins(track.endpoint(one)?, track.endpoint(other)?) {
            return Some(Self::Edit(Edit::Connect(one, other)));
        }
        if let Some(closing) = track.closing_move(one, other, settings.closing()) {
            return Some(Self::Move(closing));
        }
        let bridges = track.bridges(one, other, settings.minimum_radius(), tolerance);
        Some(match bridges.as_deref() {
            Ok([Bridge { kind, .. }]) => Self::Edit(Edit::Bridge { ends, kind: *kind }),
            Ok([Bridge { kind, .. }, ..]) => Self::Choose(JoinDialog::new(ends, *kind)),
            Ok([]) => Self::Refused(Refusal::TooTight),
            Err(refusal) => Self::Refused(*refusal),
        })
    }
}

/// Says how far pieces moved to close a gap.
pub(crate) fn moved(closing: &ClosingMove, unit: LengthUnit, translator: &Translator) -> String {
    let gap = translator.length_with_unit(closing.gap, unit);
    let angle = Number {
        value: closing.turn.degrees(),
        decimals: 1,
    };
    let arguments = Arguments::new()
        .number("count", Number::whole(closing.pieces.len()))
        .text("gap", &gap)
        .number("angle", angle);
    translator.text_with(MessageId::new("join-moved"), &arguments)
}
