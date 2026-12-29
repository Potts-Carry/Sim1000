// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew hears of the turn to the next leg before it begins.

use avionics_base::legs::{Length, Side};

use super::held::hold;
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
