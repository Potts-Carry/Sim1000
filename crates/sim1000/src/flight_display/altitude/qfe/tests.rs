// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::flight_display::{FlightDisplay, Settings};

use super::*;
use crate::seen::{areas, instrument, texts};

/// [2: PFD-181]
#[test]
fn the_sign_is_green_while_heights_are_shown_and_white_before() {
    for (mode, ground) in [
        (Some(QfeMode::Active), Some(GREEN)),
        (Some(QfeMode::Armed), Some(WHITE)),
        (None, None),
    ] {
        for is_unusual in [false, true] {
            let seen = instrument(
                &FlightDisplay {
                    settings: Settings {
                        qfe: mode,
                        ..Settings::default()
                    },
                    is_unusual,
                    ..FlightDisplay::default()
                },
                3,
            );
            let words = texts(&seen, BLACK).into_iter();
            let word = words.filter(|(word, _)| word == "QFE").count();
            assert_eq!(word, usize::from(mode.is_some()));
            // To the left of the tape, and clear of it.
            let grounds = [GREEN, WHITE].map(|colour| {
                let inside = |corners: &Vec<[f32; 2]>| {
                    corners
                        .iter()
                        .all(|[x, y]| *x < FIELD.x - 25.0 && (130.0..160.0).contains(y))
                };
                areas(&seen, colour).iter().any(inside)
            });
            let wanted = [GREEN, WHITE].map(|colour| ground == Some(colour));
            assert_eq!(grounds, wanted, "{mode:?}");
        }
    }
}
