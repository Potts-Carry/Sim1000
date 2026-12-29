// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The waypoints from which the place of another one is told, as the crew looks for them.

use super::*;

/// Its radial and its distance are first those of the place that is there.
///
/// [2: WPT-119] [2: WPT-123]
#[test]
fn another_waypoint_is_looked_for_by_its_identifier() {
    let mut crew = Crew::with_own("A");
    crew.go_to(Field::Station(0));
    crew.look_for("KEST");
    let (from, far) = crew.told();
    assert_eq!(
        (from.ident, from.kind),
        (Ident::new("KEST").unwrap(), PointKind::Airport)
    );
    // To the true west of it, where magnetic north lies ten degrees to the east.
    assert_eq!((from.tenths, far), (2_600, 540));
    assert_eq!(crew.point().at, LatLon::new(0.0, 0.0));
    assert_eq!(crew.own().window, None);
    assert_eq!(crew.own_cursor().field, Field::Radial(0));
}

/// [2: WPT-123]
#[test]
fn of_several_with_one_name_the_crew_chooses() {
    let mut crew = Crew::with_own("A");
    crew.go_to(Field::Station(0));
    crew.look_for("TO");
    let Some(PlanWindow::Duplicates { all, .. }) = crew.own().window else {
        panic!("{:?}", crew.own().window);
    };
    assert_eq!((all.all, all.selected), (3, 0));
    crew.work(&[Act::LargeFms(1)]);
    crew.work(&[Act::Enter]);
    let (from, far) = crew.told();
    assert_eq!(
        (from.kind, from.at),
        (PointKind::Vor, LatLon::new(3.0, 0.0))
    );
    assert_eq!(far, 1_801);
}

/// The small ring opens them to the left, as in the flight plan. The key that takes back leaves them first.
///
/// [2: WPT-123]
#[test]
fn a_waypoint_can_be_taken_from_the_lists() {
    let mut crew = Crew::with_own("A");
    crew.go_to(Field::Station(0));
    crew.work(&[Act::SmallFms(-1)]);
    let lists = |crew: &Crew| match crew.own().window {
        Some(PlanWindow::Entry { lists, .. }) => Some(lists.is_some()),
        _ => None,
    };
    assert_eq!(lists(&crew), Some(true));
    crew.work(&[Act::Clear]);
    assert_eq!(lists(&crew), Some(false));
    crew.work(&[Act::Clear]);
    assert_eq!(lists(&crew), None);
    assert_eq!(crew.told().0.ident, *"TOP");

    // From the plan, which is empty, to the nearest airports. One has a runway as the crew wants it.
    crew.work(&[Act::SmallFms(-1), Act::SmallFms(1), Act::LargeFms(1)]);
    crew.work(&[Act::Enter]);
    assert_eq!(crew.own().window, None);
    assert_eq!(crew.told().0.ident, *"KLSD");
}

/// Nor is one that the database may have and does not tell, or where nobody knows magnetic north. What was there
/// stays.
///
/// [2: WPT-123 failure] [2: WPT-124]
#[test]
fn what_cannot_be_a_reference_is_none() {
    let mut crew = Crew::with_own("A");
    let point = crew.point();
    crew.go_to(Field::Station(0));
    crew.look_for("A");
    assert_eq!(crew.own().fault, Some(UserFault::Itself));
    crew.work(&[Act::Enter]);
    assert_eq!((crew.own().fault, crew.own().window), (None, None));
    // One of the database may have the same name.
    let there = at("A", PointKind::Fix, [0.0, 0.5]);
    crew.world.others.push(there);
    crew.look_for("A");
    crew.work(&[Act::LargeFms(1), Act::Enter]);
    assert_eq!(
        (crew.told().0.kind, crew.point().at),
        (PointKind::Fix, point.at)
    );
    crew.world.others.pop();
    crew.go_to(Field::Station(0));
    let point = crew.point();

    // Nobody has this name: the entry stays there to be corrected.
    crew.look_for("ZZ");
    assert_eq!(crew.own().fault, None);
    assert!(crew.own().window.is_some());
    crew.work(&[Act::Clear]);
    assert!(crew.own().window.is_none());

    crew.set_east(|at| (at.lat_deg != 0.0).then_some(20.0));
    crew.look_for("KEST");
    assert_eq!(crew.own().fault, Some(UserFault::NoVariation));
    crew.work(&[Act::Clear]);
    assert_eq!(crew.point(), point);

    crew.broken = Some(Failing(few(), 0, NavDbError::Unreadable));
    crew.look_for("KEST");
    assert_eq!(crew.own().fault, Some(UserFault::Unreadable));
    crew.work(&[Act::Clear]);
    assert_eq!(crew.point(), point);
    assert_eq!(crew.own_cursor().field, Field::Station(0));
}

/// Another waypoint of the crew can be one, and may be deleted or moved after that.
///
/// [2: WPT-120]
#[test]
fn a_waypoint_told_from_another_of_the_crew_stays_without_it() {
    let mut crew = Crew::with_own("A");
    crew.go_to(Field::Name);
    crew.flight.at = Some(LatLon::new(0.0, 0.5));
    crew.make("B");
    crew.go_to(Field::Station(0));
    crew.look_for("A");
    let (from, far) = crew.told();
    assert_eq!((from.kind, from.tenths, far), (PointKind::User, 800, 300));
    crew.flight
        .deck
        .counted
        .points
        .delete(Ident::new("A").unwrap());
    crew.work(&[Act::LargeFms(1)]);
    crew.go_to(Field::Distance);
    crew.figures("0600");
    assert_eq!(crew.told().1, 600);
    assert!(is_at(
        &crew.point(),
        LatLon::new(0.0, 0.0).moved(90.0, 60.0)
    ));
}
