// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;
use crate::colours::{CYAN, LABEL};
use crate::direct_to::tests::{both, window};
use crate::seen::texts;

/// Places from the upper left corner of the window in 02177-03b#fig-5-39.
#[test]
fn the_window_is_as_in_the_figure() {
    let [seen, _] = both(window());
    let near = |is: f32, to: f32| assert!((is - to).abs() < 2.0, "{is} {to}");
    let of = |colour, word: &str, [x, y]: [f32; 2]| {
        let texts = texts(&seen, colour);
        let found = texts.iter().find(|(it, _)| it == word);
        let (_, at) = found.unwrap_or_else(|| panic!("{word} in {texts:?}"));
        near(at[0] - FIELD.x, x);
        near(at[1] - FIELD.y, y);
    };
    of(CYAN, "LINCOLN NE", [131.0, 36.0]);
    of(CYAN, "LOGAN CO", [9.0, 65.0]);
    of(CYAN, "_____", [44.0, 123.5]);
    of(CYAN, "+0", [244.0, 123.5]);
    of(LABEL, "ALT", [9.0, 125.0]);
    of(LABEL, "Offset", [167.0, 125.0]);
    of(LABEL, "BRG", [9.0, 154.0]);
    of(LABEL, "DIS", [167.0, 154.0]);
    of(LABEL, "CRS", [9.0, 182.0]);
    of(WHITE, "182\u{b0}", [46.0, 152.0]);
    of(WHITE, "Activate?", [57.0, 206.0]);
    of(WHITE, "Hold?", [265.5, 206.0]);
}
