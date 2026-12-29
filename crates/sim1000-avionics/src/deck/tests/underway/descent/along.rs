// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Points on the way of the plan before and behind one that is there.
//!
//! From AAAA it is sixty miles to ONE, and as many on to TWO. The plan ends far behind at BBBB.

use super::counts::{AT, procedure};
use super::*;
use crate::leg_name::{LegEnd, LegName};
use crate::plan_work::{PlanFault, PlanQuestion, PlanWindow};
use crate::softkeys::levels::Look;

use Act::{Clear, Enter, LargeFms, PushFms, SmallFms, Softkey};

const KEY: Act = Softkey(9);
const OPTION: &str = "Create ATK Offset Waypoint";
/// The entry has a sign and three figures. These hands make them -012 and +012.
const TWELVE_BEFORE: [Act; 4] = [LargeFms(2), SmallFms(1), LargeFms(1), SmallFms(2)];
const TWELVE_BEHIND: [Act; 5] = [
    SmallFms(1),
    LargeFms(2),
    SmallFms(1),
    LargeFms(1),
    SmallFms(2),
];

/// A leg by the name of its point, how far from that it ends, and how long it is.
type Way = (&'static str, Option<i16>, f64);

impl Flight {
    /// Checks the legs between the ends of the plan.
    fn leads(&self, wanted: &[Way]) {
        let plan = self.deck.navigation().plan();
        let legs = plan.legs().iter().zip(plan.figures()).skip(1);
        let legs: Vec<_> = legs
            .map(|(leg, figures)| {
                let name = LegName::of(leg);
                let ident = match name.end {
                    LegEnd::Point(ident) => String::from(ident.as_str()),
                    end => panic!("{end:?}"),
                };
                (ident, name.along_nm, figures.nm.unwrap())
            })
            .filter(|(ident, ..)| ident != "BBBB")
            .collect();
        let is_it = |(is, wanted): (&(String, Option<i16>, f64), &Way)| {
            is.0 == wanted.0 && is.1 == wanted.1 && (is.2 - wanted.2).abs() < 0.2
        };
        assert!(
            legs.len() == wanted.len() && legs.iter().zip(wanted).all(is_it),
            "{legs:?}"
        );
    }

    /// The entry of a distance on this display: from where, and what stands there.
    fn along(&self, on: Display) -> Option<(String, String, usize)> {
        match self.window(on)? {
            PlanWindow::Along { of, nm, .. } => {
                Some((String::from(of.as_str()), nm.letters().collect(), nm.place))
            }
            window => panic!("{window:?}"),
        }
    }

    fn key_is_lit(&self) -> bool {
        self.right().softkeys[8].unwrap().look != Look::Subdued
    }
}

/// With the plan open on both displays and the cursor on ONE, to which the aircraft flies.
fn at_one() -> Flight {
    let mut flight = Flight::new(&[&two_points]);
    flight.activate(1);
    flight.work(&[Act::FlightPlan]);
    let mut flight = flight.on_the_page();
    flight.work_on(Display::MultiFunction, &[PushFms]);
    flight
}

/// [2: FPL-125 normal] [2: FPL-131 normal] [2: FPL-245 normal]
#[test]
fn a_point_is_put_before_or_behind_the_one_at_the_cursor() {
    for on in Display::ALL {
        for (hands, wanted) in [
            (
                &TWELVE_BEFORE[..],
                [
                    ("ONE", Some(-12), 48.0),
                    ("ONE", None, 12.0),
                    ("TWO", None, 60.0),
                ],
            ),
            (
                &TWELVE_BEHIND[..],
                [
                    ("ONE", None, 60.0),
                    ("ONE", Some(12), 12.0),
                    ("TWO", None, 48.0),
                ],
            ),
        ] {
            let mut flight = at_one();
            assert!(flight.choose(on, OPTION));
            let begins = (String::from("ONE"), String::from("-000"), 0);
            assert_eq!(flight.along(on), Some(begins));
            flight.work_on(on, hands);
            flight.leads(&[("ONE", None, 60.0), ("TWO", None, 60.0)]);
            flight.work_on(on, &[Enter]);
            flight.leads(&wanted);
            assert_eq!(flight.window(on), None);
        }
    }
}

/// The softkey does the same as the option. What was entered is lost with the key that takes back, and with the knob.
///
/// [2: FPL-131 normal] [2: FPL-245 normal]
#[test]
fn the_softkey_begins_it_and_two_hands_take_it_back() {
    let right = Display::MultiFunction;
    let mut flight = at_one();
    for back in [Clear, PushFms] {
        assert!(flight.key_is_lit());
        flight.work_on(right, &[KEY]);
        flight.work_on(right, &TWELVE_BEFORE);
        let entry = (String::from("ONE"), String::from("-012"), 3);
        assert_eq!(flight.along(right), Some(entry));
        flight.work_on(right, &[back]);
        assert_eq!(flight.window(right), None);
        flight.work_on(right, &[Enter]);
        flight.leads(&[("ONE", None, 60.0), ("TWO", None, 60.0)]);
    }
    // The knob has taken the cursor too, so that there is no point any more to measure from.
    assert!(!flight.key_is_lit());
    flight.work_on(right, &[KEY]);
    assert_eq!(flight.window(right), None);
}

/// Without a distance the key that confirms does nothing, and the entry stays.
///
/// [2: FPL-125 limit] [2: FPL-245 limit]
#[test]
fn noughts_are_no_distance() {
    let right = Display::MultiFunction;
    let mut flight = at_one();
    flight.work_on(right, &[KEY]);
    flight.work_on(right, &[Enter]);
    let entry = (String::from("ONE"), String::from("-000"), 0);
    assert_eq!(flight.along(right), Some(entry));
    flight.leads(&[("ONE", None, 60.0), ("TWO", None, 60.0)]);
    // The last figure is the one of the single miles.
    flight.work_on(right, &[LargeFms(9), SmallFms(1), Enter]);
    flight.leads(&[
        ("ONE", Some(-1), 59.0),
        ("ONE", None, 1.0),
        ("TWO", None, 60.0),
    ]);
}

/// [2: FPL-126]
#[test]
fn a_point_can_have_several_beside_it() {
    let right = Display::MultiFunction;
    let mut flight = at_one();
    for hands in [
        &[LargeFms(2), SmallFms(2)][..],
        &TWELVE_BEFORE,
        &TWELVE_BEHIND,
    ] {
        flight.work_on(right, &[KEY]);
        flight.work_on(right, hands);
        flight.work_on(right, &[Enter]);
        // The cursor is still on the point from which they are measured.
        assert_eq!(flight.window(right), None);
    }
    flight.leads(&[
        ("ONE", Some(-20), 40.0),
        ("ONE", Some(-12), 8.0),
        ("ONE", None, 12.0),
        ("ONE", Some(12), 12.0),
        ("TWO", None, 48.0),
    ]);
}

/// The leg to TWO is sixty miles long, the aircraft still has thirty to ONE, and nothing follows BBBB.
///
/// [2: FPL-127 normal] [2: FPL-127 limit] [2: FPL-246 invalid]
#[test]
fn it_lies_on_the_leg_beside_its_point() {
    let right = Display::MultiFunction;
    // The large ring stops at the altitude of a point too, and at the line for one that is entered.
    for (clicks, digits, is_before, is_there) in [
        (0, [2, 9], true, true),
        // Behind the aircraft, though on the leg.
        (0, [3, 1], true, false),
        (0, [5, 9], false, true),
        (0, [6, 1], false, false),
        (2, [5, 9], true, true),
        (2, [6, 1], true, false),
        (5, [0, 1], false, false),
        (5, [0, 1], true, true),
    ] {
        let mut flight = at_one();
        flight.at = Some(LatLon::new(0.5, 0.0));
        flight.work_on(right, &[LargeFms(clicks)]);
        flight.work_on(right, &[KEY]);
        let [tens, ones] = digits;
        let sign = SmallFms(i8::from(!is_before));
        let hands = [
            sign,
            LargeFms(2),
            SmallFms(tens),
            LargeFms(1),
            SmallFms(ones),
        ];
        flight.work_on(right, &hands);
        flight.work_on(right, &[Enter]);
        let refused = (!is_there).then_some(PlanWindow::Fault(PlanFault::Invalid));
        assert_eq!(
            flight.window(right),
            refused,
            "{clicks} {digits:?} {is_before}"
        );
        let legs = flight.deck.navigation().plan().legs().len();
        assert_eq!(legs, if is_there { 5 } else { 4 });
    }
}

/// Behind an altitude and where the crew ends a leg nobody knows how long the next one is, and from the final fix on
/// the approach stays as it is.
///
/// [2: FPL-128 invalid] [2: FPL-246 invalid]
#[test]
fn some_points_have_no_place_beside_them() {
    let right = Display::MultiFunction;
    let roles = [FixRole::Final, FixRole::Enroute];
    let mut flight = procedure(ProcedureKind::Approach, [None, AT], roles).on_the_page();
    flight.work_on(right, &[PushFms]);
    for (clicks, is_lit) in [(0, false), (2, false)] {
        flight.work_on(right, &[LargeFms(clicks)]);
        assert_eq!(flight.key_is_lit(), is_lit);
        flight.work_on(right, &[KEY]);
        assert_eq!(flight.window(right), None);
        assert_eq!(flight.choose(right, OPTION), is_lit);
    }
    // Before it, on the way to a point of the same approach, there is room.
    let roles = [FixRole::Initial, FixRole::Final];
    let mut flight = procedure(ProcedureKind::Approach, [None, AT], roles).on_the_page();
    flight.work_on(right, &[PushFms]);
    assert!(flight.key_is_lit());
}

/// [2: FPL-125 limit]
#[test]
fn a_distance_has_up_to_three_figures() {
    let right = Display::MultiFunction;
    let mut flight = at_one();
    flight.work_on(right, &[KEY, LargeFms(1)]);
    flight.work_on(right, &[SmallFms(9), LargeFms(1)].repeat(3));
    let ends = (String::from("ONE"), String::from("-999"), 3);
    assert_eq!(flight.along(right), Some(ends));
}

/// It keeps its place, and its distance cannot be entered anew: nothing is measured from it either.
///
/// [2: FPL-129] [2: FPL-246 invalid]
#[test]
fn a_point_on_the_way_stays_as_it_was_made() {
    let right = Display::MultiFunction;
    let mut flight = at_one();
    flight.work_on(right, &[KEY]);
    flight.work_on(right, &TWELVE_BEFORE);
    flight.work_on(right, &[Enter, LargeFms(-2)]);
    assert!(!flight.key_is_lit());
    flight.work_on(right, &[KEY]);
    assert_eq!(flight.window(right), None);
    assert!(!flight.choose(right, OPTION));
}

/// [2: FPL-132]
#[test]
fn it_is_asked_before_such_a_point_goes() {
    for on in Display::ALL {
        let mut flight = at_one();
        assert!(flight.choose(on, OPTION));
        flight.work_on(on, &TWELVE_BEFORE);
        flight.work_on(on, &[Enter]);
        // On the flight display the ring stops at the names alone.
        let back = if on == Display::Flight { -1 } else { -2 };
        flight.work_on(on, &[LargeFms(back)]);
        let asked = |is_yes| {
            let what = PlanQuestion::RemoveAlong;
            Some(PlanWindow::Question { what, is_yes })
        };
        let [stays, goes] = [3, 2].map(|legs| {
            let all = [
                ("ONE", Some(-12), 48.0),
                ("ONE", None, 12.0),
                ("TWO", None, 60.0),
            ];
            if legs == 3 {
                all.to_vec()
            } else {
                Vec::from([("ONE", None, 60.0), ("TWO", None, 60.0)])
            }
        });
        for no in [&[Clear][..], &[SmallFms(1), Enter]] {
            flight.work_on(on, &[Clear]);
            assert_eq!(flight.window(on), asked(true), "{on:?}");
            flight.work_on(on, no);
            assert_eq!(flight.window(on), None);
            flight.leads(&stays);
        }
        flight.work_on(on, &[Clear, Enter]);
        flight.leads(&goes);
    }
}

/// What the guide has it for: 02177-03b#s5-5-along-track-offsets.
///
/// [2: FPL-125 normal]
#[test]
fn the_way_down_leads_to_an_altitude_before_the_point() {
    let mut flight = at_one();
    let right = Display::MultiFunction;
    flight.work_on(right, &[KEY]);
    flight.work_on(right, &TWELVE_BEFORE);
    flight.work_on(right, &[Enter]);
    flight.set_altitude(1, at(3_000.0));
    // The second one behind the aircraft is ONE itself.
    let _soon = flight.told_at(12.0 + TOP_NM + 1.0, 5_000.0);
    let told = flight.told_at(12.0 + TOP_NM - 1.0, 4_735.0);
    assert_eq!(told.path.unwrap().target, Feet(3_000.0));
}

/// The crew changes the plan on the other display while a distance is entered.
///
/// [2: FPL-245 failure]
#[test]
fn a_plan_that_has_changed_meanwhile_is_not_changed_by_what_was_entered() {
    let right = Display::MultiFunction;
    let mut flight = at_one();
    flight.work_on(right, &[KEY]);
    flight.work_on(right, &TWELVE_BEFORE);
    // The other display takes ONE out.
    flight.work(&[Clear]);
    flight.work(&[Enter]);
    assert_eq!(flight.window(right), Some(PlanWindow::Modified));
    flight.work_on(right, &[Enter]);
    assert_eq!(flight.window(right), None);
    flight.leads(&[("TWO", None, 120.0)]);
}

/// The way along a course of the crew begins nowhere known, and nothing follows the last point of the plan.
///
/// [2: FPL-246 limit]
#[test]
fn a_point_that_is_flown_to_on_a_course_has_room_before_it() {
    let right = Display::MultiFunction;
    let mut flight = Flight::new(&[&two_points]);
    flight.at = Some(LatLon::new(3.5, 0.0));
    let plan = &mut flight.deck.counted.plan;
    let leg = plan.navigation().plan().legs().last().unwrap().id();
    let direct = Direct {
        course_deg: Some(0.0),
        ..Direct::STRAIGHT
    };
    let here = Here { at: flight.at };
    plan.command_at(&PlanCommand::DirectTo { leg, direct }, here);
    let mut flight = flight.on_the_page();
    flight.work_on(right, &[PushFms]);
    assert!(flight.key_is_lit());
    flight.work_on(right, &[KEY]);
    flight.work_on(right, &TWELVE_BEFORE);
    flight.work_on(right, &[Enter]);
    assert_eq!(flight.window(right), None);
    let legs = flight.deck.navigation().plan().legs();
    let names = legs.iter().map(|leg| LegName::of(leg).along_nm);
    assert_eq!(
        names.collect::<Vec<_>>(),
        [None, None, None, Some(-12), None]
    );
}
