// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A whole plan.

use std::collections::BTreeSet;

use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedVehicle;
use spwk_ports_interchange::api::ImportedVehicles;
use spwk_ports_interchange::api::UnusedPart;
use spwk_ports_interchange::api::VehicleProblem;
use spwk_ports_interchange::api::VehicleProblemKind;
use spwk_rolling_stock::api::NewVehicle;
use spwk_shared_kernel::api::quoted;

use crate::element_reader::Element;
use crate::element_reader::ElementReader;
use crate::element_reader::Stop;
use crate::plan_part::PlanPart;
use crate::vehicle::Description;
use crate::vehicle::Measure;

/// Further unknown kinds of elements are not told, because they no longer help.
const MOST_UNKNOWN_KINDS: usize = 20;
/// Longer names are no names of elements.
const LONGEST_NAME: usize = 100;

/// Reads the plan, or that of a layout of modules, which `text` holds.
pub(crate) fn read(text: &str) -> Result<ImportedVehicles, ImportError> {
    let mut elements = ElementReader::new(text);
    let root = elements.next().and_then(Result::ok);
    let root = root.filter(|root| matches!(root.name, "plan" | "modplan"));
    let root = root.ok_or(ImportError::OtherKind)?;
    let mut plan = Plan {
        measure: Measure::of(&root),
        read: ImportedVehicles::default(),
        entries: 0,
        unknown: BTreeSet::new(),
    };
    for element in elements {
        match element {
            Ok(element) => plan.take(&element),
            Err(Stop::Limit) => return Err(ImportError::TooLarge),
            Err(Stop::Broken(line)) => plan.tell(Some(line), VehicleProblemKind::CutOff),
        }
    }
    if plan.read.vehicles.is_empty() {
        plan.tell(None, VehicleProblemKind::NoVehicles);
    }
    Ok(plan.read)
}

#[derive(Debug)]
struct Plan<'a> {
    measure: Measure,
    read: ImportedVehicles,
    /// The vehicles of the plan that were looked at, also those that are left out.
    entries: usize,
    unknown: BTreeSet<&'a str>,
}

impl<'a> Plan<'a> {
    fn tell(&mut self, line: Option<usize>, kind: VehicleProblemKind) {
        self.read.problems.push(VehicleProblem { line, kind });
    }

    fn leave_out(&mut self, part: UnusedPart) {
        *self.read.unused.entry(part).or_default() += 1;
    }

    fn take(&mut self, element: &Element<'a>) {
        match PlanPart::of(element.name) {
            PlanPart::Vehicle => self.take_vehicle(element),
            PlanPart::Unused(part) => self.leave_out(part),
            PlanPart::Detail => {}
            PlanPart::Unknown => self.take_unknown(element),
        }
    }

    fn take_vehicle(&mut self, element: &Element<'a>) {
        if self.entries == ImportedVehicles::MOST_VEHICLES {
            return self.leave_out(UnusedPart::MoreVehicles);
        }
        self.entries += 1;
        let line = Some(element.line);
        let described = Description::read(element, self.measure);
        for part in described.unused {
            self.leave_out(part);
        }
        let Ok(vehicle) = NewVehicle::new(described.data) else {
            self.tell(line, VehicleProblemKind::Unusable);
            return;
        };
        if let Some(length) = described.odd_length {
            self.tell(line, VehicleProblemKind::OddLength(length));
        }
        self.read.vehicles.push(ImportedVehicle {
            line: element.line,
            vehicle,
        });
    }

    fn take_unknown(&mut self, element: &Element<'a>) {
        let is_name = element.name.len() <= LONGEST_NAME;
        let is_told = self.unknown.len() < MOST_UNKNOWN_KINDS;
        if is_name && is_told && self.unknown.insert(element.name) {
            let kind = VehicleProblemKind::UnknownKind(quoted(element.name, LONGEST_NAME));
            self.tell(Some(element.line), kind);
        }
    }
}
