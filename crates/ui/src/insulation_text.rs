// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Words for insulated joints.

use spwk_shared_kernel::api::MessageId;
use spwk_track::api::Insulation;

/// The rails that a joint interrupts.
pub(crate) const fn name(insulation: Insulation) -> MessageId {
    match insulation {
        Insulation::None => MessageId::new("joint-conducting"),
        Insulation::Left => MessageId::new("joint-insulated-left"),
        Insulation::Right => MessageId::new("joint-insulated-right"),
        Insulation::Both => MessageId::new("joint-insulated-both"),
    }
}
