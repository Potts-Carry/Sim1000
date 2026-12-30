// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The flight plan on the maps.

use super::super::held::rounds;
use super::*;
use crate::flight_plan::tests::fix;
use crate::leg_name::LegEnd;
use crate::map::{Along, Line, Piece, Route, RoutePoint, Stands};

/// A place in thousandths of a degree.
fn place(at: LatLon) -> [i32; 2] {
    [at.lat_deg, at.lon_deg].map(|deg| (deg * 1e3).round() as i32)
}

/// The plan on the maps.
fn route(flight: &Flight) -> &Route {
    &flight.layers.route
}

fn pieces(flight: &Flight) -> Vec<Piece> {
    route(flight).pieces.iter().copied().collect()
}

fn points(flight: &Flight) -> Vec<RoutePoint> {
    route(flight).points.iter().copied().collect()
}

/// The straight pieces of this kind: where they begin and end, and how their legs stand.
fn straight(flight: &Flight, along: Along) -> Vec<([[i32; 2]; 2], Stands, bool)> {
    let its = pieces(flight)
        .into_iter()
        .filter(|piece| piece.along == along);
    its.filter_map(|piece| match piece.line {
        Line::Straight(ends) => Some((
            ends.map(|end| place(end.place())),
            piece.stands,
            piece.is_next,
        )),
        Line::Arc { .. } => None,
    })
    .collect()
}

/// The names of the points, and the one to which the active leg leads.
pub(in super::super) fn named(flight: &Flight) -> (Vec<String>, Vec<String>) {
    let named = |point: &RoutePoint| {
        assert_eq!(point.sign.is_some(), point.name.ident().is_some());
        match point.name.end {
            LegEnd::Point(ident) => ident.as_str().to_owned(),
            LegEnd::Altitude(feet) => std::format!("{feet}FT"),
            LegEnd::ByHand => "MANSEQ".to_owned(),
            LegEnd::Nameless => String::new(),
        }
    };
    let points = points(flight);
    let active = points.iter().filter(|point| point.is_active);
    (
        points.iter().map(named).collect(),
        active.map(named).collect(),
    )
}

/// The course of a leg leads from waypoint to waypoint, and the corner to the next leg is cut beside it. The active
/// leg, those ahead and the one that is flown are told apart, on both displays.
#[test]
fn the_legs_of_the_plan_lie_on_the_map() {
    let mut flight = Flight::new(&[&corner]);
    let [first, one, two, last] = [[0, 0], [100, 0], [100, 100], [100, 200]];
    flight.step();
    let whole = |stands: [Stands; 3], next: [bool; 3]| {
        let ways = [[first, one], [one, two], [two, last]];
        let all = ways.into_iter().zip(stands).zip(next);
        all.map(|((way, stands), next)| (way, stands, next))
            .collect::<Vec<_>>()
    };
    // Nothing is flown yet.
    assert_eq!(
        straight(&flight, Along::Course),
        whole([Stands::Ahead; 3], [false; 3])
    );
    flight.activate(1);
    flight.step();
    assert_eq!(
        straight(&flight, Along::Course),
        whole(
            [Stands::Active, Stands::Ahead, Stands::Ahead],
            [false, true, false]
        )
    );
    let corners: Vec<_> = pieces(&flight)
        .into_iter()
        .filter(|piece| piece.along == Along::Corner)
        .collect();
    assert_eq!(
        corners.iter().map(|piece| piece.stands).collect::<Vec<_>>(),
        [Stands::Active, Stands::Ahead]
    );
    let sweeps = corners.iter().map(|piece| match piece.line {
        Line::Arc { sweep_deg, .. } => sweep_deg.round(),
        Line::Straight(_) => panic!("{piece:?}"),
    });
    assert_eq!(sweeps.collect::<Vec<_>>(), [45.0, 45.0]);
    let all = ["AAAA", "ONE", "TWO", "BBBB"].map(str::to_owned).to_vec();
    assert_eq!(named(&flight), (all.clone(), std::vec!["ONE".to_owned()]));
    flight.fly(9.0);
    assert_eq!(flight.goal(), "TWO");
    assert_eq!(
        straight(&flight, Along::Course),
        whole(
            [Stands::Apart, Stands::Active, Stands::Ahead],
            [false, false, true]
        )
    );
    assert_eq!(named(&flight), (all, std::vec!["TWO".to_owned()]));
}

/// A plan that a hand has changed lies on the map in the same step.
#[test]
fn a_changed_plan_lies_on_the_map_at_once() {
    let mut flight = Flight::new(&[&corner]);
    flight.activate(1);
    flight.step();
    flight.activate(2);
    flight.work(&[]);
    assert_eq!(named(&flight).1, ["TWO"]);
    let more = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| plan.add(fix("MORE", 0.3), numbers);
    flight.deck.counted.plan.change(&more).unwrap();
    flight.work(&[]);
    assert_eq!(named(&flight).0, ["AAAA", "ONE", "TWO", "MORE", "BBBB"]);
}

