// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::legs::Side;
use avionics_base::memory::Ident;
use avionics_base::readings::Bearing;
use sim_glass::Rgba8;
use sim1000_avionics::arrival::Arrival;
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::navigation_status::Ahead;
use sim1000_avionics::turn_ahead::{Announced, Follows};

use super::*;
use crate::colours::AMBER;
use crate::seen::{Seen, Shape, areas, instrument, texts};

/// What the box shows.
fn told(navigation: NavigationStatus) -> Vec<Seen> {
    let display = FlightDisplay {
        navigation,
        ..FlightDisplay::default()
    };
    instrument(&display, 7)
}

fn name(text: &str) -> Ident {
    Ident::new(text).unwrap()
}

/// The words of this colour, in the order in which they are drawn.
fn shown(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let all = texts(seen, colour).into_iter();
    all.map(|(word, _)| word).collect()
}

fn ahead(distance_nm: f64, bearing: f64) -> Ahead {
    Ahead {
        distance_nm: Some(distance_nm),
        bearing: Some(Bearing(bearing)),
    }
}

fn at(distance_nm: f64, bearing: f64) -> NavigationStatus {
    NavigationStatus {
        ahead: Placed::Measured(ahead(distance_nm, bearing)),
        ..NavigationStatus::default()
    }
}

/// The way to the waypoint stays beside it.
///
/// [2: FPL-167, FPL-168] [2: FPL-229]
#[test]
fn the_arrival_stands_in_the_place_of_the_leg() {
    for (arrival, words) in [
        (Arrival::Reached, "Arrival at waypoint"),
        (Arrival::Near, "Arriving at waypoint"),
    ] {
        let seen = told(NavigationStatus {
            leg: Some(Leg::Between(name("TIFTO"), name("TOP"))),
            arrival: Some(arrival),
            ..at(1.0, 90.0)
        });
        let all = texts(&seen, WHITE);
        assert_eq!(all, [(words.to_owned(), [LEG_X, Y])]);
        assert_eq!(shown(&seen, MAGENTA), ["1.0", "NM", "090\u{b0}"]);
        assert!(areas(&seen, MAGENTA).is_empty());
    }
}

/// [2: MAP-023] [2: ADD-296, ADD-297] [2: MAP-244]
#[test]
fn what_follows_stands_in_the_place_of_the_leg_and_of_the_arrival() {
    let (left, right) = (Follows::Turn(Side::Left), Follows::Turn(Side::Right));
    for (follows, seconds, words) in [
        (right, Some(8), "Turn right to 021\u{b0} in 8 seconds"),
        (left, Some(10), "Turn left to 021\u{b0} in 10 seconds"),
        (right, None, "Turn right to 021\u{b0} now"),
        (Follows::Course, Some(3), "Next DTK 021\u{b0} in 3 seconds"),
        (Follows::Course, None, "Next DTK to 021\u{b0} now"),
        (Follows::Heading, Some(3), "Next HDG 021\u{b0} in 3 seconds"),
        (Follows::Heading, None, "Next HDG to 021\u{b0} now"),
    ] {
        let mut announced = Announced {
            follows,
            degrees: 21,
            seconds,
            is_dark: false,
        };
        let shows = |announced| {
            told(NavigationStatus {
                leg: Some(Leg::Between(name("TIFTO"), name("TOP"))),
                arrival: Some(Arrival::Reached),
                announced: Some(announced),
                ..at(1.0, 90.0)
            })
        };
        let seen = shows(announced);
        assert_eq!(texts(&seen, WHITE), [(words.to_owned(), [LEG_X, Y])]);
        assert_eq!(shown(&seen, MAGENTA), ["1.0", "NM", "090\u{b0}"]);
        // In the dark half nothing takes its place.
        announced.is_dark = true;
        let seen = shows(announced);
        assert!(texts(&seen, WHITE).is_empty());
        assert_eq!(shown(&seen, MAGENTA).len(), 3);
    }
}

/// [2: MAP-022, MAP-025]
#[test]
fn a_leg_has_an_arrow_between_its_waypoints() {
    let seen = told(NavigationStatus {
        leg: Some(Leg::Between(name("TIFTO"), name("TOP"))),
        ..NavigationStatus::default()
    });
    let words = texts(&seen, MAGENTA);
    let [(from, a), (to, b), ..] = &words[..] else {
        panic!("{words:?}");
    };
    assert_eq!((from.as_str(), to.as_str()), ("TIFTO", "TOP"));
    let arrows = areas(&seen, MAGENTA);
    let [arrow] = &arrows[..] else {
        panic!("{arrows:?}");
    };
    // The tip is the point farthest to the right, and the arrow stands between the words.
    let tip = arrow.iter().map(|[x, _]| *x).fold(f32::MIN, f32::max);
    let foot = arrow.iter().map(|[x, _]| *x).fold(f32::MAX, f32::min);
    assert!((tip - foot - 24.7).abs() < 0.1);
    assert!(a[0] < foot && tip < b[0]);
    assert!(b[0] - tip - 8.0 < 0.1);
}

/// [2: MAP-022, MAP-026]
#[test]
fn a_direct_to_has_its_symbol_before_the_waypoint() {
    let seen = told(NavigationStatus {
        leg: Some(Leg::Direct(name("KLUA"))),
        ..NavigationStatus::default()
    });
    assert_eq!(shown(&seen, MAGENTA)[..2], ["D", "KLUA"]);
    assert_eq!(areas(&seen, MAGENTA).len(), 1);
}

