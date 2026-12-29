// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::flight_display::{FlightDisplay, Heard};

use super::*;
use crate::seen::{Seen, areas, instrument, texts};

/// What is seen of the marker without an altitude, which it does not need.
fn told(marker: Option<Marker>) -> Vec<Seen> {
    let display = FlightDisplay {
        heard: Heard {
            marker,
            ..Heard::default()
        },
        ..FlightDisplay::default()
    };
    instrument(&display, 3)
}

/// [2: PFD-185, PFD-186, PFD-187]
#[test]
fn each_beacon_has_its_letter_and_its_colour() {
    let in_place = |seen: &[Seen], colour| {
        let all = areas(seen, colour).into_iter();
        let inside = |[x, y]: &[f32; 2]| (674.0..702.0).contains(x) && (125.0..147.5).contains(y);
        all.filter(|corners| corners.iter().all(inside)).count()
    };
    let colours = [CYAN, AMBER, WHITE];
    for (marker, letter, one) in [
        (Marker::Outer, "O", CYAN),
        (Marker::Middle, "M", AMBER),
        (Marker::Inner, "I", WHITE),
    ] {
        let seen = told(Some(marker));
        let words = texts(&seen, BLACK);
        assert!(words.iter().any(|(text, _)| text == letter), "{marker:?}");
        for colour in colours {
            let wanted = usize::from(colour == one);
            assert_eq!(in_place(&seen, colour), wanted, "{marker:?}");
        }
    }
    let seen = told(None);
    assert!(colours.iter().all(|colour| in_place(&seen, *colour) == 0));
}
