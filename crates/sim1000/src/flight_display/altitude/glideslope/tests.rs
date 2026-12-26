// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::Reading;
use sim1000_avionics::flight_display::FlightDisplay;

use super::*;
use crate::seen::{At, Seen, Shape, areas, instrument, is, texts};

fn told(glideslope: Option<Glideslope>) -> Vec<Seen> {
    let display = FlightDisplay {
        altitude: is(3_100.0),
        glideslope,
        ..FlightDisplay::default()
    };
    instrument(&display, 3)
}

/// The middle of the diamond.
fn diamond(seen: &[Seen]) -> Option<At> {
    let all = areas(seen, GREEN);
    let [corners] = &all[..] else { return None };
    let sum = |axis: usize| corners.iter().map(|corner| corner[axis]).sum::<f32>() / 4.0;
    Some([sum(0), sum(1)])
}

/// [2: PFD-060 normal] [2: PFD-245 limit]
#[test]
fn the_diamond_stands_at_the_height_of_the_glideslope() {
    for (above, y) in [
        (0.0, 285.0),
        (1.0, 198.5),
        (-0.5, 328.25),
        (1.09, 190.715),
        (7.0, 190.0),
        (-1e300, 380.0),
    ] {
        let seen = told(Some(Glideslope::Above(above)));
        let [x, at] = diamond(&seen).unwrap();
        assert!((x - 691.6).abs() < 0.05 && (at - y).abs() < 0.05, "{at}");
        let dots = seen.iter().filter_map(|one| match one.shape {
            Shape::Arc([_, y], radius, _) if (radius - DOT).abs() < 1e-3 => Some(y),
            _ => None,
        });
        let dots: Vec<_> = dots.collect();
        assert_eq!(dots.len(), 4);
        for wanted in [198.5, 241.7, 328.3, 371.5] {
            assert!(dots.iter().any(|dot| (dot - wanted).abs() < 0.05));
        }
        assert_eq!(texts(&seen, GREEN)[0].0, "G");
    }
}

/// [2: PFD-061]
#[test]
fn words_stand_in_the_place_of_the_diamond() {
    let words = |seen: &[Seen]| {
        let all = texts(seen, WHITE).into_iter();
        let mut words: Vec<_> = all
            .filter(|(text, _)| ["NO", "GS"].contains(&text.as_str()))
            .collect();
        words.sort_by(|(_, [_, a]), (_, [_, b])| a.total_cmp(b));
        words.into_iter().map(|(text, _)| text).collect::<Vec<_>>()
    };
    let seen = told(Some(Glideslope::Missing));
    assert_eq!(diamond(&seen), None);
    assert_eq!(words(&seen), ["NO", "GS"], "from above");
    assert_eq!(texts(&seen, GREEN)[0].0, "G");
    assert!(words(&told(Some(Glideslope::Above(0.0)))).is_empty());
}

/// [2: PFD-060]
#[test]
fn the_scale_comes_and_goes_and_does_not_need_an_altitude() {
    let is_there = |seen: &[Seen]| texts(seen, GREEN).iter().any(|(text, _)| text == "G");
    assert!(!is_there(&told(None)));
    let display = FlightDisplay {
        altitude: Reading::no_data(),
        glideslope: Some(Glideslope::Above(0.0)),
        ..FlightDisplay::default()
    };
    let seen = instrument(&display, 3);
    assert!(is_there(&seen) && diamond(&seen).is_some());
}
