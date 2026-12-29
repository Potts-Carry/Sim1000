// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::memory::Name;

use super::*;
use crate::colours::{BLACK, CYAN, IDLE};
use crate::multi_function_display::named_box::tests::boxes;
use crate::procedures::tests::{both, window};
use crate::seen::{Shape, texts};

/// The window has 184.5 pixels in 02177-03b#fig-5-74, and 293 units on the display.
const SCALE: f32 = 293.0 / 184.5;

/// Places in pixels from the upper left corner of the window in the figure.
///
/// [2: PRC-017]
#[test]
fn the_window_is_as_in_the_figure() {
    let [_, seen] = both(window());
    let near = |is: f32, to: f32| assert!((is - to * SCALE).abs() < 2.0, "{is} {}", to * SCALE);
    let of = |colour, word: &str, [x, y]: [f32; 2]| {
        let texts = texts(&seen, colour);
        let found = texts.iter().find(|(it, _)| it == word);
        let (_, at) = found.unwrap_or_else(|| panic!("{word} in {texts:?}"));
        near(at[0] - WINDOW.x, x);
        near(at[1] - WINDOW.y, y);
    };
    of(WHITE, TITLE, [92.2, 11.8]);
    of(IDLE, "Activate Vector-to-Final", [13.0, 37.5]);
    of(BLACK, "Select Approach", [13.0, 86.0]);
    of(CYAN, "Select Departure", [13.0, 118.5]);
    of(WHITE, "Loaded", [20.7, 142.5]);
    of(LABEL, "Approach:", [13.0, 155.5]);
    of(WHITE, NOTHING, [13.0, 171.7]);
    of(LABEL, "Arrival:", [13.0, 188.2]);
    of(WHITE, "KBBB-FAR.INTO3.ALL", [13.0, 203.7]);
    of(LABEL, "Departure:", [13.0, 220.2]);
    of(WHITE, "KAAA-RW01.AWAY4.AWAYS", [13.0, 235.5]);
    let foot = (WINDOW.h - 367.0 * SCALE) / SCALE;
    of(WHITE, "Press the \"PROC\" key to", [92.2, 335.5 + foot]);
    of(WHITE, "view the previous page", [92.2, 347.2 + foot]);
    let boxes: Vec<_> = boxes(&seen).collect();
    let measured = [[25.0, 128.7], [142.5, 246.0]];
    assert_eq!(boxes.len(), measured.len());
    for ([_, top, _, end], [from, to]) in boxes.iter().zip(measured) {
        near(top - WINDOW.y, from);
        near(end - WINDOW.y, to);
    }
}

/// A name that is too long for the window has smaller letters, which reach to the edge of its room.
#[test]
fn each_name_stays_in_its_box() {
    let high = |title: &str| {
        let mut window = window();
        for loaded in window.loaded.iter_mut().flatten() {
            loaded.title = Name::new(title).unwrap();
        }
        let [_, seen] = both(window);
        let mut names = seen.iter().filter_map(|seen| match &seen.shape {
            Shape::Text(word, _, high, _) if word.contains(title) => Some(*high),
            _ => None,
        });
        names.next().unwrap()
    };
    let (short, long) = (high("INTO3"), high("AS LONG AS A TITLE CAN BE"));
    assert!(long < 0.8 * short, "{long} {short}");
}
