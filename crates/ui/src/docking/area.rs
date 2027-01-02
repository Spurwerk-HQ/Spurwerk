// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How the panels share the space of one window.

use std::ops::RangeInclusive;

use crate::docking::panel::Panel;

/// The share of a new part beside others of the usual size.
const USUAL_SHARE: f32 = 1.0;
/// The extremes of a share, between which no product of nested ones runs out of digits.
const SHARES: RangeInclusive<f32> = 1e-6..=1e6;

/// A part of a window: panels in one place, or a split into further parts.
#[derive(Clone, Debug, PartialEq)]
pub enum Area {
    /// Panels in one place.
    Group(Group),
    /// Parts beside or below each other.
    Split(Split),
}

/// Panels in one place, of which one is seen; there is at least one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    panels: Vec<Panel>,
    active: usize,
}

/// Parts in a line; there are at least two, and none is a split in the same direction.
#[derive(Clone, Debug, PartialEq)]
pub struct Split {
    direction: Direction,
    parts: Vec<Part>,
}

/// One part of a split.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    /// The size in relation to the other parts; positive and finite.
    pub share: f32,
    /// What the part holds.
    pub area: Area,
}

/// How the parts of a split lie.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    /// Beside each other, from left to right.
    Row,
    /// Below each other, from top to bottom.
    Column,
}

/// Where a panel goes in relation to another one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Side {
    /// Into the same group.
    Same,
    Left,
    Right,
    Above,
    Below,
}

impl Side {
    pub(crate) const ALL: [Self; 5] = [
        Self::Same,
        Self::Left,
        Self::Right,
        Self::Above,
        Self::Below,
    ];
}

impl Area {
    /// Panels in one place with the one at `active` in front, or `None` without panels.
    #[must_use]
    pub fn group(panels: Vec<Panel>, active: usize) -> Option<Self> {
        let last = panels.len().checked_sub(1)?;
        let active = active.min(last);
        Some(Self::Group(Group { panels, active }))
    }

    /// Parts in a line, or what is left of them when a split is not needed.
    #[must_use]
    pub fn split(direction: Direction, parts: Vec<Part>) -> Option<Self> {
        let mut parts = joined(direction, parts);
        if parts.len() < 2 {
            return parts.pop().map(|part| part.area);
        }
        Some(Self::Split(Split { direction, parts }))
    }

    /// The panels from the first part to the last.
    #[must_use]
    pub fn panels(&self) -> Vec<Panel> {
        self.groups()
            .into_iter()
            .flat_map(|group| group.panels.iter().copied())
            .collect()
    }

    /// The groups from the first part to the last.
    pub(crate) fn groups(&self) -> Vec<&Group> {
        match self {
            Self::Group(group) => vec![group],
            Self::Split(split) => {
                let parts = split.parts.iter();
                parts.flat_map(|part| part.area.groups()).collect()
            }
        }
    }

    /// The part that the indices of `path` lead to.
    pub(crate) fn at(&self, path: &[usize]) -> Option<&Self> {
        let Some((first, rest)) = path.split_first() else {
            return Some(self);
        };
        match self {
            Self::Group(_) => None,
            Self::Split(split) => split.parts.get(*first)?.area.at(rest),
        }
    }

    /// The group that holds `panel`.
    pub(crate) fn group_of(&self, panel: Panel) -> Option<&Group> {
        let mut groups = self.groups().into_iter();
        groups.find(|group| group.panels.contains(&panel))
    }

    /// Keeps the panels that `keep` accepts, or `None` when none is left.
    pub(crate) fn retain(self, keep: &mut impl FnMut(Panel) -> bool) -> Option<Self> {
        match self {
            Self::Group(group) => {
                let mut active = group.active;
                let mut kept = Vec::with_capacity(group.panels.len());
                for (index, panel) in group.panels.into_iter().enumerate() {
                    if keep(panel) {
                        kept.push(panel);
                    } else if index < group.active {
                        active -= 1;
                    }
                }
                Self::group(kept, active)
            }
            Self::Split(Split { direction, parts }) => {
                let parts = parts.into_iter().filter_map(|part| {
                    let area = part.area.retain(keep)?;
                    Some(Part { area, ..part })
                });
                Self::split(direction, parts.collect())
            }
        }
    }

    /// Puts `panel` in front of the first group.
    #[must_use]
    pub(crate) fn with_first(self, panel: Panel) -> Self {
        let first = self.groups().first().and_then(|group| group.active());
        match first {
            Some(first) => self.with(panel, first, Side::Same),
            None => self,
        }
    }

