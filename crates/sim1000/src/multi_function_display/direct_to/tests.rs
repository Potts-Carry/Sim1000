// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;
use crate::colours::LABEL;
use crate::direct_to::tests::{both, window};
use crate::multi_function_display::named_box::tests::boxes;
use crate::seen::texts;

/// The window has 189 pixels in 02177-03b#fig-5-38, whose edges count, and 293 units on the display.
const SCALE: f32 = 293.0 / 189.0;

/// Places in pixels from the upper left corner of the window in the figure.
#[test]
fn the_window_is_as_in_the_figure() {
    let [_, seen] = both(window());
    let near = |is: f32, to: f32| assert!((is - to * SCALE).abs() < 3.0, "{is} {}", to * SCALE);
    let of = |colour, word: &str, [x, y]: [f32; 2]| {
        let texts = texts(&seen, colour);
        let found = texts.iter().find(|(it, _)| it == word);
        let (_, at) = found.unwrap_or_else(|| panic!("{word} in {texts:?}"));
        near(at[0] - WINDOW.x, x);
        near(at[1] - WINDOW.y, y);
    };
    of(WHITE, TITLE, [94.5, 13.0]);
    of(WHITE, "NE", [93.5, 46.0]);
    of(CYAN, "LOGAN CO", [15.5, 65.5]);
    of(CYAN, "LINCOLN NE", [15.5, 84.5]);
    of(CYAN, "_____", [15.5, 130.0]);
    of(LABEL, "BRG", [15.5, 327.5]);
    of(LABEL, "DIS", [85.5, 327.5]);
    of(WHITE, "Activate?", [43.0, 410.0]);
    of(WHITE, "Hold?", [155.0, 410.0]);
    let measured = [
        [30.0, 96.0],
        [112.5, 140.5],
        [156.0, 296.5],
        [312.5, 341.0],
        [356.0, 384.0],
    ];
    let mut boxes: Vec<_> = boxes(&seen).collect();
    // The buttons have the same ground, and none is so wide.
    boxes.retain(|[left, _, right, _]| right - left > 100.0);
    for ([_, top, _, foot], [from, to]) in boxes.iter().zip(measured) {
        near(top - WINDOW.y, from);
        near(foot - WINDOW.y, to);
    }
    assert_eq!(boxes.len(), measured.len());
}

#[test]
fn the_map_box_draws_the_embedded_mini_map() {
    let [_, seen] = both(window());
    let map_box = BOXES[2].1;
    let badge = texts(&seen, CYAN);
    let ten_nm = badge.iter().find(|(word, _)| word == "10NM");
    let (_, at) = ten_nm.expect("expected 10NM mini-map range badge");
    assert!(map_box.contains(pt(at[0], at[1])), "{at:?} in {map_box:?}");
    let ident_plates = texts(&seen, WHITE);
    let plate = ident_plates.iter().find(|(word, at)| {
        word.as_str() == window().found.unwrap().waypoint.ident.as_str()
            && map_box.contains(pt(at[0], at[1]))
    });
    assert!(plate.is_some(), "expected waypoint pin ident in Map box");
}
