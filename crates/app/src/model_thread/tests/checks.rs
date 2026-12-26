// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The findings beside the edits.

use glam::DVec2;
use spwk_geometry::api::Curve;
use spwk_plan_check::api::Severity;

use super::*;

/// The state after `request` once the checks have seen it.
fn checked(desk: &mut ModelThread, request: ProjectRequest) -> ProjectState {
    ask(desk, request);
    while desk.state().checks == Work::Busy {
        thread::yield_now();
    }
    desk.state().clone()
}

fn straight(desk: &mut ModelThread, from: f64, to: f64) -> ProjectRequest {
    let layer = settled(desk).project.track().layers()[0].id;
    let curve = Curve::between(DVec2::new(from, 0.0), DVec2::new(to, 0.0)).unwrap();
    let curves = vec![curve];
    ProjectRequest::Edit(Command::PlaceFree { curves, layer })
}

#[test]
fn findings_follow_every_edit() {
    let severities = |state: &ProjectState| -> Vec<Severity> {
        state.findings.iter().map(|one| one.severity).collect()
    };
    with_desk(|desk| {
        let request = straight(desk, 0.0, 100.0);
        let state = checked(desk, request);
        assert_eq!(severities(&state), [Severity::Note; 2]);
        let request = straight(desk, 102.0, 200.0);
        let state = checked(desk, request);
        let expected = [
            Severity::Warning,
            Severity::Note,
            Severity::Note,
            Severity::Note,
        ];
        assert_eq!(severities(&state), expected);
        let state = checked(desk, ProjectRequest::Undo);
        assert_eq!(severities(&state), [Severity::Note; 2]);
        let state = checked(desk, ProjectRequest::New);
        assert_eq!(severities(&state), []);
    });
}

#[test]
fn a_message_without_a_change_keeps_the_snapshot() {
    with_desk(|desk| {
        let before = checked(desk, add_layer("one"));
        let after = checked(desk, ProjectRequest::Redo);
        assert!(Arc::ptr_eq(&before.project, &after.project));
    });
}