/// The legs of the departure are thick while it is flown, and those behind it are not.
///
/// [2: FPL-006]
#[test]
fn a_leg_in_another_phase_stands_apart() {
    let mut flight = departs(Code::Tf);
    flight.step();
    let stands: Vec<_> = straight(&flight, Along::Course)
        .into_iter()
        .map(|(_, stands, _)| stands)
        .collect();
    assert_eq!(stands[..2], [Stands::Active, Stands::Ahead]);
    assert_eq!(stands.last(), Some(&Stands::Apart));
}

/// Behind a heading that the crew ends nobody knows where the aircraft will be. A leg that begins there has only its
/// waypoint, whichever it is, and one with a course of its own has that course but no way to it. The end of the
/// heading has a point without a sign.
///
/// [2: MAP-268]
#[test]
fn what_begins_nobody_knows_where_is_not_drawn() {
    let behind = |code: Code, course_deg: Option<f64>| {
        let there = fix("DEPB", 0.8);
        let given = Given {
            fix: Some(Fix {
                ident: there.ident,
                at: there.at,
            }),
            course_deg,
            ..Given::default()
        };
        let leg = ProcedureLeg {
            leg: Leg::coded(code, &given).unwrap(),
            point: Some(there),
        };
        let mut flight = departs_with(Code::Vm, leg);
        flight.step();
        assert_eq!(
            named(&flight).0[..4],
            ["AAAA", "DEPA", "MANSEQ", "DEPB"],
            "{code:?}"
        );
        let all = pieces(&flight);
        let of = |along| all.iter().filter(|piece| piece.along == along).count();
        assert_eq!((of(Along::Heading), of(Along::Joining)), (1, 0), "{code:?}");
        // To DEPA, and from DEPB on.
        of(Along::Course) - 4
    };
    assert_eq!(behind(Code::Tf, None), 0);
    assert_eq!(behind(Code::Df, None), 0);
    assert_eq!(behind(Code::Cf, Some(20.0)), 1);
}

/// A heading behind such a one lies nowhere either, and neither does what follows it up to the next waypoint.
///
/// [2: MAP-268]
#[test]
fn a_second_heading_behind_the_first_lies_nowhere() {
    let given = Given {
        course_deg: Some(90.0),
        altitude_ft: Some(6_000.0),
        ..Given::default()
    };
    let climbs = ProcedureLeg {
        leg: Leg::coded(Code::Va, &given).unwrap(),
        point: None,
    };
    let mut flight = departs_with(Code::Vm, climbs);
    flight.step();
    assert_eq!(
        named(&flight).0,
        ["AAAA", "DEPA", "MANSEQ", "ONE", "TWO", "BBBB"]
    );
    let all = pieces(&flight);
    let headings = all.iter().filter(|piece| piece.along == Along::Heading);
    assert_eq!(headings.count(), 1);
    let ways: Vec<_> = straight(&flight, Along::Course)
        .into_iter()
        .map(|way| way.0)
        .collect();
    assert_eq!(
        ways,
        [
            [[0, 0], [100, 0]],
            [[1_000, 0], [2_000, 0]],
            [[2_000, 0], [4_000, 0]]
        ]
    );
}

/// A hold that lies ahead is its pattern, two lines and two turns, and how it is entered is not told before. Its fix
/// has one label, which is that of the active leg while the hold or the leg to it is flown.
#[test]
fn a_hold_ahead_is_its_pattern() {
    for (place, goal) in [(1, "DEPA"), (2, "DEPA"), (3, "DEPB")] {
        let mut flight = rounds(Code::Hm);
        flight.activate(place);
        flight.step();
        let all = pieces(&flight);
        let arcs = all.iter().filter(|piece| {
            piece.along == Along::Course
                && matches!(piece.line, Line::Arc { sweep_deg, .. } if (sweep_deg - 180.0).abs() < 1.0)
        });
        assert_eq!(arcs.count(), 2);
        let joins = all.iter().any(|piece| piece.along == Along::Joining);
        assert_eq!(joins, place == 2);
        let names = ["AAAA", "DEPA", "DEPB", "ONE", "TWO", "BBBB"].map(str::to_owned);
        assert_eq!(named(&flight), (names.to_vec(), std::vec![goal.to_owned()]));
    }
}

