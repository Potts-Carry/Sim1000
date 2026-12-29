// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew hears of the turn to the next leg before it begins.

use avionics_base::legs::{Length, Side};

use super::held::{hold, rounds};
use super::*;
use crate::flight_plan::Variation;
use crate::messages::Came;
use crate::navigation_source::Leads;
use crate::setup::{North, Setup};
use crate::system_messages::About;
use crate::turn_ahead::{Announced, Follows};

/// At 120 knots a second is so many nautical miles.
const SECOND_NM: f64 = 120.0 / 3_600.0;
/// So far before its waypoint a turn to the right angle begins: the radius at 120 knots with 15 degrees of bank.
const LEAD_NM: f64 = 0.783;
const TO_ONE_NM: f64 = 6.004;
const RIGHT: Follows = Follows::Turn(Side::Right);

impl Flight {
    /// Along the first leg of the plan, where magnetic north lies ten degrees to the west of true north.
    fn to_the_turn(changes: &[Change<'_>]) -> Self {
        let mut flight = Self::new(changes);
        flight.says.east_deg = Some(-10.0);
        flight.activate(1);
        flight.step();
        flight
    }

    /// The aircraft is on the first leg, so many seconds before the point that lies `nm` from its beginning.
    fn is_before(&mut self, nm: f64, seconds: f64) {
        self.at = Some(LatLon::new(0.0, 0.0).moved(0.0, nm - seconds * SECOND_NM));
        self.step();
    }

    fn announced(&self) -> Option<Announced> {
        let unit = self.deck.flight_display().unwrap().unit;
        unit.shown().navigation.announced
    }

    /// What the crew is told, onto which figure, and in how many seconds.
    fn is_told(&self) -> Option<(Follows, u16, Option<u8>)> {
        let said = self.announced()?;
        Some((said.follows, said.degrees, said.seconds))
    }

    fn turns_steeply(&self) -> bool {
        let window = self.deck.flight_display().unwrap().unit.shown().alerts();
        window
            .unwrap()
            .all()
            .any(|came| matches!(came, Came::System(message) if message.about == About::SteepTurn))
    }
}

/// North to ONE, and from there twelve miles away on this true course.
fn round_to(course_deg: f64) -> impl Fn(&mut Plan<LEGS>, &mut Numbers) -> Result<(), PlanRefusal> {
    move |plan, numbers| {
        plan.set_origin(airport("AAAA", 0.0), numbers)?;
        plan.add(fix("ONE", 0.1), numbers)?;
        let end = LatLon::new(0.1, 0.0).moved(course_deg, 12.0);
        let end = NavPoint::new(Ident::new("END").unwrap(), PointKind::Fix, end);
        plan.add(end, numbers)
    }
}

/// [2: MAP-023] [2: ADD-297] [2: MAP-244]
#[test]
fn a_turn_is_counted_down_for_ten_seconds_and_then_begins() {
    let mut flight = Flight::to_the_turn(&[&corner]);
    let begins = TO_ONE_NM - LEAD_NM;
    flight.is_before(begins, 12.0);
    assert_eq!(flight.is_told(), None);
    // The next leg leads to the east, which is 100 degrees from magnetic north.
    for (seconds, says) in [(10.0, 10), (8.0, 8), (1.0, 1)] {
        flight.is_before(begins, seconds);
        assert_eq!(flight.is_told(), Some((RIGHT, 100, Some(says))));
    }
    // In the turn the needle shows the next course already.
    flight.is_before(begins, -1.0);
    assert_eq!(flight.is_told(), Some((RIGHT, 100, None)));
    assert_eq!(held::course(&flight).degrees, Some(100));
    assert_eq!(flight.goal(), "ONE");
    // Behind its middle the next leg is flown.
    flight.at = Some(LatLon::new(0.1, 0.01));
    flight.step();
    assert_eq!((flight.goal(), flight.is_told()), ("TWO", None));
}

/// [2: ADD-298] [2: PFD-294]
#[test]
fn the_arrow_turns_over_for_a_second_in_the_middle_of_a_turn() {
    let mut flight = Flight::to_the_turn(&[&corner]);
    let leads = |flight: &Flight| held::course(flight).leads;
    flight.is_before(TO_ONE_NM - LEAD_NM, -1.0);
    assert_eq!(leads(&flight), Some(Leads::To));
    // Behind the middle, in what is left of the turn.
    flight.at = Some(LatLon::new(0.0965, 0.0055));
    let steps: Vec<_> = (0..60)
        .map(|_| {
            flight.step();
            assert_eq!(flight.goal(), "TWO");
            leads(&flight) == Some(Leads::From)
        })
        .collect();
    // A step is a fiftieth of a second.
    assert!(steps[..49].iter().all(|is_over| *is_over));
    assert!(steps[51..].iter().all(|is_over| !is_over));
}

/// A corner that is not cut has no turn with a middle.
///
/// [2: PFD-294 limit]
#[test]
fn the_arrow_stays_where_the_leg_ends_at_its_waypoint() {
    let mut flight = Flight::to_the_turn(&[&round_to(150.0)]);
    flight.is_before(TO_ONE_NM, 1.0);
    flight.is_before(TO_ONE_NM, -0.5);
    assert_eq!(flight.goal(), "END");
    assert_eq!(held::course(&flight).leads, Some(Leads::To));
}

/// [2: ADD-297 normal]
#[test]
fn a_turn_to_the_left_and_the_true_course_behind_it() {
    let mut flight = Flight::to_the_turn(&[&round_to(300.0)]);
    let mut setup = Setup::default();
    setup.units.north = North::True;
    flight.deck.take_setup(setup);
    let begins = TO_ONE_NM - LEAD_NM * 30.0_f64.to_radians().tan();
    flight.is_before(begins, 5.0);
    let left = Follows::Turn(Side::Left);
    assert_eq!(flight.is_told(), Some((left, 300, Some(5))));
}

/// [2: ADD-296] [2: MAP-244]
#[test]
fn a_leg_that_goes_nearly_straight_on_has_its_course_announced() {
    for (course_deg, follows, shown) in [(4.0, Follows::Course, 14), (6.0, RIGHT, 16)] {
        let mut flight = Flight::to_the_turn(&[&round_to(course_deg)]);
        flight.is_before(TO_ONE_NM, 6.5);
        let (says, degrees, seconds) = flight.is_told().unwrap();
        assert_eq!((says, degrees), (follows, shown));
        assert!(matches!(seconds, Some(5..=7)), "{seconds:?}");
    }
}

/// [2: ADD-296 normal]
#[test]
fn a_leg_that_is_flown_by_a_heading_has_that_announced() {
    let mut flight = departs(Code::Vm);
    flight.says.east_deg = Some(-10.0);
    flight.is_before(TO_ONE_NM, 9.0);
    assert_eq!(flight.is_told(), Some((Follows::Heading, 10, Some(9))));
}

/// Before the last waypoint and while the crew holds the plan at its waypoint no leg follows, and nobody knows
/// when it does while the aircraft stands.
///
/// [2: MAP-244 invalid]
#[test]
fn nothing_is_announced_that_does_not_come() {
    let begins = TO_ONE_NM - LEAD_NM;
    let mut flight = Flight::to_the_turn(&[&corner]);
    flight.is_before(begins, 5.0);
    assert!(flight.is_told().is_some());
    flight.says.ground_kt = Some(0.0);
    flight.step();
    assert_eq!(flight.is_told(), None);
    flight.says.ground_kt = Some(120.0);
    flight.step();
    flight.deck.set_variation(Variation(|_| Some(-10.0)));
    hold(&mut flight);
    assert_eq!(held::key(&flight).2, Some(true));
    flight.is_before(begins, 5.0);
    assert_eq!(flight.is_told(), None);
    hold(&mut flight);
    flight.step();
    assert!(flight.is_told().is_some());
    flight.activate(3);
    flight.at = Some(LatLon::new(0.1, 0.2).moved(270.0, 0.1));
    flight.step();
    assert_eq!(flight.is_told(), None);
}

/// [2: ADD-296 normal] [2: ADD-297 normal]
#[test]
fn the_words_flash() {
    let mut flight = Flight::to_the_turn(&[&corner]);
    flight.is_before(TO_ONE_NM - LEAD_NM, 5.0);
    let halves: Vec<_> = (0..100)
        .map(|_| {
            flight.step();
            flight.announced().unwrap().is_dark
        })
        .collect();
    let dark = halves.iter().filter(|is_dark| **is_dark).count();
    assert!((40..=60).contains(&dark), "{dark}");
}

/// At 120 knots 15 seconds are half a mile.
///
/// [2: ANN-266]
#[test]
fn a_steep_turn_is_told_fifteen_seconds_ahead() {
    // The second one is not cut: it begins at the waypoint.
    let cut = LEAD_NM * 50.0_f64.to_radians().tan();
    for (course_deg, begins) in [(100.0, TO_ONE_NM - cut), (150.0, TO_ONE_NM)] {
        let mut flight = Flight::to_the_turn(&[&round_to(course_deg)]);
        flight.work(&[Act::Softkey(12)]);
        flight.is_before(begins, 16.0);
        assert!(!flight.turns_steeply(), "{course_deg}");
        flight.is_before(begins, 14.0);
        assert!(flight.turns_steeply(), "{course_deg}");
        assert_eq!(flight.is_told(), None);
    }
}

/// Out from DEPA on the barb of a procedure turn, half round, and back to DEPA.
///
/// [2: ANN-266 normal]
#[test]
fn the_turn_in_a_procedure_turn_is_steep() {
    let there = fix("DEPA", 0.1);
    let given = Given {
        fix: Some(Fix {
            ident: there.ident,
            at: there.at,
        }),
        course_deg: Some(45.0),
        turn: Some(Side::Left),
        length: Some(Length::Distance(10.0)),
        ..Given::default()
    };
    let coded = |code, course_deg| ProcedureLeg {
        leg: Leg::coded(
            code,
            &Given {
                course_deg: Some(course_deg),
                ..given
            },
        )
        .unwrap(),
        point: Some(there.clone()),
    };
    let first = ProcedureLeg::to(there.clone(), FixRole::Enroute);
    let legs = [first, coded(Code::Pi, 45.0), coded(Code::Cf, 180.0)];
    let departure = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.load(made(ProcedureKind::Departure, "AAAA"), &legs, numbers)
    };
    let mut flight = Flight::new(&[&two_points, &departure]);
    flight.activate(1);
    flight.work(&[Act::Softkey(12)]);
    flight.fly(6.5);
    assert_eq!(flight.deck.navigation().active_place(), Some(2));
    assert!(!flight.turns_steeply());
    let mut flown_nm = 0.0;
    while !flight.turns_steeply() && flown_nm < 14.0 {
        flight.fly(STEP_NM / 2.0);
        flown_nm += STEP_NM;
    }
    assert_eq!(flight.deck.navigation().active_place(), Some(2));
    let turn = flight.deck.counted.plan.turn_along().unwrap();
    // Half a mile before it begins the aircraft still flies out on the barb.
    assert!((0.45..=0.5).contains(&turn.to_go_nm), "{}", turn.to_go_nm);
}

