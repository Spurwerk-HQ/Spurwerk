// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The panel in which locomotives are driven by hand (design system 15 §6).

mod card;

use std::collections::BTreeMap;

use eframe::egui::Ui;
use spwk_hal::api::LocomotiveAddress;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_runtime::api::ConnectionState;
use spwk_runtime::api::DrivingRequest;
use spwk_runtime::api::Request;
use spwk_runtime::api::Snapshot;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Button;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::TextField;

use crate::throttles::card::Card;

/// What the user does with the throttles. Which locomotives they drive is known to the runtime.
#[derive(Debug, Default)]
pub(crate) struct Throttles {
    /// What stands in the field for the address.
    address: String,
    error: Option<AddressError>,
    /// What is read aloud about each locomotive.
    announcements: BTreeMap<LocomotiveAddress, String>,
    requests: Vec<Request>,
}

/// Why the user cannot drive the locomotive with the address that they entered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AddressError {
    /// No locomotive can have it.
    Invalid,
    /// It has a throttle already.
    Taken(LocomotiveAddress),
}

/// The operation as the throttles see it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Operation<'a> {
    pub(crate) snapshot: &'a Snapshot,
    /// Whether an emergency stop is not released yet.
    pub(crate) is_stopped: bool,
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
        operation: Operation<'_>,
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
        spwk_ui_kit::api::show_throttles(ui, kit, locomotives.len(), |ui, index| {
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
        let error = self.error.map(|error| error.text(translator));
        let label = translator.text(MessageId::new("throttle-address"));
        let hint = with_range(translator, MessageId::new("throttle-address-hint"));
        let field = TextField::new("address", &label)
            .hint(&hint)
            .error(error.as_deref());
        let is_entered = field.is_entered(ui);
        if let Some(address) = field.show(ui, kit, &self.address) {
            self.address = address;
            self.error = None;
        }
        let take = translator.text(MessageId::new("throttle-take"));
        let is_clicked = Button::new("take", &take).show(ui, kit).clicked();
        if is_entered || is_clicked {
            self.take(translator, driver);
        }
    }

    /// Asks for a throttle for the locomotive whose address stands in the field.
    fn take(&mut self, translator: &Translator, driver: &ConnectionState) {
        let number = self.address.trim().parse().ok();
        let Some(address) = number.and_then(LocomotiveAddress::new) else {
            self.error = Some(AddressError::Invalid);
            return;
        };
        if driver.locomotives.iter().any(|one| one.address == address) {
            self.error = Some(AddressError::Taken(address));
            return;
        }
        self.address.clear();
        self.error = None;
        let said = with_address(translator, MessageId::new("throttle-said-taken"), address);
        self.announcements.insert(address, said);
        self.requests
            .push(Request::Drive(address, DrivingRequest::Follow));
    }
}

impl AddressError {
    fn text(self, translator: &Translator) -> String {
        match self {
            Self::Invalid => with_range(translator, MessageId::new("throttle-address-error")),
            Self::Taken(address) => with_address(
                translator,
                MessageId::new("throttle-address-taken"),
                address,
            ),
        }
    }
}

/// A message about the addresses that a locomotive can have.
fn with_range(translator: &Translator, id: MessageId) -> String {
    let [first, last] = [LocomotiveAddress::MIN, LocomotiveAddress::MAX];
    let [first, last] = [first, last].map(|address| address.get().to_string());
    let range = Arguments::new().text("first", &first).text("last", &last);
    translator.text_with(id, &range)
}

/// A message about the locomotive with `address`, which is written without separators.
fn with_address(translator: &Translator, id: MessageId, address: LocomotiveAddress) -> String {
    let address = address.get().to_string();
    translator.text_with(id, &Arguments::new().text("address", &address))
}
