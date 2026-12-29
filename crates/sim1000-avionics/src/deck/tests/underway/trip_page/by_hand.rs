// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew enters in the manual mode.

use super::*;

impl Planner {
    /// Enters this, sign and figures, in the number at the cursor.
    fn number(&mut self, number: &str) {
        self.work(&[Act::SmallFms(1)]);
        for (place, want) in number.chars().enumerate() {
            if place > 0 {
                self.work(&[Act::LargeFms(1)]);
            }
            for _ in 0..10 {
                let Entry::Number(entry) = self.page().cursor.unwrap().entry else {
                    panic!("{:?}", self.page().cursor);
                };
                assert_eq!(entry.place, place);
                if entry.letters().nth(place) == Some(want) {
                    break;
                }
                self.work(&[Act::SmallFms(1)]);
            }
        }
    }
}

const ALL: [(Field, &str); 8] = [
    (Field::Departure, "0505"),
    (Field::GroundSpeed, "140"),
    (Field::FuelFlow, "100"),
    (Field::Fuel, "053"),
    (Field::Airspeed, "110"),
    (Field::Altitude, "+10000"),
    (Field::Setting, "2992"),
    (Field::Temperature, "-003"),
];

/// [2: TRP-031] [2: TRP-039]
#[test]
fn each_number_that_is_confirmed_counts_at_once_and_the_cursor_goes_on() {
    let mut planner = Planner::new(&[&two_points]);
    planner.flight.activate(1);
    planner.work(&[MANUAL, Act::PushFms, Act::LargeFms(2)]);
    // What the sensors say is nothing here.
    assert_eq!(
        planner.page().inputs,
        crate::trip_page::Inputs {
            departure: None,
            ground_speed: None,
            fuel_flow: None,
            fuel: None,
            airspeed: None,
            altitude: None,
            setting: None,
            temperature: None,
        }
    );
    assert_eq!(planner.fuel(), FuelStats::default());
    for (field, number) in ALL {
        assert_eq!(planner.field(), Some(field));
        planner.number(number);
        let before = planner.page().inputs;
        planner.work(&[Act::Enter]);
        assert_ne!(planner.page().inputs, before, "{field:?}");
    }
    // Behind the last field there is none.
    assert_eq!(planner.field(), Some(Field::Temperature));
    assert_eq!(planner.page().cursor.unwrap().entry, Entry::Nothing);
    let inputs = planner.page().inputs;
    assert_eq!(minutes(planner.page().departure), Some(5 * 60 + 5));
    assert_eq!(
        (inputs.ground_speed, inputs.fuel_flow),
        (Some(140.0), Some(10.0))
    );
    assert_eq!((inputs.fuel, inputs.altitude), (Some(53.0), Some(10_000.0)));
    assert_eq!(planner.fuel().efficiency, Some(14.0));
    assert_eq!(minutes(planner.fuel().endurance), Some(5 * 60 + 18));
    assert!(planner.page().other.airspeed.is_some());
    // In the other mode it is again what the sensors say, and nothing that was entered is lost.
    planner.work(&[AUTOMATIC]);
    near(planner.page().inputs.ground_speed, 120.0, 1e-6);
    assert_eq!(planner.field(), None);
    planner.work(&[MANUAL]);
    assert_eq!(planner.page().inputs, inputs);
}

/// [2: TRP-030]
#[test]
fn in_the_automatic_mode_the_cursor_stays_on_what_the_way_is() {
    let mut planner = Planner::new(&[&two_points]);
    planner.work(&[Act::PushFms, Act::LargeFms(9)]);
    assert_eq!(planner.field(), Some(Field::Legs));
    planner.work(&[BY_WAYPOINTS, Act::LargeFms(9)]);
    assert_eq!(planner.field(), Some(Field::To));
    planner.work(&[Act::PushFms]);
    assert_eq!(planner.field(), None);
}

/// [2: TRP-031 limit]
#[test]
fn what_cannot_be_stays_to_be_corrected() {
    let mut planner = Planner::new(&[]);
    planner.work(&[MANUAL, Act::PushFms, Act::LargeFms(2)]);
    planner.number("2505");
    planner.work(&[Act::Enter]);
    assert_eq!(planner.field(), Some(Field::Departure));
    assert!(
        matches!(planner.page().cursor.unwrap().entry, Entry::Number(entry) if entry.number() == 2_505)
    );
    assert_eq!(planner.page().departure, None);
    // The key that takes back leaves the field as it was.
    planner.work(&[Act::Clear, Act::ClearReleased]);
    assert_eq!(planner.page().cursor.unwrap().entry, Entry::Nothing);
    assert_eq!(planner.display().title, "Trip Planning");
}

/// What is entered and not confirmed goes when another window or page opens, and what was confirmed stays.
///
/// [2: TRP-040]
#[test]
fn what_is_not_confirmed_goes_with_the_page_and_the_rest_stays() {
    let mut planner = Planner::new(&[]);
    planner.work(&[MANUAL, Act::PushFms, Act::LargeFms(3)]);
    planner.number("140");
    planner.work(&[Act::Enter]);
    for leave in [Act::Menu, Act::DirectTo, Act::Procedures] {
        planner.number("100");
        planner.work(&[leave]);
        planner.work(&[Act::Clear, Act::ClearReleased]);
        assert_eq!(
            planner.page().cursor.unwrap().entry,
            Entry::Nothing,
            "{leave:?}"
        );
    }
    planner.number("100");
    planner.work(&[Act::FlightPlan]);
    assert_eq!(planner.display().trip, None);
    planner.work(&[Act::FlightPlan]);
    let page = planner.page();
    assert_eq!((page.cursor, page.mode), (None, Mode::Manual));
    assert_eq!(
        (page.inputs.ground_speed, page.inputs.fuel_flow),
        (Some(140.0), None)
    );
}
