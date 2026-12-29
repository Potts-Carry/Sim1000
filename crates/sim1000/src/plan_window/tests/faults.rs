// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The notices over the plan that nobody answers.

use super::*;

/// [2: WPT-104]
#[test]
fn faults_stand_without_answers() {
    for (fault, words) in [
        (
            PlanFault::UserPointsFull,
            &[
                "User waypoint list is full.",
                "Delete unnecessary waypoints.",
            ][..],
        ),
        (
            PlanFault::UserPointExists,
            &["User waypoint already exists."][..],
        ),
        (
            PlanFault::NoProcedure,
            &["Procedure is no longer available.", "It has been removed."][..],
        ),
        (
            PlanFault::NoWaypoint,
            &[
                "User waypoint was moved or deleted.",
                "Remove it from flight plan.",
            ][..],
        ),
        (
            PlanFault::NameFlown,
            &["Name is in use for navigation.", "Choose another name."][..],
        ),
        (
            PlanFault::DatabaseUnreadable,
            &[
                "Navigation database cannot be read.",
                "No waypoint is created.",
            ][..],
        ),
    ] {
        for seen in both(PlanWindow::Fault(fault)) {
            let white = all(&seen, WHITE);
            for word in words {
                assert!(white.iter().any(|one| one == word), "{word} in {white:?}");
            }
            assert!(all(&seen, BLACK).is_empty());
        }
    }
}
