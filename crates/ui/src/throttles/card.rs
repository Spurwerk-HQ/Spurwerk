// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! One throttle with the state of its locomotive.

use eframe::egui::Ui;
use spwk_hal::api::Direction;
use spwk_hal::api::DrivingSupport;
use spwk_hal::api::FunctionNumber;
use spwk_hal::api::FunctionState;
use spwk_hal::api::Functions;
use spwk_hal::api::LinkState;
use spwk_hal::api::Motion;
use spwk_hal::api::SpeedStep;
use spwk_hal::api::TrackPower;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::Marked;
use spwk_runtime::api::ConnectionState;
use spwk_runtime::api::DrivingRequest;
use spwk_runtime::api::LocomotiveState;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Throttle;
use spwk_ui_kit::api::ThrottleControl;
use spwk_ui_kit::api::ThrottleDirection;
use spwk_ui_kit::api::ThrottleFunction;
use spwk_ui_kit::api::ThrottleInput;
use spwk_ui_kit::api::ThrottleNotice;
use spwk_ui_kit::api::ThrottleNoticeKind;
use spwk_ui_kit::api::ThrottleState;
use spwk_ui_kit::api::ThrottleTexts;

use crate::address_entry::with_address;

/// A locomotive with what decides how it can be driven.
#[derive(Clone, Copy)]
pub(super) struct Card<'a> {
    pub(super) translator: &'a Translator,
    /// The command station that it is driven through.
    pub(super) driver: &'a ConnectionState,
    pub(super) locomotive: &'a LocomotiveState,
    /// Whether an emergency stop is not released yet.
    pub(super) is_stopped: bool,
}

/// The speed of a locomotive in words and numbers.
struct SpeedTexts {
    readout: String,
    step: String,
    value: String,
}

