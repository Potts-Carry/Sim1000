// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use sim1000::MultiFunctionFace;
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::map::{Layers, Map};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;

use super::*;

/// What stands on the map is drawn, and nothing is asked that nobody here can give.
#[test]
fn a_frame_with_a_map_is_drawn_without_its_ground() {
    let map = Map {
        at: Placed::Measured(Some(LatLon::new(39.0, -95.0))),
        ..Map::default()
    };
    let shown = MultiFunctionDisplay {
        map: Some(map),
        ..MultiFunctionDisplay::default()
    };
    let mut face = MultiFunctionFace::new().unwrap();
    let frame = face.frame(&shown, &Layers::NONE).unwrap();
    assert_eq!(frame.maps().count(), 1);
    let bare = without_ground(&frame);
    assert_eq!(bare.maps().count(), 0);
    for (with, without) in frame.sheets.iter().zip(&bare.sheets) {
        assert_eq!(with.scenes, without.scenes);
    }
    // One without a map is not copied.
    let frame = face.frame(&MultiFunctionDisplay::default(), &Layers::NONE);
    assert!(matches!(without_ground(&frame.unwrap()), Cow::Borrowed(_)));
}