/// [2: ANN-266 limit]
#[test]
fn a_turn_to_the_right_angle_is_not_steep() {
    let mut flight = Flight::to_the_turn(&[&round_to(89.0)]);
    flight.work(&[Act::Softkey(12)]);
    for seconds in [14.0, 5.0, -1.0] {
        flight.is_before(TO_ONE_NM - LEAD_NM, seconds);
        assert!(!flight.turns_steeply(), "{seconds}");
    }
}

/// Along the way to DEPA, from there as these legs say, and on along a course.
fn turns_at(legs: [ProcedureLeg; 2]) -> Flight {
    let first = ProcedureLeg::to(fix("DEPA", 0.1), FixRole::Enroute);
    let [second, third] = legs;
    let legs = [first, second, third];
    let departure = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.load(made(ProcedureKind::Departure, "AAAA"), &legs, numbers)
    };
    let mut flight = Flight::new(&[&two_points, &departure]);
    flight.says.east_deg = Some(-10.0);
    flight.activate(1);
    flight
}

fn along(code: Code, point: NavPoint, course_deg: f64) -> ProcedureLeg {
    let given = Given {
        fix: Some(Fix {
            ident: point.ident,
            at: point.at,
        }),
        course_deg: Some(course_deg),
        turn: (code == Code::Pi).then_some(Side::Left),
        length: Some(Length::Distance(10.0)),
        ..Given::default()
    };
    ProcedureLeg {
        leg: Leg::coded(code, &given).unwrap(),
        point: Some(point),
    }
}

