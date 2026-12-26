// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user can change about the program, and where it is kept.

use std::collections::BTreeMap;
use std::fmt::Debug;

use spwk_ports_platform::api::Shortcut;
use spwk_shared_kernel::api::LengthUnit;
use spwk_ui_canvas::api::Wheel;

use crate::autosave::Autosave;
use crate::docking::arrangement::Arrangements;
use crate::docking::arrangement::WindowPlace;
use crate::docking::monitor::ChosenMonitor;
use crate::look::LookPreferences;
use crate::recent_projects::RecentProjects;

/// The shortcuts that differ from the defaults, by command ID; `None` where no keys start the
/// command.
pub type ShortcutChanges = BTreeMap<String, Option<Shortcut>>;

/// What the user chose; `None` leaves the choice to the program.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Preferences {
    /// The BCP 47 tag of the language.
    pub language: Option<String>,
    /// Themes and motion.
    pub look: LookPreferences,
    /// The size of the user interface.
    pub scale: UiScale,
    /// The changed shortcuts.
    pub shortcuts: ShortcutChanges,
    /// Where the main window was last while it did not fill a monitor.
    pub window: Option<WindowPlace>,
    /// The monitor that the main window fills.
    pub full_screen: Option<ChosenMonitor>,
    /// The panels of the workspaces that the user arranged.
    pub arrangements: Arrangements,
    /// Whether the notice about floating windows comes up.
    pub floating_notice: FloatingNotice,
    /// Whether a start offers to delete the data of other pre-releases.
    pub pre_release_question: PreReleaseQuestion,
    /// How the program reaches the desktop in a Wayland session.
    pub display: DisplayPath,
    /// What the mouse wheel does on plans.
    pub wheel: Wheel,
    /// How the user reads and types lengths.
    pub lengths: LengthUnit,
    /// How the program keeps earlier versions of Projects.
    pub autosave: Autosave,
    /// The files of the Projects that were open last.
    pub recent_projects: RecentProjects,
}

/// Whether a new floating window comes with the notice that docked panels are the accessible way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FloatingNotice {
    /// It comes up while a screen reader or the like is in use.
    #[default]
    Wanted,
    /// The user does not want to see it again.
    Unwanted,
}

/// Whether a start offers to delete the data of other pre-releases.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PreReleaseQuestion {
    /// It asks as long as there is such data.
    #[default]
    Wanted,
    /// It does not ask.
    Unwanted,
}

/// How the program reaches the desktop in a Wayland session, from its next start (ADR-0040).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DisplayPath {
    /// Through Wayland itself.
    #[default]
    Native,
    /// As an X11 client, if an X server answers.
    XWayland,
}

/// The size of everything the program shows, in per cent of the normal size (R-UI-4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UiScale(u8);

impl UiScale {
    const SMALLEST: u8 = 80;
    const NORMAL: u8 = 100;
    const LARGEST: u8 = 200;

    /// The scales that the settings offer.
    pub(crate) const STEPS: [Self; 8] = [
        Self(Self::SMALLEST),
        Self(90),
        Self(Self::NORMAL),
        Self(110),
        Self(125),
        Self(150),
        Self(175),
        Self(Self::LARGEST),
    ];

    /// A scale from 80 to 200 per cent, or `None` for another number.
    #[must_use]
    pub fn from_percent(percent: u16) -> Option<Self> {
        let percent = u8::try_from(percent).ok()?;
        (Self::SMALLEST..=Self::LARGEST)
            .contains(&percent)
            .then_some(Self(percent))
    }

    /// The scale in per cent.
    #[must_use]
    pub const fn percent(self) -> u8 {
        self.0
    }

    /// The scale as a factor of the normal size.
    pub(crate) fn factor(self) -> f32 {
        f32::from(self.0) / f32::from(Self::NORMAL)
    }
}

impl Default for UiScale {
    fn default() -> Self {
        Self(Self::NORMAL)
    }
}

/// Keeps the preferences after the program ends.
pub trait PreferenceStore: Debug {
    /// Begins to write `preferences` without waiting for the disk.
    fn save(&mut self, preferences: &Preferences);

    /// What became of the last save.
    fn state(&mut self) -> SaveState;
}

/// What became of a save.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveState {
    /// Everything is written.
    Saved,
    /// The disk is still at work.
    Saving,
    /// Nothing was written.
    Failed(SaveFailure),
}

/// Why nothing was written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveFailure {
    /// The present file cannot be read and must not be lost.
    Protected,
    /// The file cannot be written.
    NotWritten,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scale_runs_from_80_to_200_per_cent() {
        for (percent, is_scale) in [
            (79, false),
            (80, true),
            (133, true),
            (200, true),
            (201, false),
        ] {
            let scale = UiScale::from_percent(percent);
            assert_eq!(scale.is_some(), is_scale, "{percent}");
        }
        assert_eq!(UiScale::from_percent(336), None);
        assert!(UiScale::STEPS.is_sorted());
        assert!(UiScale::STEPS.contains(&UiScale::default()));
    }
}
