// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Bearing, Knots};
use sim1000_avionics::data_bar::{Datum, Item, Says};
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::flight_display::{FlightDisplay, Window};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::navigation_source::Course;
use sim1000_avionics::navigation_status::Ahead;
use sim1000_avionics::plan_list::{PlanList, Stands};
use sim1000_avionics::stored_plans::PlanName;
use sim1000_avionics::wind_box::{Form, Wind, WindBox};

use super::*;
use crate::direct_to::tests::{both_from, window};
use crate::flight_display::flight_plan::tests::point;
use crate::seen::{Seen, Shape, attitude, is, right, seen};

/// Every direction in figures, and whether the letter of true north stands behind it.
fn directions(seen: &[Seen]) -> Vec<(String, bool)> {
    let words = seen.iter().filter_map(|one| match &one.shape {
        Shape::Text(word, ..) => Some(word.as_str()),
        _ => None,
    });
    let words: Vec<_> = words.collect();
    let mut found = Vec::new();
    for (place, word) in words.iter().enumerate() {
        let figures = word.strip_suffix('\u{b0}').map(|figures| match figures {
            "" => words[place - 1],
            figures => figures,
        });
        if let Some(figures) = figures.filter(|figures| figures.len() == 3) {
            let has_letter = words.get(place + 1) == Some(&"T");
            found.push((figures.to_owned(), has_letter));
        }
    }
    found
}

/// How many letters of true north there are.
fn letters(seen: &[Seen]) -> usize {
    let is_one = |one: &&Seen| matches!(&one.shape, Shape::Text(word, ..) if word == "T");
    seen.iter().filter(is_one).count()
}

fn list<const LINES: usize>() -> PlanList<LINES> {
    let mut lines = [None; LINES];
    lines[0] = point("ONE", Stands::Active, Some(61), Some(2.9));
    lines[1] = point("TWO", Stands::Ahead, None, None);
    PlanList {
        name: PlanName::default(),
        lines,
        procedures: [None; 3],
        above: 0,
        all: 2,
        active: None,
        on_name: None,
        cursor: None,
        window: None,
        menu: None,
    }
}

fn flight(north: North) -> FlightDisplay {
    let mut display = FlightDisplay {
        heading: is(250.2),
        selected_heading: Some(251),
        course: Placed::Measured(Course {
            degrees: Some(132),
            ..Course::default()
        }),
        window: Some(Window::Plan(list())),
        ..attitude(0.0, 0.0, 0.0)
    };
    display.navigation.ahead = Placed::Measured(Ahead {
        distance_nm: Some(1.0),
        bearing: Some(Bearing(44.0)),
    });
    let wind = Wind {
        from: Bearing(12.0),
        speed: Knots(20.0),
        ahead: Knots(10.0),
        right: Knots(17.0),
    };
    display.outside.wind = Some(WindBox {
        form: Form::Whole,
        wind: Some(Placed::Measured(wind)),
    });
    display.units.north = north;
    display
}

/// [2: PFD-100]
#[test]
fn from_true_north_every_direction_of_the_flight_display_has_its_letter() {
    for (north, has_letter) in [(North::Magnetic, false), (North::True, true)] {
        let seen = seen(&flight(north));
        let mut found = directions(&seen);
        assert_eq!(letters(&seen), if has_letter { found.len() } else { 0 });
        found.sort();
        let all = ["012", "044", "061", "132", "250", "251", "___"];
        let all = all.map(|figures| (figures.to_owned(), has_letter));
        assert_eq!(found, all, "{north:?}");
    }
}

#[test]
fn a_selected_heading_that_is_not_known_has_lines_and_no_bug() {
    let mut display = flight(North::True);
    display.selected_heading = None;
    let lost = seen(&display);
    let found = directions(&lost);
    assert!(!found.contains(&("251".to_owned(), true)), "{found:?}");
    let count = |found: &[(String, bool)]| found.iter().filter(|(it, _)| it == "___").count();
    assert_eq!(count(&found), 2);
    let bugs = |seen: &[Seen]| crate::seen::areas(seen, crate::colours::CYAN).len();
    assert_eq!(bugs(&seen(&flight(North::True))) - bugs(&lost), 2);
}

#[test]
fn the_multi_function_display_has_the_same_letter() {
    for (north, has_letter) in [(North::Magnetic, false), (North::True, true)] {
        let mut display = MultiFunctionDisplay {
            data: [
                (Item::GroundSpeed, Says::Speed(Some(100.0))),
                (Item::DesiredTrack, Says::Direction(Some(70))),
                (Item::Track, Says::Direction(Some(80))),
                (Item::TimeEnroute, Says::Time(None)),
            ]
            .map(|(item, says)| Placed::Measured(Datum { item, says })),
            plan: Some(list()),
            ..MultiFunctionDisplay::default()
        };
        display.units.north = north;
        let seen: Vec<_> = right(&display).concat();
        let all = ["070", "080", "061", "___"].map(|it| (it.to_owned(), has_letter));
        assert_eq!(directions(&seen), all, "{north:?}");
        assert_eq!(letters(&seen), if has_letter { all.len() } else { 0 });
    }
}

/// [2: PFD-100]
#[test]
fn the_window_for_a_direct_course_has_it_too() {
    for (north, has_letter) in [(North::Magnetic, false), (North::True, true)] {
        for seen in both_from(window(), north) {
            let bearing = ("182".to_owned(), has_letter);
            assert!(directions(&seen).contains(&bearing), "{north:?}");
            // The figures of the course stand one by one.
            let words = seen.iter().filter_map(|one| match &one.shape {
                Shape::Text(word, ..) => Some(word.as_str()),
                _ => None,
            });
            let words: String = words.collect();
            assert_eq!(words.contains("177\u{b0}T"), has_letter, "{words}");
        }
    }
}
