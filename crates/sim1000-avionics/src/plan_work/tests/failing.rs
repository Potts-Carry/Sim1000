// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A database that answers while the letters are entered, and fails when the crew confirms.

use avionics_base::navdata::NavDbError;

use super::found::{entry, letters, tried};
use super::*;
use crate::waypoint::tests::{Failing, few};

const TOLD: Option<PlanWindow> = Some(PlanWindow::Fault(PlanFault::DatabaseUnreadable));

fn fail(tried: &mut Tried) {
    tried.database = Box::new(Failing(few(), 0, NavDbError::Unreadable));
}

fn kinds(tried: &Tried) -> Vec<PointKind> {
    let legs = tried.plan.navigation().plan().legs().iter();
    legs.map(|leg| leg.ends_at().unwrap().kind).collect()
}

/// The window shows the airport. The crew's own waypoint of that name, or a new one, is not what it confirms.
///
/// [2: WPT-105 failure]
#[test]
fn no_other_comes_in_place_of_the_one_that_is_shown() {
    for own in [None, Some(40.0)] {
        let mut tried = tried();
        if let Some(north) = own {
            assert!(tried.points.make(name("KAAA"), LatLon::new(north, 0.0)));
        }
        letters(&mut tried, &[11]);
        let shown = entry(&tried).1.unwrap();
        assert_eq!(shown.waypoint.kind, PointKind::Airport);
        assert_eq!(shown.has_others, own.is_some());
        fail(&mut tried);
        tried.enter();
        assert_eq!((tried.window(), tried.names().len()), (TOLD, 0));
    }
}

/// The nearest of several is the one of the crew, and it is shown. Which one is meant is not known without the
/// others. Entered again, it is the only one that can be found.
#[test]
fn one_of_several_is_not_taken_without_the_others() {
    let mut tried = tried();
    assert!(tried.points.make(name("KAAA"), LatLon::new(0.6, 0.0)));
    letters(&mut tried, &[11]);
    let shown = entry(&tried).1.unwrap();
    assert_eq!(
        (shown.waypoint.kind, shown.has_others),
        (PointKind::User, true)
    );
    fail(&mut tried);
    tried.enter();
    assert_eq!(tried.window(), TOLD);
    tried.enter();
    letters(&mut tried, &[11]);
    tried.enter();
    assert_eq!(kinds(&tried), [PointKind::User]);
}

/// The list neither goes nor becomes shorter without a word. The crew's own waypoint needs no database.
#[test]
fn the_list_of_one_name_does_not_go_in_silence() {
    for clicks in [0, 1] {
        let mut tried = tried();
        assert!(tried.points.make(name("IA"), LatLon::new(0.6, 0.0)));
        letters(&mut tried, &[9]);
        tried.enter();
        fail(&mut tried);
        tried.small(clicks);
        assert!(matches!(
            tried.window(),
            Some(PlanWindow::Duplicates { all, .. }) if (all.all, all.selected) == (4, 0)
        ));
        tried.enter();
        assert_eq!(kinds(&tried), [PointKind::User]);
    }
    let mut tried = tried();
    letters(&mut tried, &[9]);
    tried.enter();
    fail(&mut tried);
    tried.enter();
    assert_eq!((tried.window(), tried.names().len()), (TOLD, 0));
}

/// The search by letters found nothing, and the name is there: it is shown before it can be confirmed.
#[test]
fn what_was_not_shown_is_shown_first() {
    let mut tried = tried();
    fail(&mut tried);
    letters(&mut tried, &[11, 1, 1, 1]);
    assert_eq!(entry(&tried).1, None);
    tried.database = Box::new(few());
    tried.enter();
    let (word, found) = entry(&tried);
    assert_eq!(
        (&*word, found.unwrap().waypoint.kind),
        ("KAAA  ", PointKind::Airport)
    );
    assert!(tried.names().is_empty());
    tried.enter();
    assert_eq!(tried.names(), ["KAAA"]);
}
