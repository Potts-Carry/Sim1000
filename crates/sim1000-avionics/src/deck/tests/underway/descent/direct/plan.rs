// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What a direct course does with the altitudes of the plan.

use super::super::super::held::rounds_behind;
use super::*;
use crate::direct_to::Over;
use crate::flight_display::Window;
use crate::flight_plan::How;
use crate::plan_work::{PlanFault, PlanWindow};
use crate::setup::North;

impl Crew {
    /// Takes the end of the leg at this place of the plan out of the list in the window.
    fn choose_place(&mut self, place: usize) {
        let line = i8::try_from(place.saturating_add(1)).unwrap();
        self.work(&[DirectTo, SmallFms(-1), LargeFms(line), Enter]);
    }
}

/// The distance before another waypoint is not that before this one.
///
/// [2: VNV-107]
#[test]
fn another_leg_of_the_plan_has_nothing_of_the_direct_course() {
    for on in BOTH {
        let mut crew = Crew::far(on);
        crew.work(&[DirectTo, TO_ALTITUDE, LargeFms(1)]);
        crew.work(&FIVE_MILES);
        crew.work(&[Enter, Enter]);
        crew.work(&[DirectTo]);
        assert_eq!(crew.told(), (Some(Feet(3_000.0)), 5));
        // It closes, and opens with the leg at the cursor of the plan.
        crew.work(&[DirectTo, Act::FlightPlan]);
        if on == Display::MultiFunction {
            // The page was open. The altitude of ONE has a place of its own for the cursor.
            crew.work(&[Act::FlightPlan, Act::PushFms, LargeFms(1)]);
        }
        crew.work(&[LargeFms(1), DirectTo]);
        assert_eq!(crew.stands().0, "TWO");
        assert_eq!(crew.told(), (None, 0));
    }
}

/// The offset was one for the altitude of the direct course.
///
/// [2: VNV-109]
#[test]
fn another_altitude_in_the_plan_takes_the_offset_away() {
    for on in BOTH {
        let mut crew = Crew::far(on);
        crew.work(&[DirectTo, TO_ALTITUDE, LargeFms(1)]);
        crew.work(&FIVE_MILES);
        crew.work(&[Enter, Enter, DirectTo]);
        assert_eq!(crew.told(), (Some(Feet(3_000.0)), 5));
        crew.work(&[DirectTo]);
        crew.flight.set_altitude(1, at(2_000.0));
        crew.work(&[DirectTo]);
        assert_eq!(crew.told(), (Some(Feet(2_000.0)), 0), "{on:?}");
    }
}

/// Without a place there is no direct course, and the plan stays as it was. Where the aircraft is reckoned to be there
/// is one.
///
/// [2: VNV-107 failure]
#[test]
fn an_altitude_counts_once_the_direct_course_is_flown() {
    for on in BOTH {
        for is_reckoned in [false, true] {
            let mut crew = Crew::far(on);
            crew.flight.says.mach = Some(0.2);
            if !is_reckoned {
                // Near the airport of departure the place is lost.
                crew.flight.at = Some(LatLon::new(0.1, 0.0));
                crew.work(&[]);
            }
            crew.flight.says.nose_deg = Some(0.0);
            crew.work(&[DirectTo, TO_ALTITUDE]);
            crew.work(&[SmallFms(1), LargeFms(1), SmallFms(1), Enter, Enter]);
            assert_eq!(crew.told(), (Some(Feet(4_000.0)), 0));
            crew.flight.at = None;
            crew.flight.says.track_deg = None;
            crew.flight.says.ground_kt = None;
            for _ in 0..500 {
                crew.work(&[]);
            }
            assert_eq!(crew.flight.deck.is_reckoning(), is_reckoned);
            crew.work(&[Enter]);
            let active = crew.flight.deck.navigation().active().unwrap();
            assert_eq!(active.direct().is_some(), is_reckoned, "{on:?}");
            let (over, ft) = if is_reckoned {
                (None, 4_000.0)
            } else {
                (Some(Over::Fault(PlanFault::NoPosition)), 3_000.0)
            };
            assert_eq!(crew.window().and_then(|window| window.over), over);
            assert_eq!(crew.planned(1), at(ft));
        }
    }
}

