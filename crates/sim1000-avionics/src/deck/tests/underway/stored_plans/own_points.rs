// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A stored plan with a waypoint of the crew, which is moved, renamed or deleted afterwards.

use avionics_plan::{LegSource, Navigation, PlanLeg};

use super::changed::EDIT;
use super::*;
use crate::stored_plans::StoredFault;
use crate::user_points::{UserPoint, UserPoints};
use crate::waypoint::Waypoint;

const HERE: LatLon = LatLon::new(0.3, 0.3);
const THERE: LatLon = LatLon::new(0.5, 0.2);
const ACTIVATE: Act = Act::Softkey(5);

fn named(name: &str) -> Ident {
    Ident::new(name).unwrap()
}

/// The leg to the waypoint A, and not that to a point on the way before it.
fn it_in(navigation: &Navigation<LEGS>) -> Option<&PlanLeg> {
    let mut legs = navigation.plan().legs().iter();
    legs.find(|leg| {
        let is_it = leg.point().is_some_and(|point| point.ident == named("A"));
        is_it && *leg.source() == LegSource::Own
    })
}

/// The page of the stored plans with the cursor on one that has the waypoint A of the crew behind ONE and TWO. A point
/// `along` the way is measured from the leg at the place in it, so many miles behind that.
fn with_own(along: Option<(usize, f64)>) -> Flight {
    with_own_and(along, |_| ())
}

/// The same with a plan that is changed once more before it is stored.
fn with_own_and(along: Option<(usize, f64)>, change: impl FnOnce(&mut FlightPlan)) -> Flight {
    let mut flight = Flight::new(&[]);
    let points = flight.own_points();
    assert!(points.make(named("A"), HERE));
    let point = Waypoint::of_the_crew(points.get(named("A")).unwrap()).point();
    let mut own = plan(&[&two_points]);
    own.command(&PlanCommand::Insert {
        point,
        before: None,
    });
    if let Some((place, nm)) = along {
        let of = own.navigation().plan().legs().get(place).unwrap().id();
        own.command(&PlanCommand::InsertAlong { of, nm });
        let legs = own.navigation().plan().legs();
        let is_along = |leg: &PlanLeg| matches!(leg.source(), LegSource::Along(_));
        assert!(legs.iter().any(is_along));
    }
    change(&mut own);
    flight.stored.keep(&own).unwrap();
    flight.open_catalogue();
    flight.set_up(&[Act::PushFms]);
    flight
}

fn move_it(points: &mut UserPoints) {
    let point = *points.get(named("A")).unwrap();
    assert!(points.replace(UserPoint { at: THERE, ..point }));
}

impl Flight {
    fn own_points(&mut self) -> &mut UserPoints {
        &mut self.deck.counted.points
    }

    /// Where the active plan has the waypoint.
    fn flown_place(&self) -> Option<LatLon> {
        it_in(self.deck.navigation())?.known_end()
    }
}

/// [2: FPL-248]
#[test]
fn a_stored_plan_leads_to_where_the_waypoint_is_now() {
    let mut flight = with_own(None);
    let on_the_shelf = flight.stored.on_the_shelf(0);
    flight.set_up(&[ACTIVATE, Act::Enter]);
    assert_eq!(flight.flown_place(), Some(HERE));
    let changes = flight.deck.counted.plan.changes();
    move_it(flight.own_points());
    flight.set_up(&[Act::Softkey(6), Act::Enter]);
    assert_eq!(flight.catalogue().fault, None);
    assert_ne!(flight.deck.counted.plan.changes(), changes);
    assert_eq!(flight.flown_place(), Some(THERE));
    // It is looked up whenever the plan is read, and stays as it was stored.
    assert_eq!(flight.stored.on_the_shelf(0), on_the_shelf);
}

/// The active plan stays while the stored one cannot take its place.
///
/// [2: FPL-248 failure]
#[test]
fn a_stored_plan_without_its_waypoint_is_opened_and_not_flown() {
    let renamed = |points: &mut UserPoints| points.rename(named("A"), named("B")).unwrap();
    let deleted = |points: &mut UserPoints| points.delete(named("A"));
    for goes in [renamed as fn(&mut UserPoints), deleted] {
        let mut flight = with_own(None);
        goes(flight.own_points());
        for flies in [ACTIVATE, Act::Softkey(6)] {
            flight.set_up(&[flies, Act::Enter]);
            assert_eq!(flight.catalogue().fault, Some(StoredFault::NoWaypoint));
            assert_eq!(flight.flown_place(), None);
            flight.set_up(&[Act::Enter]);
        }
        flight.set_up(&[EDIT]);
        let notice = PlanWindow::Fault(PlanFault::NoWaypoint);
        assert_eq!(flight.window(OTHER_SIDE), Some(notice));
        assert_eq!(flight.stored.on_the_shelf(0).legs.len(), 3);
    }
}

/// Such a point does not move with the waypoint, whichever end of the way it is measured from.
///
/// [2: FPL-248 limit]
#[test]
fn a_point_on_the_way_to_a_waypoint_that_was_moved_keeps_the_plan_from_being_flown() {
    for along in [(3, -5.0), (2, 5.0), (3, 5.0), (4, -5.0)] {
        let mut flight = with_own(Some(along));
        flight.set_up(&[ACTIVATE, Act::Enter]);
        assert_eq!(flight.flown_place(), Some(HERE));
        move_it(flight.own_points());
        flight.set_up(&[ACTIVATE, Act::Enter]);
        let fault = flight.catalogue().fault;
        assert_eq!(fault, Some(StoredFault::NoWaypoint), "{along:?}");
        assert_eq!(flight.flown_place(), Some(HERE));
    }
}

/// A point elsewhere does not lie on the way that has moved.
///
/// [2: FPL-248 normal]
#[test]
fn a_point_that_is_not_beside_the_waypoint_does_not_keep_the_plan_from_being_flown() {
    let mut flight = with_own(Some((1, 5.0)));
    move_it(flight.own_points());
    flight.set_up(&[ACTIVATE, Act::Enter]);
    assert_eq!(flight.catalogue().fault, None);
    assert_eq!(flight.flown_place(), Some(THERE));
}

/// It is measured from the waypoint also where another one comes between the two.
///
/// [2: FPL-248 limit]
#[test]
fn a_point_measured_from_the_moved_waypoint_counts_wherever_it_is_in_the_plan() {
    let mut flight = with_own_and(Some((3, 5.0)), |plan| {
        let before = Some(plan.navigation().plan().legs()[4].id());
        let point = fix("BETWEEN", 2.1);
        plan.command(&PlanCommand::Insert { point, before });
        let legs = plan.navigation().plan().legs();
        assert!(matches!(legs[5].source(), LegSource::Along(_)));
    });
    move_it(flight.own_points());
    flight.set_up(&[ACTIVATE, Act::Enter]);
    assert_eq!(flight.catalogue().fault, Some(StoredFault::NoWaypoint));
}
