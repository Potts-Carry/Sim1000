// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The crew changes the angle and the rate of the way down in the box, and begins to go down at once.

use core::time::Duration;

use super::counts::{NO_ROLE, procedure};
use super::page::near;
use super::*;
use crate::leg_name::LegEnd;
use crate::plan_list::CursorOn;
use crate::plan_work::{PlanQuestion, PlanWindow};
use crate::softkeys::levels::Look;
use crate::vertical_navigation::ProfileField::{self, Angle, Rate};
use crate::vertical_navigation::Until;

use Act::{Clear, ClearReleased, Enter, LargeFms, PushFms, SmallFms};

/// The softkey that puts the cursor into the box, and the one that begins the descent here.
const PROFILE: Act = Act::Softkey(6);
const DOWN: Act = Act::Softkey(8);

impl Flight {
    fn hands(&mut self, acts: &[Act]) {
        self.work_on(Display::MultiFunction, acts);
    }

    /// What is highlighted in the box while the cursor is in the bright half of its flashing.
    fn lit_field(&mut self) -> Option<ProfileField> {
        let lit = (0..50).find_map(|_| self.figures().lit);
        // It is dark in between.
        assert_eq!(
            lit.is_some(),
            lit.is_some() && (0..50).any(|_| self.figures().lit.is_none())
        );
        lit
    }

    /// Whether the two keys can be pressed.
    fn keys(&self) -> [bool; 2] {
        let row = self.right().softkeys;
        [5, 7].map(|place| {
            let key = row[place].unwrap();
            assert!(["VNV Prof", "VNV"].contains(&key.label));
            key.look != Look::Subdued
        })
    }

    /// The point and the altitude that are asked about.
    fn asked(&self) -> Option<(String, CrossingAltitude)> {
        match self.right().plan.unwrap().window? {
            PlanWindow::Question {
                what: PlanQuestion::Down(to, altitude),
                is_yes: true,
            } => match to.end {
                LegEnd::Point(ident) => Some((String::from(ident.as_str()), altitude)),
                end => panic!("{end:?}"),
            },
            window => panic!("{window:?}"),
        }
    }
}

/// Twenty miles before ONE, which is to be crossed 2,000 feet below.
fn far() -> Flight {
    let mut flight = down().on_the_page();
    let _far = flight.told_at(20.0, 5_000.0);
    flight
}

/// At 120 knots a tenth of a degree is about 21 feet per minute.
///
/// [2: VNV-047] [2: VNV-049] [2: VNV-104]
#[test]
fn the_angle_and_the_rate_are_changed_in_the_box() {
    for by_key in [true, false] {
        let mut flight = far();
        assert_eq!(flight.lit_field(), None);
        if by_key {
            flight.hands(&[PROFILE]);
        } else {
            flight.choose_option("Select VNV Profile Window");
        }
        assert_eq!(flight.lit_field(), Some(Rate));
        flight.hands(&[LargeFms(1)]);
        assert_eq!(flight.lit_field(), Some(Angle));
        flight.hands(&[SmallFms(-5)]);
        let steeper = flight.figures();
        near(steeper.angle_deg, -3.0, 1e-6);
        near(steeper.path_fpm, -636.9, 0.5);
        // The descent begins later by that: 2,000 feet take 188 seconds now.
        let Until::Top(Some(time)) = steeper.until else {
            panic!("{steeper:?}");
        };
        near(Some(time.as_secs_f64()), 600.0 - 188.4, 1.0);
        flight.hands(&[SmallFms(1), LargeFms(-1)]);
        assert_eq!(flight.lit_field(), Some(Rate));
        near(flight.figures().angle_deg, -2.9, 1e-6);
        // From 615.6 the first click goes to the next whole hundred.
        flight.hands(&[SmallFms(-1)]);
        near(flight.figures().path_fpm, -700.0, 1e-6);
        // That is 3.30 degrees, and 3.2 are 679 feet per minute.
        flight.hands(&[LargeFms(1), SmallFms(1)]);
        near(flight.figures().angle_deg, -3.2, 1e-6);
        flight.hands(&[LargeFms(-1), SmallFms(2)]);
        near(flight.figures().path_fpm, -500.0, 1e-6);
        near(flight.figures().angle_deg, -2.356, 0.001);
        // Nothing is left to confirm, and the knob takes the cursor away.
        flight.hands(&[Enter]);
        assert_eq!(flight.lit_field(), Some(Rate));
        flight.hands(&[PushFms]);
        assert_eq!(flight.lit_field(), None);
        flight.hands(&[SmallFms(1)]);
        near(flight.figures().path_fpm, -500.0, 1e-6);
    }
}

