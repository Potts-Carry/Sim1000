// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A waypoint of the crew that cannot be made from the flight plan.

use std::borrow::ToOwned;

use super::*;

/// [2: WPT-094 failure] [2: WPT-137 failure]
#[test]
fn without_a_place_for_it_none_is_made() {
    let mut tried = Tried::new();
    tried.here = Here::default();
    tried.letter(3);
    tried.enter();
    let fault = Some(PlanWindow::Fault(PlanFault::NoPosition));
    assert_eq!((tried.window(), tried.names().len()), (fault, 4));
    assert!(tried.points.get(name("C")).is_none());
}

/// The plan keeps the waypoint that the crew has deleted, and its name stands for that place there.
///
/// [2: WPT-137]
#[test]
fn a_name_that_the_plan_has_makes_no_other_waypoint() {
    let mut tried = Tried::new();
    let ask_and_confirm = |tried: &mut Tried| {
        tried.letter(3);
        assert_eq!(tried.asks(), Some((PlanQuestion::Make(name("C")), true)));
        tried.enter();
    };
    tried.large(1);
    ask_and_confirm(&mut tried);
    assert!(tried.points.get(name("C")).is_some());
    tried.points.delete(name("C"));
    let before = tried.names();
    assert!(before.contains(&"C".to_owned()));
    ask_and_confirm(&mut tried);
    let fault = Some(PlanWindow::Fault(PlanFault::NameFlown));
    assert_eq!((tried.window(), tried.names()), (fault, before));
    assert!(tried.points.get(name("C")).is_none());
}