/// A direct course begins where the aircraft was, and what comes before its point is not flown any more.
#[test]
fn a_direct_course_begins_at_the_aircraft() {
    let mut flight = Flight::new(&[&corner]);
    flight.activate(1);
    flight.at = Some(LatLon::new(0.05, -0.1));
    flight.step();
    let plan = &mut flight.deck.counted.plan;
    let id = plan.navigation().plan().legs()[2].id();
    let direct = PlanCommand::DirectTo {
        leg: id,
        direct: avionics_plan::Direct::default(),
    };
    plan.command_at(&direct, Here { at: flight.at });
    flight.says.track_deg = Some(63.0);
    flight.step();
    let ways = straight(&flight, Along::Course);
    let active: Vec<_> = ways
        .iter()
        .filter(|(_, stands, _)| *stands == Stands::Active)
        .collect();
    let [([from, to], ..)] = active[..] else {
        panic!("{ways:?}")
    };
    assert_eq!(*to, [100, 100]);
    assert!(from[1] < -80, "{from:?}");
    assert_eq!(ways[0].1, Stands::Apart);
}

/// The width of a turn that lies further ahead goes by the speed, and has a least one, also for an aircraft that
/// stands or tells nothing. The one before it is as wide as it is going to be flown.
///
/// [2: MAP-265 normal] [2: MAP-265 limit]
#[test]
fn the_turns_ahead_are_as_wide_as_the_speed_says() {
    let twice = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        corner(plan, numbers)?;
        let there = LatLon::new(0.2, 0.1);
        plan.add(
            NavPoint::new(Ident::new("THREE").unwrap(), PointKind::Fix, there),
            numbers,
        )
    };
    let radii = |ground_kt| {
        let mut flight = Flight::new(&[&twice]);
        flight.says = Says { ground_kt, ..FLIES };
        flight.activate(1);
        flight.step();
        let turns = pieces(&flight)
            .into_iter()
            .filter_map(|piece| match piece.line {
                Line::Arc { radius_nm, .. } if piece.along == Along::Corner => Some(radius_nm),
                _ => None,
            });
        let turns: Vec<_> = turns.collect();
        [turns[0], turns[turns.len() - 1]]
    };
    let [first, least] = radii(Some(90.0));
    assert_eq!(first, least);
    let [first, last] = radii(Some(180.0));
    assert!(first == last && last > least * 3.0, "{last} {least}");
    let [first, last] = radii(Some(60.0));
    assert!(first < least && last == least, "{first} {last} {least}");
    for slow in [Some(1.0), Some(0.0), None] {
        assert_eq!(radii(slow)[1], least, "{slow:?}");
    }
}

/// So do two with one name at different places. Only the one to which the active leg leads is told as such.
#[test]
fn two_waypoints_at_one_place_have_both_their_names() {
    let other = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        corner(plan, numbers)?;
        let there = plan.legs()[2].ends_at().unwrap().at;
        let ident = Ident::new("OTHER").unwrap();
        plan.add(NavPoint::new(ident, PointKind::Fix, there), numbers)?;
        plan.add(fix("ONE", 0.3), numbers)
    };
    let mut flight = Flight::new(&[&other]);
    flight.activate(3);
    flight.step();
    let (names, active) = named(&flight);
    assert_eq!(names, ["AAAA", "ONE", "TWO", "OTHER", "ONE", "BBBB"]);
    assert_eq!(active, ["OTHER"]);
}

/// Activating OBS places an extended course line through the active waypoint, turning with the CRS knob and clearing
/// when OBS ends.
///
/// [2: PFD-159]
#[test]
fn obs_mode_adds_an_extended_course_line_through_the_waypoint() {
    let mut flight = Flight::new(&[&corner]);
    flight
        .deck
        .set_variation(crate::flight_plan::Variation(|_| Some(-10.0)));
    flight.says.east_deg = Some(-10.0);
    flight.activate(1);
    flight.step();
    assert_eq!(route(&flight).obs, None);
    let obs_slot = flight
        .deck
        .flight_display()
        .unwrap()
        .unit
        .shown()
        .softkeys
        .iter()
        .position(|key| key.is_some_and(|key| key.label == "OBS"))
        .map(|index| u8::try_from(index).unwrap().wrapping_add(1))
        .expect("OBS softkey missing");
    flight.work_on(Display::Flight, &[Act::Softkey(obs_slot)]);
    let initial = route(&flight).obs.expect("OBS line missing");
    let Line::Straight([back, ahead]) = initial else {
        panic!("expected straight OBS line");
    };
    assert!(back.place().distance_nm(ahead.place()) > 390.0);
    flight.work_on(Display::Flight, &[Act::SelectedCourse(15)]);
    let turned = route(&flight).obs.expect("turned OBS line missing");
    assert_ne!(turned, initial);
    flight.work_on(Display::Flight, &[Act::Softkey(obs_slot)]);
    assert_eq!(route(&flight).obs, None);
}