/// [2: VNV-104 limit] [2: VNV-096 limit]
#[test]
fn no_click_leads_beyond_what_a_path_may_have() {
    let mut flight = far();
    flight.hands(&[PROFILE, LargeFms(1), SmallFms(-100)]);
    near(flight.figures().angle_deg, -6.0, 1e-6);
    flight.hands(&[SmallFms(100)]);
    near(flight.figures().angle_deg, -0.1, 1e-6);
    // At 600 knots six degrees would be 6,386 feet per minute.
    flight.says.ground_kt = Some(600.0);
    flight.step();
    flight.hands(&[LargeFms(-1), SmallFms(-100)]);
    near(flight.figures().path_fpm, -4_000.0, 1e-6);
    flight.hands(&[SmallFms(100)]);
    near(flight.figures().path_fpm, -100.0, 1e-6);
    // Without a speed nobody knows the rate, and the angle can be changed all the same.
    flight.says.ground_kt = None;
    let before = flight.figures();
    flight.hands(&[SmallFms(-1)]);
    assert_eq!(flight.figures().angle_deg, before.angle_deg);
    flight.hands(&[LargeFms(1), SmallFms(-1)]);
    near(flight.figures().angle_deg, -0.1, 1e-6);
}

/// The two halves of 02177-03b#fig-5-57.
///
/// [2: VNV-105] [2: VNV-088 invalid]
#[test]
fn without_a_path_the_keys_are_dead_and_the_cursor_goes() {
    let mut flight = far();
    assert_eq!(flight.keys(), [true; 2]);
    let options = ["Select VNV Profile Window", "VNV"];
    assert_eq!(options.map(|option| flight.offers(option)), [true; 2]);
    flight.hands(&[PROFILE]);
    // The crew does not want to be led down.
    flight.hands(&[Act::Softkey(7)]);
    assert_eq!((flight.keys(), flight.lit_field()), ([false; 2], None));
    assert_eq!(options.map(|option| flight.offers(option)), [false; 2]);
    flight.hands(&[PROFILE, DOWN]);
    assert_eq!((flight.lit_field(), flight.asked()), (None, None));
    // The cursor does not come back with the path.
    flight.hands(&[Act::Softkey(7)]);
    assert_eq!((flight.keys(), flight.lit_field()), ([true; 2], None));
    // No altitude is ahead.
    flight.set_altitude(1, CrewAltitude::Off);
    flight.step();
    assert_eq!(flight.keys(), [false; 2]);
}

/// [2: VNV-105]
#[test]
fn there_is_one_cursor_on_the_page() {
    let mut flight = far();
    flight.hands(&[PushFms, PROFILE]);
    assert_eq!(flight.right().plan.unwrap().cursor, None);
    assert_eq!(flight.lit_field(), Some(Rate));
    // A question about the plan has the knob.
    flight.choose_option("Invert Flight Plan");
    assert_eq!(flight.lit_field(), None);
    flight.hands(&[Clear, ClearReleased, SmallFms(-1)]);
    near(flight.figures().angle_deg, -2.5, 1e-6);
    // Another page takes it away.
    flight.hands(&[PushFms, PROFILE, Act::FlightPlan, Act::FlightPlan]);
    assert!(flight.right().way_down.is_some());
    assert_eq!(flight.lit_field(), None);
    // The knob belongs to the box and no longer to the names of the pages.
    flight.hands(&[SmallFms(1), SmallFms(-1)]);
    assert!(flight.right().window.is_some() && flight.right().way_down.is_some());
    flight.hands(&[PROFILE]);
    assert!(flight.right().window.is_none());
    // The menu has the knob while it is open.
    flight.hands(&[Act::Menu, SmallFms(1), PushFms]);
    assert_eq!(flight.right().menu, None);
    assert_eq!(flight.lit_field(), Some(Rate));
    near(flight.figures().angle_deg, -2.5, 1e-6);
}

