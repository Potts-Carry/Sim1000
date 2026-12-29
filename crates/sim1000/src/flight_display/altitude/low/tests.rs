// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim_glass::Faces;
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::navigation_status::NavigationStatus;

use super::super::selected;
use super::*;
use crate::flight_display::NOSE;
use crate::seen::{areas, instrument, texts};

/// [2: PFD-182]
#[test]
fn the_sign_stands_at_the_right_of_the_roll_scale() {
    for is_low in [false, true] {
        for is_unusual in [false, true] {
            let navigation = NavigationStatus {
                is_low,
                ..NavigationStatus::default()
            };
            let display = FlightDisplay {
                navigation,
                is_unusual,
                ..FlightDisplay::default()
            };
            let seen = instrument(&display, 3);
            let words = texts(&seen, BLACK);
            let there = words.iter().find(|(word, _)| word == "LOW ALT");
            assert_eq!(there.is_some(), is_low);
            let boxes = areas(&seen, AMBER);
            assert_eq!(boxes.len(), usize::from(is_low));
            // Beyond the ends of the marks of the scale, in whatever bank, and clear of the box beside it.
            for [x, y] in boxes.into_iter().flatten() {
                assert!((x - NOSE.x).hypot(y - NOSE.y) > 224.0, "{x} {y}");
                assert!(
                    (600.0..selected::PLACE.x).contains(&x) && (80.0..115.0).contains(&y),
                    "{x} {y}"
                );
            }
        }
    }
}

/// As in the figure: the words take 0.78 of the box.
#[test]
fn the_words_are_as_wide_as_in_the_figure() {
    let faces = Faces::load().unwrap();
    let wide = faces.width(WORDS.face, WORDS.size, "LOW ALT").unwrap();
    assert!((wide - WIDTH).abs() < 8.0, "{wide}");
}