impl Card<'_> {
    /// Adds the throttle to `ui` and returns what the user wants from the locomotive.
    pub(super) fn show(self, ui: &mut Ui, kit: &Kit, announcement: &str) -> Option<ThrottleInput> {
        let text = |id| self.translator.text(id);
        let name = with_address(
            self.translator,
            MessageId::new("throttle-name"),
            self.locomotive.address.get(),
        );
        let speed = self.speed_texts();
        let directions = ThrottleDirection::ALL.map(|one| text(direction_name(one)));
        let let_go_hint = self
            .is_moving()
            .then(|| text(MessageId::new("throttle-let-go-hint")));
        let texts = ThrottleTexts {
            name: &name,
            speed: &text(MessageId::new("throttle-speed")),
            readout: &speed.readout,
            step: &speed.step,
            speed_value: &speed.value,
            direction: &text(MessageId::new("throttle-direction")),
            directions: directions.each_ref().map(AsRef::as_ref),
            stop: &text(MessageId::new("throttle-stop")),
            functions: &text(MessageId::new("throttle-functions")),
            let_go: &text(MessageId::new("throttle-let-go")),
            let_go_hint: let_go_hint.as_deref(),
            announcement,
        };
        let functions: Vec<_> = self
            .functions()
            .into_iter()
            .map(|(number, state)| ThrottleFunction {
                label: self.function_label(number),
                state: state.map(|state| match state {
                    FunctionState::On => Marked::Yes,
                    FunctionState::Off => Marked::No,
                }),
            })
            .collect();
        let notice = self.notice().map(|(id, kind)| (text(id), kind));
        let notice = notice
            .as_ref()
            .map(|(text, kind)| ThrottleNotice { text, kind: *kind });
        let key = self.locomotive.address.get();
        Throttle::new(key, texts, self.state(), &functions)
            .notice(notice)
            .show(ui, kit)
    }

    /// What `input` asks of the locomotive.
    pub(super) fn request(self, input: ThrottleInput) -> Option<DrivingRequest> {
        Some(match input {
            ThrottleInput::Speed(step) => DrivingRequest::SetSpeed(SpeedStep::new(step)?),
            ThrottleInput::Turn(ThrottleDirection::Reverse) => {
                DrivingRequest::Turn(Direction::Reverse)
            }
            ThrottleInput::Turn(ThrottleDirection::Forward) => {
                DrivingRequest::Turn(Direction::Forward)
            }
            ThrottleInput::Stop => DrivingRequest::Stop,
            ThrottleInput::Function(index) => {
                let functions = self.functions();
                let (number, state) = functions.get(index)?;
                let state = match (*state)? {
                    FunctionState::On => FunctionState::Off,
                    FunctionState::Off => FunctionState::On,
                };
                DrivingRequest::Switch(*number, state)
            }
            ThrottleInput::LetGo => DrivingRequest::LetGo,
        })
    }

    /// What is read aloud after the user asked for `request`; the speed control says its value
    /// itself.
    pub(super) fn announcement(self, request: DrivingRequest) -> Option<String> {
        let text = |id| self.translator.text(id).into_owned();
        Some(match request {
            DrivingRequest::Turn(Direction::Reverse) => text(MessageId::new("throttle-reverse")),
            DrivingRequest::Turn(Direction::Forward) => text(MessageId::new("throttle-forward")),
            DrivingRequest::Stop => with_address(
                self.translator,
                MessageId::new("throttle-said-stop"),
                self.locomotive.address.get(),
            ),
            DrivingRequest::Switch(number, state) => {
                let id = match state {
                    FunctionState::On => MessageId::new("throttle-said-on"),
                    FunctionState::Off => MessageId::new("throttle-said-off"),
                };
                let label = self.function_label(number);
                let label = Arguments::new().text("function", &label);
                self.translator.text_with(id, &label)
            }
            DrivingRequest::Follow | DrivingRequest::LetGo | DrivingRequest::SetSpeed(_) => {
                return None;
            }
        })
    }

    fn state(self) -> ThrottleState {
        let target = self.locomotive.target;
        let control = if self.driver.link == LinkState::Lost {
            ThrottleControl::None
        } else if target.is_none() {
            ThrottleControl::StopOnly
        } else {
            ThrottleControl::Full
        };
        ThrottleState {
            control,
            speed: target.map_or(0, |target| target.speed.get()),
            last_speed: SpeedStep::MAX.get(),
            direction: target.map(|target| match target.direction {
                Direction::Reverse => ThrottleDirection::Reverse,
                Direction::Forward => ThrottleDirection::Forward,
            }),
        }
    }

    /// The most important reason why the locomotive does not do what the user wants.
    fn notice(self) -> Option<(MessageId, ThrottleNoticeKind)> {
        if self.driver.link == LinkState::Lost {
            let text = MessageId::new("throttle-lost");
            return Some((text, ThrottleNoticeKind::Error));
        }
        let text = if self.is_stopped {
            MessageId::new("throttle-stopped")
        } else if self.locomotive.target.is_none() {
            MessageId::new("throttle-unknown")
        } else if self.driver.track_power == Some(TrackPower::Off) {
            MessageId::new("throttle-no-power")
        } else {
            return None;
        };
        Some((text, ThrottleNoticeKind::Warning))
    }

    fn is_moving(self) -> bool {
        let motions = [self.locomotive.motion, self.locomotive.target];
        let is_moving = |motion: Motion| motion.speed != SpeedStep::STOP;
        motions.into_iter().flatten().any(is_moving)
    }

    /// The speed that the command station reported.
    fn speed_texts(self) -> SpeedTexts {
        let Some(motion) = self.locomotive.motion else {
            let text = |id| self.translator.text(id).into_owned();
            let unknown = text(MessageId::new("throttle-speed-unknown"));
            return SpeedTexts {
                readout: text(MessageId::new("throttle-readout-unknown")),
                step: unknown.clone(),
                value: unknown,
            };
        };
        let [step, last] = [motion.speed, SpeedStep::MAX].map(|one| f64::from(one.get()));
        let whole = |value| Number { value, decimals: 0 };
        let values = Arguments::new()
            .number("percent", whole(step / last * 100.0))
            .number("step", whole(step))
            .number("last", whole(last));
        let text = |id| self.translator.text_with(id, &values);
        SpeedTexts {
            readout: text(MessageId::new("throttle-readout")),
            step: text(MessageId::new("throttle-step")),
            value: text(MessageId::new("throttle-speed-value")),
        }
    }

    /// Every function that the command station switches, as it is or is about to be.
    fn functions(self) -> Vec<(FunctionNumber, Option<FunctionState>)> {
        let DrivingSupport::ByAddress { last_function } = self.driver.capabilities.driving else {
            return Vec::new();
        };
        let states: Functions = self
            .locomotive
            .functions
            .updated(self.locomotive.switching_to);
        let numbers = last_function.up_to();
        numbers
            .map(|number| (number, states.state(number)))
            .collect()
    }

    fn function_label(self, number: FunctionNumber) -> String {
        let number = number.get().to_string();
        let label = Arguments::new().text("number", &number);
        let id = MessageId::new("throttle-function");
        self.translator.text_with(id, &label)
    }
}

const fn direction_name(direction: ThrottleDirection) -> MessageId {
    match direction {
        ThrottleDirection::Reverse => MessageId::new("throttle-reverse"),
        ThrottleDirection::Forward => MessageId::new("throttle-forward"),
    }
}