/// From twenty miles away it is a shallow way down, and nothing else of the plan changes.
///
/// [2: VNV-088] [2: VNV-089] [2: VNV-093]
#[test]
fn the_descent_begins_at_once_and_is_spread_over_the_way() {
    for by_key in [true, false] {
        let mut flight = far();
        assert!(matches!(flight.figures().until, Until::Top(_)));
        let plan = flight.deck.navigation().plan().clone();
        if by_key {
            flight.hands(&[DOWN]);
        } else {
            flight.choose_option("VNV");
        }
        assert_eq!(flight.asked(), Some((String::from("ONE"), Feet(3_000.0))));
        assert!(matches!(flight.figures().until, Until::Top(_)));
        flight.hands(&[Enter]);
        assert_eq!(flight.asked(), None);
        let down = flight.figures();
        assert_eq!(down.until, Until::Bottom(Some(Duration::from_secs(600))));
        near(down.above_ft, 0.0, 0.5);
        near(down.path_fpm, -200.0, 0.5);
        assert_eq!(*flight.deck.navigation().plan(), plan);
        // Half way it is half way down.
        let _half = flight.told_at(10.0, 4_000.0);
        near(flight.figures().above_ft, 0.0, 0.5);
    }
}

/// [2: VNV-093]
#[test]
fn nothing_changes_unless_the_crew_confirms_it() {
    for no in [&[SmallFms(1), Enter][..], &[Clear, ClearReleased]] {
        let mut flight = far();
        let before = flight.figures();
        flight.hands(&[DOWN]);
        flight.hands(no);
        assert_eq!(flight.asked(), None);
        let now = flight.figures();
        assert_eq!(
            (now.angle_deg, now.target),
            (before.angle_deg, before.target)
        );
        assert!(matches!(now.until, Until::Top(_)));
    }
}

/// FIRST is to be crossed at 5,000 feet and LAST at 4,000, and the aircraft is at 9,000.
///
/// [2: VNV-092] [2: VNV-088]
#[test]
fn it_leads_to_the_altitude_at_the_cursor_or_to_the_first() {
    let limits = [5_000.0, 4_000.0].map(|ft| Some(AltitudeLimit::At(ft)));
    let begun = |ident: Option<&str>| {
        let mut flight = procedure(ProcedureKind::Arrival, limits, NO_ROLE).on_the_page();
        flight.step();
        if let Some(ident) = ident {
            flight.hands(&[PushFms]);
            let wanted = (String::from(ident), CursorOn::Name);
            let is_there = (0..9).any(|_| {
                let is_it = flight.cursor() == wanted;
                if !is_it {
                    flight.hands(&[LargeFms(1)]);
                }
                is_it
            });
            assert!(is_there, "{ident}");
        }
        flight.hands(&[DOWN]);
        let asked = flight.asked().unwrap();
        flight.hands(&[Enter]);
        assert_eq!(flight.figures().target.unwrap().1, asked.1);
        assert!(matches!(flight.figures().until, Until::Bottom(_)));
        asked
    };
    let first = (String::from("FIRST"), Feet(5_000.0));
    let last = (String::from("LAST"), Feet(4_000.0));
    assert_eq!(begun(None), first);
    assert_eq!(begun(Some("FIRST")), first);
    assert_eq!(begun(Some("LAST")), last);
    // The airport has none.
    assert_eq!(begun(Some("BBBB")), first);
}

/// [2: VNV-088 limit]
#[test]
fn an_altitude_that_is_behind_is_not_led_to() {
    let limits = [5_000.0, 4_000.0].map(|ft| Some(AltitudeLimit::At(ft)));
    let mut flight = procedure(ProcedureKind::Arrival, limits, NO_ROLE).on_the_page();
    let legs = flight.deck.navigation().plan().legs();
    let ends = |leg: &avionics_plan::PlanLeg| leg.ends_at().map(|end| end.ident);
    let last = legs
        .iter()
        .position(|leg| ends(leg).is_some_and(|ident| ident.as_str() == "LAST"));
    flight.activate(last.unwrap());
    flight.step();
    flight.hands(&[DOWN]);
    assert_eq!(flight.asked().unwrap().1, Feet(4_000.0));
}

