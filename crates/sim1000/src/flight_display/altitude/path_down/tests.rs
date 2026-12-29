// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::altitude_entry::CrossingAltitude;
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::glideslope::Glideslope;
use sim1000_avionics::navigation_status::NavigationStatus;
use sim1000_avionics::vertical_navigation::{Line, VerticalPath};

use crate::colours::{GREEN, MAGENTA};
use crate::seen::{At, Seen, areas, instrument, texts};

/// A display with a path so far above the aircraft.
fn with_path(above: f64) -> FlightDisplay {
    FlightDisplay {
        navigation: NavigationStatus {
            way_down: Some(VerticalPath {
                target: CrossingAltitude::Feet(3_000.0),
                line: Some(Line {
                    above,
                    required_fpm: None,
                }),
            }),
            ..NavigationStatus::default()
        },
        ..FlightDisplay::default()
    }
}

fn told(display: &FlightDisplay) -> Vec<Seen> {
    instrument(display, 3)
}

/// The arms of the mark.
fn arms(seen: &[Seen]) -> Vec<Vec<At>> {
    areas(seen, MAGENTA)
}

fn has(seen: &[Seen], letter: &str) -> bool {
    let all = [GREEN, MAGENTA].map(|colour| texts(seen, colour));
    all.iter().flatten().any(|(text, _)| text == letter)
}

/// [2: PFD-059] [2: PFD-297 limit]
#[test]
fn the_tip_of_the_mark_stands_at_the_height_of_the_path() {
    for (above, y) in [
        (0.0, 285.0),
        (1.0, 198.5),
        (-0.5, 328.25),
        (7.0, 190.0),
        (-1e300, 380.0),
    ] {
        let seen = told(&with_path(above));
        assert!(has(&seen, "V") && !has(&seen, "G"));
        let [upper, lower] = &arms(&seen)[..] else {
            panic!("{above}");
        };
        for arm in [upper, lower] {
            let tip = arm[0];
            assert!((tip[0] - 678.2).abs() < 0.05 && (tip[1] - y).abs() < 0.05);
            // It is open to the right.
            assert!(arm[1..].iter().all(|[x, _]| *x > tip[0]));
        }
        assert!(upper[1][1] < y && lower[1][1] > y);
    }
}

/// Without a line, with a glideslope and at an unusual attitude there is no path on the scale.
///
/// [2: PFD-059 invalid] [2: PFD-225]
#[test]
fn the_mark_goes_with_the_line_and_gives_way_to_a_glideslope() {
    let mut display = with_path(0.0);
    if let Some(path) = &mut display.navigation.way_down {
        path.line = None;
    }
    assert!(!has(&told(&display), "V"));
    let slope = FlightDisplay {
        glideslope: Some(Glideslope::Above(0.0)),
        ..with_path(0.0)
    };
    let seen = told(&slope);
    assert!(has(&seen, "G") && !has(&seen, "V") && arms(&seen).is_empty());
    let unusual = FlightDisplay {
        is_unusual: true,
        ..with_path(0.0)
    };
    assert!(!has(&told(&unusual), "V"));
}
