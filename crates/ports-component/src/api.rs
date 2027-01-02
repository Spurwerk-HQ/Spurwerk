// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

use spwk_shared_kernel::api::MessageId;

/// The stable ID of a component.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ComponentId(&'static str);

impl ComponentId {
    /// Names a component; the ID stays the same in every version.
    #[must_use]
    pub const fn new(id: &'static str) -> Self {
        Self(id)
    }

    /// The ID as settings store it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

/// The extension point whose port a component implements.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ExtensionPoint {
    /// A service of the operating system.
    PlatformService,
    /// The persistence of one kind of data.
    Storage,
    /// A check of a Project.
    CheckRule,
    /// The writing of a file that others read.
    Exporter,
    /// The reading of files of other programs.
    Importer,
    /// A part of the user interface, such as a workspace.
    UiContribution,
}

/// Where a component comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Origin {
    /// A part of the program, with the program's version and licence.
    BuiltIn,
}

/// What a component says about itself, readable without constructing the component (R-EXT-4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentDescriptor {
    /// The stable ID.
    pub id: ComponentId,
    /// The name in the component list.
    pub name: MessageId,
    /// One sentence on what the component does.
    pub description: MessageId,
    /// What the component plugs into.
    pub extension_point: ExtensionPoint,
    /// Where the component comes from.
    pub origin: Origin,
}