/// Neither is there a way down from a place that is only reckoned, nor do the keys work behind another window.
///
/// [2: VNV-106 invalid] [2: VNV-105]
#[test]
fn the_keys_are_dead_while_nothing_can_be_done_with_them() {
    let mut flight = far();
    flight.hands(&[Act::DirectTo]);
    assert_eq!(flight.keys(), [false; 2]);
    flight.hands(&[Act::DirectTo]);
    assert_eq!(flight.keys(), [true; 2]);
    // The aircraft goes on in the direction of its nose, and still nobody has measured where it is.
    flight.says.mach = Some(0.2);
    flight.says.nose_deg = Some(0.0);
    flight.says.east_deg = Some(0.0);
    flight.deck.set_variation(Variation(|_| Some(0.0)));
    flight.step();
    assert_eq!(flight.keys(), [true; 2]);
    flight.at = None;
    flight.says.track_deg = None;
    flight.says.ground_kt = None;
    for _ in 0..500 {
        flight.step();
    }
    assert!(flight.deck.is_reckoning());
    assert_eq!(flight.keys(), [false; 2]);
}

/// [2: VNV-106]
#[test]
fn what_cannot_be_flown_from_here_is_not_offered() {
    let mut flight = far();
    for (nm, feet, can_be) in [
        (20.0, 5_000.0, true),
        // It is below the altitude already.
        (20.0, 2_900.0, false),
        // In a mile no path goes down so far.
        (1.0, 5_000.0, false),
        (4.0, 5_000.0, true),
    ] {
        let _there = flight.told_at(nm, feet);
        flight.step();
        assert_eq!(flight.keys()[1], can_be, "{nm} {feet}");
    }
    // It is asked while it can be, and confirmed when it cannot any more.
    flight.hands(&[DOWN]);
    assert!(flight.asked().is_some());
    let _low = flight.told_at(4.0, 2_900.0);
    flight.hands(&[Enter]);
    assert_eq!(flight.asked(), None);
    let _back = flight.told_at(20.0, 5_000.0);
    near(flight.figures().angle_deg, -2.5, 1e-6);
}

/// Both clicks of one step count.
///
/// [2: VNV-104]
#[test]
fn two_clicks_in_one_step_are_two() {
    let mut flight = far();
    flight.hands(&[PROFILE, LargeFms(1)]);
    flight.hands(&[SmallFms(-1), SmallFms(-1)]);
    near(flight.figures().angle_deg, -2.7, 1e-6);
    // 573 feet per minute become 600, 700 and 800, and that is an angle of 3.77 degrees.
    flight.hands(&[LargeFms(-1), SmallFms(-1), SmallFms(-1), SmallFms(-1)]);
    near(flight.figures().path_fpm, -800.0, 1e-6);
    flight.hands(&[SmallFms(1), LargeFms(1), SmallFms(-1)]);
    // 700 are a little less than 3.3 degrees.
    near(flight.figures().angle_deg, -3.3, 1e-6);
    // 3.8 degrees are 807 feet per minute, and the next whole hundred is 900.
    flight.hands(&[SmallFms(-5), LargeFms(-1), SmallFms(-1)]);
    near(flight.figures().path_fpm, -900.0, 1e-6);
}

/// A direct course to the same waypoint has the usual way down, whatever was chosen before.
///
/// [2: VNV-110]
#[test]
fn a_direct_course_ends_what_the_crew_has_chosen_for_the_path() {
    for on in [Display::Flight, Display::MultiFunction] {
        for begun in [true, false] {
            let mut flight = far();
            if begun {
                flight.hands(&[DOWN, Enter]);
                assert!(matches!(flight.figures().until, Until::Bottom(_)));
            } else {
                flight.hands(&[PROFILE, LargeFms(1), SmallFms(-5), PushFms]);
                near(flight.figures().angle_deg, -3.0, 1e-6);
            }
            flight.work_on(on, &[Act::DirectTo, Enter, Enter]);
            let figures = flight.figures();
            assert_eq!(figures.target.unwrap().1, Feet(3_000.0));
            near(figures.angle_deg, -2.5, 1e-6);
            assert!(matches!(figures.until, Until::Top(_)), "{figures:?}");
        }
    }
}

