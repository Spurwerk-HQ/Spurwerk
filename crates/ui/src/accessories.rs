// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The panel in which accessories are switched by their address (design system 15 §8).

use eframe::egui::Ui;
use spwk_hal::api::AccessoryAddress;
use spwk_hal::api::AccessoryCommand;
use spwk_hal::api::LinkState;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TurnoutPosition;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_runtime::api::AccessoryState;
use spwk_runtime::api::ConnectionState;
use spwk_runtime::api::Request;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::AccessoryAccess;
use spwk_ui_kit::api::AccessoryControl;
use spwk_ui_kit::api::AccessoryInput;
use spwk_ui_kit::api::AccessoryPosition;
use spwk_ui_kit::api::AccessoryReport;
use spwk_ui_kit::api::AccessoryTexts;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;

use crate::address_entry::AddressEntry;
use crate::address_entry::AddressKind;
use crate::address_entry::with_address;
use crate::operation_view::OperationView;

/// What the user does with the accessories. Which ones they switch is known to the runtime.
#[derive(Debug, Default)]
pub(crate) struct Accessories {
    entry: AddressEntry,
    requests: Vec<Request>,
}

impl Accessories {
    /// Takes what the user asked for since the last call.
    pub(crate) fn take_requests(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.requests)
    }

    /// Fills `ui` with the field for another accessory and the controls.
    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        kit: &Kit,
        translator: &Translator,
        operation: OperationView<'_>,
    ) {
        let Some(station) = operation.snapshot.accessory_station() else {
            let text = translator.text(MessageId::new("accessory-no-station"));
            Paragraph::new("empty", &text).show(ui, kit);
            return;
        };
        self.show_address(ui, kit, translator, station);
        let accessories = &station.accessories;
        if accessories.is_empty() {
            let text = translator.text(MessageId::new("accessory-none"));
            Paragraph::new("empty", &text).show(ui, kit);
            return;
        }
        if let Some((text, kind)) = notice(station, operation.is_stopped) {
            let text = translator.text(text);
            Paragraph::new("notice", &text).kind(kind).show(ui, kit);
        }
        let access = if station.link == LinkState::Lost || operation.is_stopped {
            AccessoryAccess::Blocked
        } else {
            AccessoryAccess::Operable
        };
        spwk_ui_kit::api::show_cards(ui, kit, accessories.len(), |ui, index| {
            if let Some(&accessory) = accessories.get(index)
                && let Some(input) = show_accessory(ui, kit, translator, accessory, access)
            {
                let command = to_command(input);
                self.requests
                    .push(Request::Switch(accessory.address, command));
            }
        });
    }

    /// Adds the field for the address of another accessory with its button.
    fn show_address(
        &mut self,
        ui: &mut Ui,
        kit: &Kit,
        translator: &Translator,
        station: &ConnectionState,
    ) {
        let kind = AddressKind {
            first: AccessoryAddress::MIN.get(),
            last: AccessoryAddress::MAX.get(),
            label: MessageId::new("accessory-address"),
            hint: MessageId::new("accessory-address-hint"),
            invalid: MessageId::new("accessory-address-error"),
            taken: MessageId::new("accessory-address-taken"),
            take: MessageId::new("accessory-take"),
        };
        let accessories = &station.accessories;
        let is_taken = |address| accessories.iter().any(|one| one.address.get() == address);
        let taken = self.entry.show(ui, kit, translator, &kind, is_taken);
        if let Some(address) = taken.and_then(AccessoryAddress::new) {
            self.requests
                .push(Request::Switch(address, AccessoryCommand::Follow));
        }
    }
}

/// The most important reason why the accessories do not do what the user wants.
fn notice(station: &ConnectionState, is_stopped: bool) -> Option<(MessageId, ParagraphKind)> {
    if station.link == LinkState::Lost {
        let text = MessageId::new("accessory-lost");
        Some((text, ParagraphKind::Error))
    } else if is_stopped {
        Some((MessageId::new("accessory-stopped"), ParagraphKind::Body))
    } else if station.track_power == Some(TrackPower::Off) {
        Some((MessageId::new("accessory-no-power"), ParagraphKind::Body))
    } else {
        None
    }
}

fn show_accessory(
    ui: &mut Ui,
    kit: &Kit,
    translator: &Translator,
    accessory: AccessoryState,
    access: AccessoryAccess,
) -> Option<AccessoryInput> {
    let text = |id| translator.text(id);
    let number = accessory.address.get();
    let positions = AccessoryPosition::ALL.map(|one| match one {
        AccessoryPosition::Straight => text(MessageId::new("accessory-straight")),
        AccessoryPosition::Diverging => text(MessageId::new("accessory-diverging")),
    });
    let report = if accessory.switching_to.is_some() {
        AccessoryReport::Awaited
    } else if accessory.position.is_some() {
        AccessoryReport::Known
    } else {
        AccessoryReport::Unknown
    };
    let texts = AccessoryTexts {
        name: &with_address(translator, MessageId::new("accessory-name"), number),
        state: &state_text(translator, accessory),
        positions: positions.each_ref().map(AsRef::as_ref),
        remove: &text(MessageId::new("accessory-remove")),
    };
    AccessoryControl::new(number, texts, report)
        .access(access)
        .show(ui, kit)
}

/// The reported position, and the one that the accessory was told and has not reported yet.
fn state_text(translator: &Translator, accessory: AccessoryState) -> String {
    let position = Arguments::new().text("position", position_key(accessory.position));
    match accessory.switching_to {
        None => translator.text_with(MessageId::new("accessory-state"), &position),
        Some(target) => {
            let both = position.text("target", position_key(Some(target)));
            translator.text_with(MessageId::new("accessory-switching"), &both)
        }
    }
}

/// What the messages about a position call it.
const fn position_key(position: Option<TurnoutPosition>) -> &'static str {
    match position {
        Some(TurnoutPosition::Straight) => "straight",
        Some(TurnoutPosition::Diverging) => "diverging",
        None => "unknown",
    }
}

const fn to_command(input: AccessoryInput) -> AccessoryCommand {
    match input {
        AccessoryInput::Set(AccessoryPosition::Straight) => {
            AccessoryCommand::Set(TurnoutPosition::Straight)
        }
        AccessoryInput::Set(AccessoryPosition::Diverging) => {
            AccessoryCommand::Set(TurnoutPosition::Diverging)
        }
        AccessoryInput::Remove => AccessoryCommand::LetGo,
    }
}