/// A leg that ends where it meets the line of the next one turns there with no half of the turn before it. That
/// line can be miles long, and none of them is a part of the turn.
///
/// [2: MAP-244] [2: ADD-297 normal]
#[test]
fn before_a_line_that_is_met_the_turn_is_not_told_too_early() {
    let beyond = NavPoint {
        at: LatLon::new(0.5, 0.1),
        ..fix("DEPB", 0.5)
    };
    let back = fix("DEPA", 0.1);
    for (code, course_deg, next, onto_deg, shown) in [
        (Code::Ci, 45.0, &beyond, 0.0, 10),
        (Code::Vi, 45.0, &beyond, 0.0, 10),
        (Code::Pi, 45.0, &back, 180.0, 190),
    ] {
        let mut flight = turns_at([
            along(code, back.clone(), course_deg),
            along(Code::Cf, next.clone(), onto_deg),
        ]);
        let mut flown_nm = 0.0;
        while flight.deck.navigation().active_place() != Some(2) {
            flight.fly(STEP_NM / 2.0);
        }
        let (mut told, mut at_once) = (0.0, 0.0);
        while flight.deck.navigation().active_place() == Some(2) && flown_nm < 40.0 {
            flight.fly(STEP_NM / 2.0);
            flown_nm += STEP_NM;
            if let Some((_, degrees, seconds)) = flight.is_told() {
                assert_eq!(degrees, shown, "{code:?}");
                told += STEP_NM;
                at_once += seconds.map_or(STEP_NM, |_| 0.0);
            }
        }
        assert_eq!(flight.deck.navigation().active_place(), Some(3), "{code:?}");
        let [told_s, at_once_s] = [told, at_once].map(|nm| nm / SECOND_NM);
        assert!((9.0..=12.0).contains(&told_s), "{code:?}: {told_s} s");
        assert!(at_once_s < 2.0, "{code:?}: {at_once_s} s");
    }
}