/// The descent that was begun led to the altitude of then. An angle that was chosen is one for every altitude.
///
/// [2: VNV-110]
#[test]
fn another_altitude_ends_the_descent_that_was_begun() {
    let mut flight = far();
    flight.hands(&[DOWN, Enter]);
    // It goes on while nothing changes.
    let _half = flight.told_at(10.0, 4_000.0);
    assert!(matches!(flight.figures().until, Until::Bottom(_)));
    let _back = flight.told_at(20.0, 5_000.0);
    flight.set_altitude(1, at(4_000.0));
    let figures = flight.figures();
    assert_eq!(figures.target.unwrap().1, Feet(4_000.0));
    near(figures.angle_deg, -2.5, 1e-6);
    assert!(matches!(figures.until, Until::Top(_)), "{figures:?}");
    flight.hands(&[PROFILE, LargeFms(1), SmallFms(-5)]);
    flight.set_altitude(1, at(3_000.0));
    near(flight.figures().angle_deg, -3.0, 1e-6);
}

/// The aircraft has stayed too high for ONE, so that TWO is led down to. An altitude at ONE that can be reached has the
/// usual path again.
///
/// [2: VNV-110]
#[test]
fn a_descent_that_was_left_does_not_come_back() {
    let mut flight = far();
    flight.set_altitude(2, at(1_000.0));
    flight.hands(&[DOWN, Enter]);
    assert!(matches!(flight.figures().until, Until::Bottom(_)));
    let _near = flight.told_at(2.0, 5_000.0);
    assert_eq!(flight.figures().target.unwrap().1, Feet(1_000.0));
    flight.set_altitude(1, at(4_500.0));
    let figures = flight.figures();
    assert_eq!(figures.target.unwrap().1, Feet(4_500.0));
    near(figures.angle_deg, -2.5, 1e-6);
}

/// An angle that the crew chooses while it goes down takes the place of the descent that was begun.
///
/// [2: VNV-110 normal]
#[test]
fn an_angle_that_is_chosen_afterwards_stays() {
    let mut flight = far();
    flight.hands(&[DOWN, Enter]);
    // From 0.94 degrees.
    flight.hands(&[PROFILE, LargeFms(1), SmallFms(-5), PushFms]);
    near(flight.figures().angle_deg, -1.4, 1e-6);
    flight.set_altitude(1, at(4_000.0));
    near(flight.figures().angle_deg, -1.4, 1e-6);
}

/// Both displays confirm in the same step: the one a direct course to ONE, and then the other that the crew goes down
/// at once.
///
/// [2: VNV-110 limit]
#[test]
fn a_descent_that_is_begun_after_a_direct_course_counts() {
    let mut flight = far();
    flight.work(&[Act::DirectTo, Enter]);
    flight.hands(&[DOWN]);
    assert!(flight.asked().is_some());
    flight.give(&[Display::Flight, Display::MultiFunction].map(|on| Hand { on, act: Enter }));
    let active = flight.deck.navigation().active().unwrap();
    assert!(active.direct().is_some());
    let figures = flight.figures();
    assert!(matches!(figures.until, Until::Bottom(_)), "{figures:?}");
}

/// [2: VNV-098]
#[test]
fn what_was_chosen_for_the_path_goes_with_vertical_navigation() {
    for begun in [true, false] {
        let mut flight = far();
        if begun {
            flight.hands(&[DOWN, Enter]);
        } else {
            flight.hands(&[PROFILE, LargeFms(1), SmallFms(-5), PushFms]);
        }
        flight.hands(&[Act::Softkey(7)]);
        flight.hands(&[Act::Softkey(7)]);
        let figures = flight.figures();
        assert_eq!(figures.target.unwrap().1, Feet(3_000.0));
        near(figures.angle_deg, -2.5, 1e-6);
        assert!(matches!(figures.until, Until::Top(_)), "{figures:?}");
    }
}
