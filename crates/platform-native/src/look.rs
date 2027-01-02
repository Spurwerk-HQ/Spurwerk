// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How the user wants programs to look and move, read from the platform (R-UI-10, R-UI-26).

#[cfg(target_os = "linux")]
mod portal;
#[cfg(windows)]
mod win_rt;

use std::ops::ControlFlow;

use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_ports_platform::api::LookAsks;
use spwk_ports_platform::api::LookSource;
use spwk_ports_platform::api::PlatformLook;
use spwk_shared_kernel::api::MessageId;

/// Reads the settings of Windows and, on Linux, those of the settings portal; macOS reports
/// nothing.
#[derive(Clone, Copy, Debug, Default)]
pub struct NativeLook;

impl NativeLook {
    /// What this service says about itself in the component list.
    pub const DESCRIPTOR: ComponentDescriptor = ComponentDescriptor {
        id: ComponentId::new("platform.look"),
        name: MessageId::new("platform-look"),
        description: MessageId::new("platform-look-description"),
        extension_point: ExtensionPoint::PlatformService,
        origin: Origin::BuiltIn,
    };
}

impl LookSource for NativeLook {
    fn follow(&self, asks: &LookAsks, report: &mut dyn FnMut(PlatformLook) -> ControlFlow<()>) {
        follow(asks, report);
    }
}

#[cfg(windows)]
use win_rt::follow;

#[cfg(target_os = "linux")]
use portal::follow;

#[cfg(not(any(windows, target_os = "linux")))]
fn follow(_asks: &LookAsks, report: &mut dyn FnMut(PlatformLook) -> ControlFlow<()>) {
    // With one report there is nothing to stop.
    let _flow = report(PlatformLook::default());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_platform_reports_at_once() {
        let mut reports = 0;
        NativeLook.follow(&LookAsks::new(), &mut |_| {
            reports += 1;
            ControlFlow::Break(())
        });
        assert_eq!(reports, 1);
    }
}