/// What the plan has at the fix of a hold counts for a direct course to the hold, and is not taken away. A leg before
/// it that has none is left as it is.
///
/// [2: VNV-091 limit]
#[test]
fn the_altitude_at_the_fix_of_a_hold_stays() {
    let level = (CrewAltitude::Level(30), CrossingAltitude::Level(30));
    for (on, (given, shown)) in [
        (Display::Flight, (at(3_000.0), Feet(3_000.0))),
        (Display::MultiFunction, level),
    ] {
        let flight = rounds_behind(&[fix("DEPZ", 0.05)], Code::Hm);
        let mut crew = Crew::high(on, flight);
        let first = crew.flight.place("DEPA");
        crew.flight.set_altitude(first, given);
        crew.choose_place(first + 1);
        assert_eq!(crew.told(), (Some(shown), 0));
        crew.work(&[Enter]);
        let navigation = crew.flight.deck.navigation();
        assert_eq!(navigation.active_place(), Some(first + 1));
        let planned = [first - 1, first].map(|place| crew.planned(place));
        assert_eq!(planned, [CrewAltitude::Published, given]);
        assert_eq!(crew.target(), Some(shown));
    }
}

/// A course that is refused changes no altitude either. The window does not ask for one without a place, so that this
/// holds is of the plan alone.
#[test]
fn a_refused_direct_course_leaves_the_plan_as_it_was() {
    let mut crew = Crew::far(Display::Flight);
    let plan = &mut crew.flight.deck.counted.plan;
    let to = plan.flown_to().unwrap();
    let how = How {
        course: None,
        north: North::Magnetic,
        altitude: Some(Feet(4_000.0)),
        before_nm: 0,
    };
    assert!(!plan.fly_direct(to, how, Here { at: None }));
    assert_eq!(crew.planned(1), at(3_000.0));
}

/// The altitude is written into the plan, which the page shows with its cursor. It is told when the flight display does
/// that, also in the same step.
///
/// [2: FPL-237 normal] [2: FPL-237 limit]
#[test]
fn the_page_is_not_told_of_an_altitude_from_its_own_display() {
    let (left, right) = (Display::Flight, Display::MultiFunction);
    let told = |crew: &Crew| crew.page().plan.unwrap().window;
    let give = |crew: &mut Crew, altitude: &[Act]| {
        crew.work(&[DirectTo, TO_ALTITUDE]);
        crew.work(altitude);
        crew.work(&[Enter, Enter]);
    };
    let mut crew = Crew::far(right);
    crew.work(&[Act::PushFms]);
    give(&mut crew, &THREE_THOUSAND);
    crew.work(&[Enter]);
    assert_eq!((crew.window(), told(&crew)), (None, None));
    // The menu of the window takes the altitude away.
    crew.work(&[DirectTo, Menu, Enter, DirectTo]);
    assert_eq!(crew.planned(1), CrewAltitude::Off);
    assert_eq!((crew.window(), told(&crew)), (None, None));
    // Now both displays confirm at once.
    give(&mut crew, &THREE_THOUSAND);
    crew.on = left;
    give(&mut crew, &THREE_THOUSAND);
    crew.hands(&[left, right].map(|on| Hand { on, act: Enter }));
    assert_eq!(told(&crew), Some(PlanWindow::Modified));
}

/// On the flight display the window for a direct course closes that of the plan, so that nothing can be at work there
/// when the altitude is written into the plan.
///
/// [2: FPL-237 normal]
#[test]
fn the_window_of_the_plan_has_nothing_to_tell_of_a_direct_course() {
    let mut crew = Crew::far(Display::Flight);
    let has_plan = |crew: &Crew| {
        let window = crew
            .flight
            .deck
            .flight_display()
            .unwrap()
            .unit
            .shown()
            .window;
        matches!(window, Some(Window::Plan(_)))
    };
    crew.work(&[Act::FlightPlan, LargeFms(1)]);
    assert!(has_plan(&crew));
    crew.work(&[DirectTo]);
    assert!(!has_plan(&crew));
    crew.work(&[TO_ALTITUDE]);
    crew.work(&THREE_THOUSAND);
    crew.work(&[Enter, Enter, Enter]);
    assert_eq!(crew.planned(2), at(3_000.0));
    crew.work(&[Act::FlightPlan]);
    assert!(has_plan(&crew));
    assert_eq!(crew.flight.window(Display::Flight), None);
}
