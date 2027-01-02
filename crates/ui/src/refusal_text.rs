// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Why an edit changed nothing, in words for the user (design system 13 §10).

use spwk_geometry::api::GeometryError;
use spwk_l10n::api::Translator;
use spwk_project::api::CommandError;
use spwk_shared_kernel::api::MessageId;
use spwk_track::api::Refusal;

/// Says why the Project did not take an edit.
pub(crate) fn refused(reason: CommandError, translator: &Translator) -> String {
    translator.text(message(reason)).into_owned()
}

const fn message(reason: CommandError) -> MessageId {
    let refusal = match reason {
        CommandError::Track(refusal) => refusal,
        CommandError::OtherVersion => return MessageId::new("refused-other-version"),
        CommandError::TooManyFiles => return MessageId::new("refused-too-many-files"),
        CommandError::UnknownFile | _ => return MessageId::new("refused"),
    };
    match refusal {
        Refusal::UnknownPiece | Refusal::UnknownLayer | Refusal::UnknownEndpoint => {
            MessageId::new("refused-gone")
        }
        Refusal::UnknownShape => MessageId::new("refused-shape-missing"),
        Refusal::Locked => MessageId::new("refused-locked"),
        Refusal::Connected => MessageId::new("refused-connected"),
        Refusal::Apart => MessageId::new("refused-apart"),
        Refusal::FixedShape => MessageId::new("refused-fixed-article"),
        Refusal::NotStraight => MessageId::new("refused-not-straight"),
        Refusal::NoRoom => MessageId::new("refused-no-room"),
        Refusal::ClosedLoop => MessageId::new("refused-closed-loop"),
        Refusal::TooTight => MessageId::new("refused-too-tight"),
        Refusal::NoCounterpart => MessageId::new("refused-no-counterpart"),
        Refusal::LayerInUse => MessageId::new("refused-layer-in-use"),
        Refusal::OutOfRange | Refusal::Curve(GeometryError::OutOfReach) => {
            MessageId::new("refused-out-of-range")
        }
        Refusal::Curve(_) => MessageId::new("refused-curve"),
        Refusal::Full => MessageId::new("refused-full"),
        _ => MessageId::new("refused"),
    }
}
