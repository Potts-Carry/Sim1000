// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim_glass::Rgba8;

use super::*;
use crate::colours::{BLACK, CYAN, IDLE};
use crate::procedures::tests::{both, window};
use crate::seen::texts;

/// The six options have the window for themselves, one below the other.
#[test]
fn the_options_stand_in_the_window() {
    let [seen, _] = both(window());
    let of = |colour: Rgba8| texts(&seen, colour);
    let mut places: Vec<_> = [IDLE, BLACK, CYAN].into_iter().flat_map(of).collect();
    places.retain(|(word, _)| word != TITLE);
    assert_eq!(places.len(), 6);
    let ends = [FIELD.y + 23.0, FIELD.y + FIELD.h];
    for pair in places.windows(2) {
        assert!((pair[1].1[1] - pair[0].1[1] - OPTIONS.pitch).abs() < 0.01);
    }
    for (word, [x, y]) in places {
        assert!(y - 11.0 > ends[0] && y + 11.0 < ends[1], "{word}");
        assert!((x - OPTIONS.left).abs() < 0.01, "{word}");
    }
}