/// [2: PFD-158]
#[test]
fn a_selected_course_stands_before_the_arrow_to_its_waypoint() {
    let seen = told(NavigationStatus {
        leg: Some(Leg::Selected(31, name("KLUA"))),
        ..NavigationStatus::default()
    });
    assert_eq!(shown(&seen, MAGENTA)[..2], ["obs 031\u{b0}", "KLUA"]);
    assert_eq!(areas(&seen, MAGENTA).len(), 1);
}

/// [2: MAP-024]
#[test]
fn distance_and_bearing_stand_beside_their_names() {
    let seen = told(at(60.34, 198.7));
    assert_eq!(shown(&seen, LABEL), ["DIS", "BRG"]);
    assert_eq!(shown(&seen, MAGENTA), ["60.3", "NM", "199\u{b0}"]);
    assert_eq!(shown(&told(at(5.5, 0.2)), MAGENTA)[2], "360\u{b0}");
}

/// [2: PFD-238]
#[test]
fn a_figure_that_is_not_known_has_lines_in_its_place() {
    let none = ["__._", "NM", "___\u{b0}"];
    let seen = told(NavigationStatus::default());
    assert_eq!(shown(&seen, MAGENTA), none);
    assert!(areas(&seen, MAGENTA).is_empty());
    for bad in [f64::NAN, f64::INFINITY, -0.1, 9_999.5] {
        assert_eq!(shown(&told(at(bad, f64::NAN)), MAGENTA), none, "{bad}");
    }
    for (distance, text) in [
        (0.0, "0.0"),
        (99.94, "99.9"),
        (99.96, "100"),
        (9_999.4, "9999"),
    ] {
        assert_eq!(shown(&told(at(distance, 90.0)), MAGENTA)[0], text);
    }
}

#[test]
fn what_is_reckoned_is_amber_and_the_leg_is_not() {
    let seen = told(NavigationStatus {
        leg: Some(Leg::Direct(name("TOP"))),
        ahead: Placed::Reckoned(ahead(22.9, 148.0)),
        ..NavigationStatus::default()
    });
    assert_eq!(shown(&seen, AMBER), ["22.9", "NM", "148\u{b0}"]);
    assert_eq!(shown(&seen, MAGENTA), ["D", "TOP"]);
}

#[test]
fn long_names_stay_in_their_field() {
    let long = name("WWWWWWWWWWWWWWWW");
    for leg in [Leg::Direct(long), Leg::Between(long, long)] {
        let seen = told(NavigationStatus {
            leg: Some(leg),
            ..NavigationStatus::default()
        });
        let words = texts(&seen, MAGENTA);
        let [first, ..] = &words[..] else {
            panic!("{leg:?}");
        };
        assert!(first.1[0] > FIELD.x, "{leg:?} {first:?}");
        assert!(first.1[0] < LEG_X);
    }
}

#[test]
fn long_names_are_as_much_smaller_as_they_are_too_long() {
    /// The size of the letters of both names and the room that the first takes.
    fn measured(name_of_both: &str) -> [f32; 2] {
        let both = name(name_of_both);
        let seen = told(NavigationStatus {
            leg: Some(Leg::Between(both, both)),
            ..NavigationStatus::default()
        });
        let all = seen.iter().filter(|one| one.colour == MAGENTA);
        let letters = all.filter_map(|one| match &one.shape {
            Shape::Text(word, at, size, _) if word == name_of_both => Some((at[0], *size)),
            _ => None,
        });
        let letters: Vec<_> = letters.collect();
        let [(left, size), (right, other)] = letters[..] else {
            panic!("{letters:?}");
        };
        assert_eq!(size, other);
        [size, right - left - ARROW - 2.0 * GAP]
    }
    let [size, two] = measured("WW");
    assert_eq!(size, WAYPOINT.size);
    let [small, sixteen] = measured("WWWWWWWWWWWWWWWW");
    assert!(small < size);
    assert!((2.0 * sixteen + ARROW + 2.0 * GAP - LEG).abs() < 0.1);
    assert!((sixteen - 8.0 * two * small / size).abs() < 0.1);
}

/// Its leg stays, and distance and bearing give way.
///
/// [2: PFD-078]
#[test]
fn that_the_descent_begins_stands_in_the_place_of_distance_and_bearing() {
    let shows = |begins_descent| {
        told(NavigationStatus {
            leg: Some(Leg::Direct(name("KLUA"))),
            begins_descent,
            ..at(1.0, 90.0)
        })
    };
    let seen = shows(true);
    let [(words, [x, _])] = &texts(&seen, BLACK)[..] else {
        panic!("one line of words");
    };
    assert_eq!(words, "TOD within 1 minute");
    assert_eq!(shown(&seen, MAGENTA), ["D", "KLUA"]);
    let [corners] = &areas(&seen, WHITE)[..] else {
        panic!("one box");
    };
    let lies = |x: f32| corners.iter().any(|[at, _]| (at - x).abs() < 0.05);
    assert!(lies(547.6) && lies(757.6) && (x - 652.6).abs() < 0.05);
    let seen = shows(false);
    assert_eq!(
        shown(&seen, MAGENTA),
        ["D", "KLUA", "1.0", "NM", "090\u{b0}"]
    );
    assert!(texts(&seen, BLACK).is_empty());
}
