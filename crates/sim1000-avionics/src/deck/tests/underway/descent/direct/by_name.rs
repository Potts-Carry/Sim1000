// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A direct course to a waypoint of the plan that was entered by its name, or that another way has brought into the
//! window, and what the other display does meanwhile.

use super::*;

/// The display that the crew has not used.
const fn other(on: Display) -> Display {
    match on {
        Display::Flight => Display::MultiFunction,
        Display::MultiFunction => Display::Flight,
    }
}

impl Crew {
    /// Before ONE at 3,000 feet and TWO at 1,000, with TWO entered by its first letter.
    fn with_the_second(on: Display) -> Self {
        let mut crew = Self::far(on);
        crew.flight.set_altitude(2, at(1_000.0));
        let legs = crew.flight.deck.navigation().plan().legs();
        let second = legs[2].ends_at().unwrap().clone();
        let mut database = few();
        database.0.push((second, ""));
        crew.database = Box::new(database);
        crew.work(&[DirectTo]);
        // T is the twentieth letter.
        crew.letters(&[20]);
        crew.work(&BACK_TO_ALTITUDE);
        assert_eq!(crew.stands().0, "TWO");
        crew
    }

    /// Flies direct to the airport outside of the plan, which is to be crossed at 3,000 feet.
    fn outside(on: Display) -> Self {
        let mut crew = Self::far(on);
        crew.work(&[DirectTo]);
        crew.letters(&[11]);
        crew.work(&BACK_TO_ALTITUDE);
        crew.work(&THREE_THOUSAND);
        crew.work(&[Enter, Enter, Enter]);
        assert_eq!(crew.flight.deck.navigation().active_place(), None);
        assert_eq!(crew.target(), Some(Feet(3_000.0)));
        crew
    }
}

/// The altitude of the plan is in the window, and the one that the crew gives instead goes into the plan. Neither
/// display has the one of before after that.
///
/// [2: VNV-107] [2: VNV-091]
#[test]
fn a_waypoint_of_the_plan_is_the_same_by_its_name() {
    for on in BOTH {
        let mut crew = Crew::with_the_second(on);
        assert_eq!(crew.told(), (Some(Feet(1_000.0)), 0));
        // The one becomes a three.
        crew.work(&[SmallFms(1), LargeFms(1), SmallFms(2), Enter]);
        assert_eq!(crew.told(), (Some(Feet(3_000.0)), 0));
        crew.work(&[Enter, Enter]);
        assert_eq!(crew.window(), None);
        assert_eq!(crew.flight.goal(), "TWO");
        let planned = [1, 2].map(|place| crew.planned(place));
        assert_eq!(planned, [CrewAltitude::Off, at(3_000.0)]);
        for on in [on, other(on)] {
            crew.on = on;
            crew.work(&[DirectTo]);
            assert_eq!(crew.told(), (Some(Feet(3_000.0)), 0), "{on:?}");
            crew.work(&[Enter, Enter]);
            assert_eq!(crew.window(), None);
            assert_eq!(crew.planned(2), at(3_000.0), "{on:?}");
            assert_eq!(crew.target(), Some(Feet(3_000.0)), "{on:?}");
        }
    }
}

/// [2: VNV-107] [2: VNV-108]
#[test]
fn the_menu_takes_away_the_altitude_of_the_waypoint_that_was_entered() {
    for on in BOTH {
        let mut crew = Crew::with_the_second(on);
        crew.work(&[Menu, Enter]);
        assert_eq!(crew.told(), (None, 0));
        let planned = [1, 2].map(|place| crew.planned(place));
        assert_eq!(planned, [at(3_000.0), CrewAltitude::Off]);
    }
}

/// The window is open while the other display flies on along the plan.
///
/// [2: VNV-108 failure]
#[test]
fn the_menu_does_not_take_the_altitude_of_another_waypoint() {
    for on in BOTH {
        for entered in [None, Some(Feet(4_000.0))] {
            let mut crew = Crew::outside(on);
            crew.work(&[DirectTo]);
            assert_eq!(crew.told(), (Some(Feet(3_000.0)), 0));
            if entered.is_some() {
                crew.work(&[TO_ALTITUDE, SmallFms(1), LargeFms(1), SmallFms(1), Enter]);
            }
            crew.work_on(other(on), &[DirectTo, Menu, SmallFms(1), Enter]);
            assert_eq!(crew.flight.goal(), "ONE");
            // Nothing leads to the waypoint any more but what the crew has entered.
            assert_eq!(crew.told(), (entered, 0));
            crew.work(&[Menu, Enter]);
            assert_eq!(crew.told(), (None, 0));
            assert_eq!(crew.planned(1), at(3_000.0));
            assert_eq!(crew.target(), Some(Feet(3_000.0)));
        }
    }
}

/// The window shows the altitude that the plan has now, and not the one that it had when the window opened.
///
/// [2: VNV-107]
#[test]
fn the_window_follows_the_plan_while_it_is_open() {
    for on in BOTH {
        let mut crew = Crew::far(on);
        crew.work(&[DirectTo, Enter, Enter]);
        crew.work(&[DirectTo]);
        assert_eq!(crew.told(), (Some(Feet(3_000.0)), 0));
        crew.flight.set_altitude(1, at(4_000.0));
        crew.work(&[]);
        assert_eq!(crew.told(), (Some(Feet(4_000.0)), 0));
        crew.work(&[Enter, Enter]);
        assert_eq!(crew.planned(1), at(4_000.0));
    }
}
