// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use avionics_base::legs::{Code, Given, Leg};
use avionics_base::memory::Ident;
use avionics_base::navdata::{FixRole, NavPoint, PointKind, ProcedureKind, ProcedureLeg};
use avionics_plan::{Direct, Numbers, PlanCommand, PlanRefusal};

use super::*;
use crate::flight_plan::LEGS;
use crate::flight_plan::tests::{Change, fix, made, two_points};
use crate::stored_plans::tests::{memory, plan, through};

/// Magnetic north lies ten degrees to the east.
const EAST: Variation = Variation(|_| Some(10.0));
const NOWHERE: Variation = Variation(|_| None);
/// It lies farther to the east with each degree to the north.
const MORE_AND_MORE: Variation = Variation(|at| Some(at.lat_deg));

fn stored(changes: &[Change<'_>], legs: Legs, variation: Variation) -> Named {
    of_stored(plan(changes).navigation().plan(), legs, variation)
}

fn end_at(ident: &str) -> End {
    End::Waypoint(Ident::new(ident).unwrap())
}

fn near(value: Option<f64>, want: f64) {
    let value = value.unwrap();
    assert!((value - want).abs() < 1.0, "{value} is not {want}");
}

/// [2: TRP-007] [2: TRP-008] [2: TRP-013]
#[test]
fn a_stored_plan_is_told_whole_or_leg_by_leg() {
    let whole = stored(&[&two_points], Legs::All, EAST);
    assert_eq!(whole.ends, [end_at("AAAA"), end_at("BBBB")]);
    near(whole.way.nm, 240.0);
    near(whole.way.before_nm, 0.0);
    assert_eq!(whole.way.track, None);
    assert_eq!(whole.way.to, Some(LatLon::new(4.0, 0.0)));
    for (number, ends, [before, nm]) in [
        (1, ["AAAA", "ONE"], [0.0, 60.0]),
        (2, ["ONE", "TWO"], [60.0, 60.0]),
        (3, ["TWO", "BBBB"], [120.0, 120.0]),
    ] {
        let leg = stored(&[&two_points], Legs::Leg(number), EAST);
        assert_eq!(leg.ends, ends.map(end_at));
        near(leg.way.before_nm, before);
        near(leg.way.nm, nm);
        assert_eq!(leg.way.track, Some(350));
        assert_eq!(leg.way.to.map(|to| to.lat_deg), Some((before + nm) / 60.0));
    }
}

/// [2: TRP-008 limit] [2: TRP-013 invalid]
#[test]
fn a_leg_that_is_not_there_has_no_figures() {
    let none = stored(&[&two_points], Legs::Leg(4), EAST);
    assert_eq!(none.ends[1], End::Unknown);
    assert_eq!(none.way, Way::default());
    let empty = stored(&[], Legs::All, EAST);
    assert_eq!((empty.ends, empty.way), ([End::Unknown; 2], Way::default()));
    let one = through(&["ONE"]);
    let one = of_stored(one.navigation().plan(), Legs::All, EAST);
    assert_eq!(
        (one.ends, one.way),
        ([end_at("ONE"), End::Unknown], Way::default())
    );
    let without_north = stored(&[&two_points], Legs::Leg(1), NOWHERE);
    assert_eq!(without_north.way.track, None);
    near(without_north.way.nm, 60.0);
}

/// Over BBBB to a runway, and on to the hold behind it.
fn approach(plan: &mut Plan<LEGS>, numbers: &mut Numbers) -> Result<(), PlanRefusal> {
    let to = |ident, north, role| ProcedureLeg::to(fix(ident, north), role);
    let legs = [
        to("APPA", 5.0, FixRole::Enroute),
        to("RW36", 6.0, FixRole::MissedApproachPoint),
        to("MISS", 7.0, FixRole::Missed),
        to("HOLD", 8.0, FixRole::Missed),
    ];
    plan.load(made(ProcedureKind::Approach, "BBBB"), &legs, numbers)
}

/// [2: TRP-007 limit]
#[test]
fn the_missed_approach_is_no_part_of_the_trip() {
    let whole = stored(&[&two_points, &approach], Legs::All, EAST);
    assert_eq!(whole.ends[1], end_at("RW36"));
    near(whole.way.nm, 360.0);
}

/// What is left of a plan for one who is so far north.
fn left(plan: &FlightPlan, north: f64) -> Named {
    of_active(plan, Legs::All, Some(LatLon::new(north, 0.0)), EAST)
}

/// The way to the runway while it is ahead, and to the end of the missed approach once that is flown. What is
/// left has one course when it is a single leg.
///
/// [2: TRP-009 limit] [2: TRP-013]
#[test]
fn the_missed_approach_counts_once_it_is_flown() {
    let mut plan = plan(&[&two_points, &approach]);
    let legs = [1, 5, 6, 7].map(|place: usize| plan.navigation().plan().legs()[place].id());
    for (leg, north, to, nm, track) in [
        (legs[0], 0.5, "RW36", 330.0, None),
        (legs[1], 5.5, "RW36", 30.0, Some(350)),
        (legs[2], 6.5, "HOLD", 90.0, None),
        (legs[3], 7.5, "HOLD", 30.0, Some(350)),
    ] {
        plan.command_at(
            &PlanCommand::Activate(leg),
            Here {
                at: Some(LatLon::new(north, 0.0)),
            },
        );
        let left = left(&plan, north);
        assert_eq!(left.ends, [End::Here, end_at(to)], "{north}");
        near(left.way.nm, nm);
        assert_eq!(left.way.track, track, "{north}");
        assert!(left.way.to.is_some());
    }
}

/// The plan does not go on from there.
///
/// [2: TRP-009 limit]
#[test]
fn a_point_outside_of_the_plan_is_the_end_of_the_way() {
    let mut plan = plan(&[&two_points]);
    let aside = LatLon::new(1.0, 1.0);
    let point = NavPoint::new(Ident::new("ASIDE").unwrap(), PointKind::Fix, aside);
    let direct = Direct::default();
    let command = PlanCommand::DirectToPoint { point, direct };
    let here = LatLon::new(1.0, 0.0);
    plan.command_at(&command, Here { at: Some(here) });
    let left = left(&plan, 1.0);
    assert_eq!(left.ends, [End::Here, end_at("ASIDE")]);
    near(left.way.nm, 60.0);
    assert_eq!((left.way.track, left.way.to), (None, Some(aside)));
}

/// [2: TRP-011] [2: TRP-013]
#[test]
fn between_two_places_the_way_is_straight() {
    let [south, north] = [0.0, 1.0].map(|north| LatLon::new(north, 0.0));
    let way = between([Some(south), Some(north)], EAST);
    near(way.nm, 60.0);
    assert_eq!((way.track, way.before_nm), (Some(350), Some(0.0)));
    assert_eq!(way.to, Some(north));
    let back = between([Some(north), Some(south)], EAST);
    assert_eq!(back.track, Some(170));
    let nowhere_to_go = between([Some(north), Some(north)], EAST);
    assert_eq!((nowhere_to_go.nm, nowhere_to_go.track), (Some(0.0), None));
    let lacks_one = between([None, Some(north)], EAST);
    assert_eq!((lacks_one.nm, lacks_one.track), (None, None));
}

/// The numbers of the places without a plan are passed over.
///
/// [2: TRP-042]
#[test]
fn the_ring_goes_over_the_plans_that_are_there() {
    let mut all = memory();
    for _ in 0..3 {
        all.keep(&through(&["ONE", "TWO"])).unwrap();
    }
    all.delete(1).unwrap();
    let stored = Some(&*all);
    for (from, clicks, to) in [
        (0, 1, 1),
        (1, 1, 3),
        (3, 1, 3),
        (0, 9, 3),
        (3, -1, 1),
        (1, -5, 0),
    ] {
        assert_eq!(plan_after(from, clicks, stored), to, "{from} {clicks}");
    }
    assert_eq!(plan_after(0, 1, None), 0);
}

/// A climb ends where the aircraft is high enough, which no plan knows.
fn climbs_out(plan: &mut Plan<LEGS>, numbers: &mut Numbers) -> Result<(), PlanRefusal> {
    let climb = Given {
        course_deg: Some(30.0),
        altitude_ft: Some(800.0),
        ..Given::default()
    };
    let climb = ProcedureLeg {
        leg: Leg::coded(Code::Va, &climb).unwrap(),
        point: None,
    };
    let legs = [climb, ProcedureLeg::to(fix("OUTA", 0.5), FixRole::Enroute)];
    plan.load(made(ProcedureKind::Departure, "AAAA"), &legs, numbers)
}

/// Nobody can say how long a way with a gap in it is, and what lies behind the gap has no beginning.
///
/// [2: TRP-007 invalid] [2: TRP-008 invalid]
#[test]
fn a_way_with_a_gap_has_no_length() {
    let changes: [Change<'_>; 2] = [&two_points, &climbs_out];
    let whole = stored(&changes, Legs::All, EAST);
    assert_eq!(whole.ends, [end_at("AAAA"), end_at("BBBB")]);
    assert_eq!((whole.way.nm, whole.way.before_nm), (None, Some(0.0)));
    let behind = stored(&changes, Legs::Leg(3), EAST);
    assert_eq!(behind.ends, [end_at("OUTA"), end_at("ONE")]);
    near(behind.way.nm, 30.0);
    assert_eq!(behind.way.before_nm, None);
}

/// [2: TRP-013]
#[test]
fn magnetic_north_is_that_of_the_beginning() {
    let leg = stored(&[&two_points], Legs::Leg(2), MORE_AND_MORE);
    assert_eq!(leg.way.track, Some(359));
    let ends = [1.0, 2.0].map(|north| Some(LatLon::new(north, 0.0)));
    assert_eq!(between(ends, MORE_AND_MORE).track, Some(359));
}
