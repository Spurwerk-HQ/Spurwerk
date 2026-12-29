// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The settings portal of the desktop (`org.freedesktop.portal.Settings`) with the keys of the
//! `appearance` namespace and those that GNOME adds.

use std::ops::ControlFlow;

use spwk_ports_platform::api::ColourScheme;
use spwk_ports_platform::api::InputCapabilities;
use spwk_ports_platform::api::LookAsks;
use spwk_ports_platform::api::PlatformContrast;
use spwk_ports_platform::api::PlatformLook;
use spwk_ports_platform::api::PlatformMotion;
use spwk_ports_platform::api::PlatformScheme;
use spwk_ports_platform::api::TextScale;
use zbus::blocking::Connection;
use zbus::blocking::Proxy;
use zbus::zvariant::OwnedValue;
use zbus::zvariant::Value;

const APPEARANCE: &str = "org.freedesktop.appearance";
const GNOME_INTERFACE: &str = "org.gnome.desktop.interface";

/// The portal tells of every change, so nothing has to be asked for.
pub(super) fn follow(_asks: &LookAsks, report: &mut dyn FnMut(PlatformLook) -> ControlFlow<()>) {
    // Without a portal nothing is known, now or later.
    if follow_portal(report).is_err() {
        let _flow = report(PlatformLook::default());
    }
}

fn follow_portal(report: &mut dyn FnMut(PlatformLook) -> ControlFlow<()>) -> zbus::Result<()> {
    let connection = Connection::session()?;
    let portal = Proxy::new(
        &connection,
        "org.freedesktop.portal.Desktop",
        "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.Settings",
    )?;
    let mut changes = portal.receive_signal("SettingChanged")?;
    let read = |namespace: &str, key: &str| read_setting(&portal, namespace, key);
    while report(look(read)).is_continue() && changes.next().is_some() {}
    Ok(())
}

/// The value of a setting; portals before version 2 know only `Read`.
fn read_setting(portal: &Proxy<'_>, namespace: &str, key: &str) -> Option<OwnedValue> {
    let setting = (namespace, key);
    let value = portal.call("ReadOne", &setting);
    value.or_else(|_| portal.call("Read", &setting)).ok()
}

/// What the values that `read` finds mean together.
fn look(read: impl Fn(&str, &str) -> Option<OwnedValue>) -> PlatformLook {
    let choice = |key| {
        let value = read(APPEARANCE, key)?;
        inner(&value).downcast_ref::<u32>().ok()
    };
    let scheme = match choice("color-scheme") {
        Some(1) => PlatformScheme::Prefers(ColourScheme::Dark),
        Some(2) => PlatformScheme::Prefers(ColourScheme::Light),
        Some(_) => PlatformScheme::NoPreference,
        None => PlatformScheme::Unreported,
    };
    let contrast = match choice("contrast") {
        Some(1) => PlatformContrast::High,
        Some(_) => PlatformContrast::Normal,
        None => PlatformContrast::Unreported,
    };
    let animations = read(GNOME_INTERFACE, "enable-animations");
    let has_animations = animations.and_then(|value| inner(&value).downcast_ref::<bool>().ok());
    let motion = match (choice("reduced-motion"), has_animations) {
        (Some(1), _) | (_, Some(false)) => PlatformMotion::Reduced,
        (None, None) => PlatformMotion::Unreported,
        (Some(_), _) | (None, Some(true)) => PlatformMotion::Full,
    };
    let factor = read(GNOME_INTERFACE, "text-scaling-factor");
    let factor = factor.and_then(|value| inner(&value).downcast_ref::<f64>().ok());
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the factor has few decimals"
    )]
    let text_scale = factor.map_or(TextScale::NORMAL, |factor| TextScale::new(factor as f32));
    PlatformLook {
        scheme,
        contrast,
        motion,
        text_scale,
        input: InputCapabilities::Unknown,
        cursor_width: None,
    }
}

/// The value inside the variants around it, of which `Read` adds one.
fn inner<'a>(value: &'a Value<'a>) -> &'a Value<'a> {
    let mut value = value;
    while let Value::Value(content) = value {
        value = content;
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owned(value: Value<'_>) -> OwnedValue {
        OwnedValue::try_from(value).unwrap()
    }

    #[test]
    fn a_desktop_without_settings_reports_nothing() {
        assert_eq!(look(|_, _| None), PlatformLook::default());
    }

    #[test]
    fn every_setting_is_understood_with_and_without_a_variant_around_it() {
        let wrapped = |value| Value::Value(Box::new(value));
        for wrap in [|value| value, wrapped] {
            let look = look(|_, key| {
                Some(owned(wrap(match key {
                    "color-scheme" | "contrast" => Value::U32(1),
                    "enable-animations" => Value::Bool(false),
                    "text-scaling-factor" => Value::F64(1.5),
                    _ => return None,
                })))
            });
            let expected = PlatformLook {
                scheme: PlatformScheme::Prefers(ColourScheme::Dark),
                contrast: PlatformContrast::High,
                motion: PlatformMotion::Reduced,
                text_scale: TextScale::new(1.5),
                input: InputCapabilities::Unknown,
                cursor_width: None,
            };
            assert_eq!(look, expected);
        }
    }

    #[test]
    fn no_preference_is_not_the_same_as_no_report() {
        let look = look(|namespace, _| (namespace == APPEARANCE).then(|| owned(Value::U32(0))));
        let expected = PlatformLook {
            scheme: PlatformScheme::NoPreference,
            contrast: PlatformContrast::Normal,
            motion: PlatformMotion::Full,
            ..PlatformLook::default()
        };
        assert_eq!(look, expected);
    }

    #[test]
    fn a_value_of_another_type_counts_as_none() {
        let look = look(|_, _| Some(owned(Value::from("dark"))));
        assert_eq!(look, PlatformLook::default());
    }
}
