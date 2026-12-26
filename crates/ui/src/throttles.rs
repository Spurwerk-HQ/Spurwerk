// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The panel in which locomotives are driven by hand (design system 15 §6).

mod card;

use std::collections::BTreeMap;

use eframe::egui::Ui;
use spwk_hal::api::LocomotiveAddress;
use spwk_l10n::api::Translator;
use spwk_runtime::api::ConnectionState;
use spwk_runtime::api::DrivingRequest;
use spwk_runtime::api::Request;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;

use crate::address_entry::AddressEntry;
use crate::address_entry::AddressKind;
use crate::address_entry::with_address;
use crate::operation_view::OperationView;
use crate::throttles::card::Card;

/// What the user does with the throttles. Which locomotives they drive is known to the runtime.
#[derive(Debug, Default)]
pub(crate) struct Throttles {
    entry: AddressEntry,
    /// What is read aloud about each locomotive.
    announcements: BTreeMap<LocomotiveAddress, String>,
    requests: Vec<Request>,
}

impl Throttles {
    /// Takes what the user asked for since the last call.
    pub(crate) fn take_requests(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.requests)
    }

    /// Fills `ui` with the field for another locomotive and the throttles.
    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        kit: &Kit,
        translator: &Translator,
        operation: OperationView<'_>,
    ) {
        let Some(driver) = operation.snapshot.driver() else {
            let text = translator.text(MessageId::new("throttle-no-station"));
            Paragraph::new("empty", &text).show(ui, kit);
            return;
        };
        self.show_address(ui, kit, translator, driver);
        let locomotives = &driver.locomotives;
        if locomotives.is_empty() {
            let text = translator.text(MessageId::new("throttle-none"));
            Paragraph::new("empty", &text).show(ui, kit);
            return;
        }
        spwk_ui_kit::api::show_cards(ui, kit, locomotives.len(), |ui, index| {
            let Some(locomotive) = locomotives.get(index) else {
                return;
            };
            let card = Card {
                translator,
                driver,
                locomotive,
                is_stopped: operation.is_stopped,
            };
            let address = locomotive.address;
            let announcement = self.announcements.get(&address);
            let input = card.show(ui, kit, announcement.map_or("", String::as_str));
            let Some(request) = input.and_then(|input| card.request(input)) else {
                return;
            };
            match card.announcement(request) {
                Some(text) => self.announcements.insert(address, text),
                None => self.announcements.remove(&address),
            };
            self.requests.push(Request::Drive(address, request));
        });
    }

    /// Adds the field for the address of another locomotive with its button.
    fn show_address(
        &mut self,
        ui: &mut Ui,
        kit: &Kit,
        translator: &Translator,
        driver: &ConnectionState,
    ) {
        let kind = AddressKind {
            first: LocomotiveAddress::MIN.get(),
            last: LocomotiveAddress::MAX.get(),
            label: MessageId::new("throttle-address"),
            hint: MessageId::new("throttle-address-hint"),
            invalid: MessageId::new("throttle-address-error"),
            taken: MessageId::new("throttle-address-taken"),
            take: MessageId::new("throttle-take"),
        };
        let locomotives = &driver.locomotives;
        let is_taken = |address| locomotives.iter().any(|one| one.address.get() == address);
        let taken = self.entry.show(ui, kit, translator, &kind, is_taken);
        let Some(address) = taken.and_then(LocomotiveAddress::new) else {
            return;
        };
        let said = MessageId::new("throttle-said-taken");
        let said = with_address(translator, said, address.get());
        self.announcements.insert(address, said);
        self.requests
            .push(Request::Drive(address, DrivingRequest::Follow));
    }
}