/// To the missed approach point, behind which the missed approach turns nearly round.
fn missed() -> Flight {
    let approach = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        let end = LatLon::new(0.2, 0.0).moved(170.0, 6.0);
        let end = NavPoint::new(Ident::new("MISS").unwrap(), PointKind::Fix, end);
        let legs = [
            ProcedureLeg::to(fix("FAF", 0.1), FixRole::Final),
            ProcedureLeg::to(fix("MAP", 0.2), FixRole::MissedApproachPoint),
            ProcedureLeg::to(end, FixRole::Missed),
        ];
        plan.set_destination(airport("BBBB", -0.1), numbers)?;
        plan.load(made(ProcedureKind::Approach, "BBBB"), &legs, numbers)
    };
    let mut flight = Flight::new(&[&approach]);
    flight.says.east_deg = Some(-10.0);
    flight.activate(1);
    flight.work(&[Act::Softkey(12)]);
    flight.fly(7.0);
    assert_eq!(flight.goal(), "MAP");
    flight
}

/// The plan stops at the missed approach point, so nothing is said of the turn behind it until the crew has
/// chosen the missed approach.
///
/// [2: MAP-244 limit] [2: ANN-266 limit]
#[test]
fn no_turn_is_told_before_the_plan_stops_for_the_landing() {
    let mut flight = missed();
    let mut flown_nm = 0.0;
    while flight.deck.navigation().waits().is_none() {
        assert_eq!(flight.is_told(), None);
        assert!(!flight.turns_steeply());
        flight.fly(STEP_NM / 2.0);
        flown_nm += STEP_NM;
        assert!(flown_nm < 14.0);
    }
    assert_eq!(flight.goal(), "MAP");

    let mut flight = missed();
    let here = Here { at: flight.at };
    let plan = &mut flight.deck.counted.plan;
    plan.command_at(&PlanCommand::GoMissed, here);
    let mut told = Vec::new();
    while flight.goal() == "MAP" {
        flight.fly(STEP_NM / 2.0);
        told.extend(flight.is_told());
    }
    assert_eq!(told.first(), Some(&(RIGHT, 180, Some(10))));
    assert!(flight.turns_steeply());
}

/// The arrow is that of the leg that was turned onto. One that the crew chooses a moment later has its own.
///
/// [2: PFD-294 normal]
#[test]
fn the_arrow_of_another_leg_does_not_turn_over() {
    let mut flight = Flight::to_the_turn(&[&corner]);
    flight.is_before(TO_ONE_NM - LEAD_NM, -1.0);
    flight.at = Some(LatLon::new(0.0965, 0.0055));
    flight.step();
    assert_eq!(held::course(&flight).leads, Some(Leads::From));
    let here = Here { at: flight.at };
    let plan = &mut flight.deck.counted.plan;
    let last = plan.navigation().plan().legs()[3].id();
    plan.carry_out(&PlanCommand::Activate(last), here).unwrap();
    flight.step();
    assert_eq!(held::course(&flight).leads, Some(Leads::To));
}

/// The way into a hold is another one than along the next leg.
///
/// [2: MAP-244 normal]
#[test]
fn no_turn_is_told_before_a_hold() {
    for code in [Code::Hf, Code::Hm] {
        let mut flight = rounds(code);
        flight.says.east_deg = Some(-10.0);
        let mut steps_before = 0;
        while flight.goal() == "DEPA" && flight.deck.navigation().active_place() == Some(1) {
            flight.fly(STEP_NM / 2.0);
            assert_eq!(flight.is_told(), None, "{code:?}");
            steps_before += 1;
            assert!(steps_before < 1_000);
        }
        assert!(steps_before > 200, "{steps_before}");
        assert_eq!(flight.deck.navigation().active_place(), Some(2));
    }
}
