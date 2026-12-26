// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The rules that every check of a Project keeps.

use spwk_plan_check::api::CheckRule;
use spwk_plan_check::api::Finding;
use spwk_plan_check::api::Report;
use spwk_ports_component::api::ExtensionPoint;
use spwk_project::api::Project;

use crate::contract::Violation;
use crate::contract::expect;

/// Checks the rules of the check port with Projects that `rule` finds nothing in and with others in
/// which it finds as many faults as given.
///
/// # Errors
///
/// Returns the first rule that the check breaks.
pub fn check_check_rule(
    rule: &dyn CheckRule,
    sound: &[Project],
    faulty: &[(Project, usize)],
) -> Result<(), Violation> {
    let find = |project: &Project| {
        let mut report = Report::new(&|| false);
        rule.check(project, &mut report);
        report.into_findings()
    };
    for project in sound {
        let nothing: Vec<Finding> = Vec::new();
        expect(
            "nothing is found where nothing is",
            &find(project),
            &nothing,
        )?;
    }
    let descriptor = rule.descriptor();
    let point = ExtensionPoint::CheckRule;
    expect(
        "a check says that it is one",
        &descriptor.extension_point,
        &point,
    )?;
    let id = descriptor.id;
    for (project, count) in faulty {
        let findings = find(project);
        expect("every fault is found once", &findings.len(), count)?;
        for finding in &findings {
            expect("a finding names its rule", &finding.rule, &id)?;
            let mut pieces = [finding.piece].into_iter().chain(finding.other);
            let is_known = pieces.all(|piece| project.track().piece(piece).is_some());
            expect("a finding is about pieces of the plan", &is_known, &true)?;
            let place = finding.place.is_finite();
            expect("a finding has a place", &place, &true)?;
        }
        expect(
            "the same Project gives the same findings",
            &find(project),
            &findings,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use spwk_geometry::api::Curve;
    use spwk_plan_check::api::LooseEnds;
    use spwk_ports_component::api::ComponentDescriptor;
    use spwk_ports_component::api::ComponentId;
    use spwk_project::api::Command;
    use spwk_project::api::Editor;

    use super::*;

    /// What a check does wrong.
    #[derive(Clone, Copy, Debug)]
    enum Fault {
        FindsWithoutReason,
        RepeatsItself,
        NamesAnother,
        KnowsNoPlace,
        IsOfAnotherKind,
    }

    /// A check of the free ends with a fault.
    #[derive(Debug)]
    struct Faulty(Fault);

    impl CheckRule for Faulty {
        fn descriptor(&self) -> ComponentDescriptor {
            let mut descriptor = LooseEnds.descriptor();
            if matches!(self.0, Fault::IsOfAnotherKind) {
                descriptor.extension_point = ExtensionPoint::Storage;
            }
            descriptor
        }

        fn check(&self, project: &Project, report: &mut Report<'_>) {
            let mut sound = Report::new(&|| false);
            LooseEnds.check(project, &mut sound);
            for mut finding in sound.into_findings() {
                match self.0 {
                    Fault::NamesAnother => finding.rule = ComponentId::new("another"),
                    Fault::KnowsNoPlace => finding.place = DVec2::NAN,
                    Fault::FindsWithoutReason | Fault::RepeatsItself | Fault::IsOfAnotherKind => {}
                }
                report.add(finding);
            }
            match self.0 {
                Fault::FindsWithoutReason => LooseEnds.check(&one_straight(), report),
                Fault::RepeatsItself => LooseEnds.check(project, report),
                Fault::NamesAnother | Fault::KnowsNoPlace | Fault::IsOfAnotherKind => {}
            }
        }
    }

    /// A Project with two free ends.
    fn one_straight() -> Project {
        let mut editor = Editor::new(Project::default());
        let layer = editor.project().track().layers()[0].id;
        let curves = vec![Curve::between(DVec2::ZERO, DVec2::X).unwrap()];
        editor
            .execute(Command::PlaceFree { curves, layer })
            .unwrap();
        editor.project().clone()
    }

    fn verdict(rule: &dyn CheckRule) -> Result<(), &'static str> {
        check_check_rule(rule, &[Project::default()], &[(one_straight(), 2)])
            .map_err(|violation| violation.rule)
    }

    #[test]
    fn a_sound_check_passes_and_each_fault_is_told() {
        assert_eq!(verdict(&LooseEnds), Ok(()));
        for (fault, rule) in [
            (
                Fault::FindsWithoutReason,
                "nothing is found where nothing is",
            ),
            (Fault::RepeatsItself, "every fault is found once"),
            (Fault::NamesAnother, "a finding names its rule"),
            (Fault::KnowsNoPlace, "a finding has a place"),
            (Fault::IsOfAnotherKind, "a check says that it is one"),
        ] {
            assert_eq!(verdict(&Faulty(fault)), Err(rule), "{fault:?}");
        }
    }
}