    /// Puts `panel` at a side of `target`; nothing changes when `target` is not here.
    #[must_use]
    pub(crate) fn with(self, panel: Panel, target: Panel, side: Side) -> Self {
        match self {
            Self::Group(mut group) if group.panels.contains(&target) => {
                let (direction, is_first) = match side {
                    Side::Same => {
                        group.active = group.panels.len();
                        group.panels.push(panel);
                        return Self::Group(group);
                    }
                    Side::Left => (Direction::Row, true),
                    Side::Right => (Direction::Row, false),
                    Side::Above => (Direction::Column, true),
                    Side::Below => (Direction::Column, false),
                };
                let new = Self::Group(Group {
                    panels: vec![panel],
                    active: 0,
                });
                let mut parts = vec![new, Self::Group(group)];
                if !is_first {
                    parts.reverse();
                }
                let parts = parts.into_iter().map(|area| Part {
                    share: USUAL_SHARE,
                    area,
                });
                let parts = parts.collect();
                Self::Split(Split { direction, parts })
            }
            Self::Group(_) => self,
            Self::Split(Split { direction, parts }) => {
                let parts = parts.into_iter().map(|part| Part {
                    area: part.area.with(panel, target, side),
                    ..part
                });
                let parts = joined(direction, parts.collect());
                Self::Split(Split { direction, parts })
            }
        }
    }

    /// Moves the line behind the part at `index` of the split at `path` by `distance` points.
    ///
    /// `lengths` are the present lengths of the parts on both sides of the line. Neither gets
    /// shorter than `shortest`.
    pub(crate) fn move_line(
        &mut self,
        path: &[usize],
        index: usize,
        lengths: [f32; 2],
        (distance, shortest): (f32, f32),
    ) {
        let Self::Split(split) = self else {
            return;
        };
        if let [first, rest @ ..] = path {
            if let Some(part) = split.parts.get_mut(*first) {
                part.area
                    .move_line(rest, index, lengths, (distance, shortest));
            }
            return;
        }
        let Some([before, after]) = split.parts.get_mut(index..index + 2) else {
            return;
        };
        let length = lengths[0] + lengths[1];
        let longest = length - shortest;
        if longest < shortest {
            return;
        }
        let share = before.share + after.share;
        let moved = (lengths[0] + distance).clamp(shortest, longest);
        before.share = share * moved / length;
        after.share = share * (length - moved) / length;
    }

    /// Brings `panel` to the front of its group.
    pub(crate) fn activate(&mut self, panel: Panel) {
        match self {
            Self::Group(group) => {
                if let Some(index) = group.panels.iter().position(|one| *one == panel) {
                    group.active = index;
                }
            }
            Self::Split(split) => {
                for part in &mut split.parts {
                    part.area.activate(panel);
                }
            }
        }
    }
}

impl Group {
    /// The panels in the order of their tabs.
    #[must_use]
    pub fn panels(&self) -> &[Panel] {
        &self.panels
    }

    /// The place of the panel in front.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// The panel in front.
    pub(crate) fn active(&self) -> Option<Panel> {
        self.panels.get(self.active).copied()
    }
}

impl Split {
    /// How the parts lie.
    #[must_use]
    pub const fn direction(&self) -> Direction {
        self.direction
    }

    /// The parts from left to right or from top to bottom.
    #[must_use]
    pub fn parts(&self) -> &[Part] {
        &self.parts
    }
}

/// The share within its extremes, or the usual one for a share that gives a part no space.
const fn usable(share: f32) -> f32 {
    if share.is_finite() && share > 0.0 {
        share.clamp(*SHARES.start(), *SHARES.end())
    } else {
        USUAL_SHARE
    }
}

/// The parts of a split in `direction`, with splits in the same direction taken apart.
fn joined(direction: Direction, parts: Vec<Part>) -> Vec<Part> {
    let mut joined = Vec::with_capacity(parts.len());
    for Part { share, area } in parts {
        let share = usable(share);
        match area {
            Area::Split(inner) if inner.direction == direction => {
                let whole: f32 = inner.parts.iter().map(|part| part.share).sum();
                joined.extend(inner.parts.into_iter().map(|part| Part {
                    share: usable(share * part.share / whole),
                    ..part
                }));
            }
            area @ (Area::Group(_) | Area::Split(_)) => joined.push(Part { share, area }),
        }
    }
    joined
}
