// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the status bar says about the connections to the command stations (ADR-0011 rule 7).

use spwk_hal::api::ConnectionWatchdog;
use spwk_hal::api::LinkState;
use spwk_hal::api::WatchdogState;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_runtime::api::ConnectionState;
use spwk_runtime::api::Snapshot;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::StatusSegment;
use spwk_ui_kit::api::StatusTone;

/// Whether the command station behind `connection` answers, and stops the layout when it loses the
/// program.
///
/// A watchdog that is offered and does not say that it is on is a warning.
pub(crate) fn segment(connection: &ConnectionState, translator: &Translator) -> StatusSegment {
    let is_offered = connection.capabilities.connection_watchdog != ConnectionWatchdog::None;
    let (id, tone) = match connection.connection_watchdog {
        _ if connection.link == LinkState::Lost => {
            (MessageId::new("connection-lost"), StatusTone::Warning)
        }
        _ if !is_offered => (
            MessageId::new("connection-watchdog-none"),
            StatusTone::Plain,
        ),
        Some(WatchdogState::On) => (MessageId::new("connection-watchdog-on"), StatusTone::Plain),
        Some(WatchdogState::Off) | None => (
            MessageId::new("connection-watchdog-off"),
            StatusTone::Warning,
        ),
    };
    let name = Arguments::new().text("name", &connection.name);
    StatusSegment {
        text: translator.text_with(id, &name),
        tone,
    }
}

/// The warning that a layout with power can only be stopped in the program (R-SAFE-10).
pub(crate) fn missing_stop_key(
    snapshot: &Snapshot,
    translator: &Translator,
) -> Option<StatusSegment> {
    snapshot.lacks_stop_key().then(|| StatusSegment {
        text: translator
            .text(MessageId::new("no-stop-input"))
            .into_owned(),
        tone: StatusTone::Warning,
    })
}
