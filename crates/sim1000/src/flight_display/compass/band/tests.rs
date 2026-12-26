// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::Reading;
use sim1000_avionics::flight_display::FlightDisplay;

use super::*;
use crate::seen::{At, areas, instrument, is};

/// Whether a place lies in a convex area.
fn holds(corners: &[At], [x, y]: At) -> bool {
    let next = corners.iter().cycle().skip(1);
    let sides: Vec<f32> = corners
        .iter()
        .zip(next)
        .map(|(a, b)| (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]))
        .collect();
    sides.iter().all(|side| *side >= 0.0) || sides.iter().all(|side| *side <= 0.0)
}

/// [2: PFD-246]
#[test]
fn the_band_reaches_from_edge_to_edge_and_leaves_the_card_free() {
    for heading in [is(40.0), Reading::no_data()] {
        let display = FlightDisplay {
            heading,
            ..FlightDisplay::default()
        };
        let band = areas(&instrument(&display, 5), BAR_TOP);
        let covered = |at: At| band.iter().any(|corners| holds(corners, at));
        for x in [1.0, 200.0, 330.0, 700.0, 1_023.0] {
            assert!(!covered([x, 682.0]), "{x}");
            for y in [683.0, 700.0, 738.5] {
                assert!(covered([x, y]), "{x} {y}");
            }
            assert!(!covered([x, 739.5]), "{x}");
        }
        for degrees in (0..=44).chain(316..360).step_by(4) {
            let (sin, cos) = (degrees as f32).to_radians().sin_cos();
            let at = |radius: f32| [460.0 + radius * sin, 581.0 + radius * cos];
            assert!(!covered(at(141.8)), "{degrees}");
            assert!(covered(at(143.5)), "{degrees}");
        }
    }
}
