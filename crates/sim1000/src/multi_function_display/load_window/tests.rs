// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;

use super::*;
use crate::multi_function_display::named_box::tests::boxes;
use crate::seen::{Seen, Shape, right, texts};

fn seen(kind: Kind, khz: u32, highlighted: usize) -> Vec<Seen> {
    let display = MultiFunctionDisplay {
        load: Some(LoadWindow {
            kind,
            khz,
            highlighted,
        }),
        ..MultiFunctionDisplay::default()
    };
    right(&display).pop().unwrap()
}

/// Places in units from the upper left corner of the window.
///
/// [2: CNS-066]
#[test]
fn the_window_is_as_in_the_figure() {
    let seen = seen(Kind::Com, 119_350, 1);
    let of = |colour, word: &str, [x, y]: [f32; 2]| {
        let texts = texts(&seen, colour);
        let found = texts.iter().find(|(it, _)| it == word);
        let (_, at) = found.unwrap_or_else(|| panic!("{word} in {texts:?}"));
        let far = [at[0] - FIELD.x - x, at[1] - FIELD.y - y];
        assert!(far.iter().all(|far| far.abs() < 1.5), "{word} {far:?}");
    };
    of(WHITE, "Load Frequency", [185.0, 21.5]);
    of(WHITE, "Options", [41.5, 46.0]);
    of(WHITE, "XFER 119.35 to COM1 Active", [28.0, 69.5]);
    of(BLACK, "Load 119.35 to COM1 Standby", [28.0, 99.5]);
    of(WHITE, "XFER 119.35 to COM2 Active", [28.0, 129.5]);
    of(WHITE, "Load 119.35 to COM2 Standby", [28.0, 159.5]);
    of(WHITE, "return to base page", [185.0, 245.5]);
    let list: Vec<_> = boxes(&seen).collect();
    assert_eq!(list.len(), 1, "{list:?}");
}

#[test]
fn a_frequency_to_navigate_by_goes_to_the_nav_radios() {
    let words = texts(&seen(Kind::Nav, 117_800, 3), WHITE);
    let has = |word: &str| words.iter().any(|(it, _)| it == word);
    assert!(has("XFER 117.80 to NAV1 Active") && has("Load 117.80 to NAV1 Standby"));
    let lit = texts(&seen(Kind::Nav, 117_800, 3), BLACK);
    assert_eq!(lit[0].0, "Load 117.80 to NAV2 Standby");
}

/// The third figure of a channel between those of 25 kHz stays.
#[test]
fn a_zero_at_the_end_is_left_out() {
    for (khz, is) in [
        (119_350, "119.35"),
        (117_800, "117.80"),
        (123_000, "123.00"),
        (118_005, "118.005"),
        (121_225, "121.225"),
    ] {
        assert_eq!(megahertz(khz), is);
    }
}

/// The figure has a frequency of two decimals. That of a channel between those has three, and its letters are as
/// dark as the ground of the window beside the highlight.
#[test]
fn the_highlight_is_below_all_of_its_words() {
    // From the figure, whose bar is 298 units wide.
    let mut least = 293.0;
    for khz in [119_350, 121_825] {
        let seen = seen(Kind::Com, khz, 1);
        let ground = seen.iter().find_map(|seen| match &seen.shape {
            Shape::Area(corners) if seen.colour == CYAN => Some(corners.clone()),
            _ => None,
        });
        let ground = ground.unwrap();
        let ends = ground.iter().map(|corner| corner[0]);
        let right = ends.fold(f32::MIN, f32::max);
        let wide = right - (LEFT - AROUND);
        assert!(wide > least && wide <= ROOM + 2.0 * AROUND, "{wide}");
        least = wide + 3.0;
        assert!(right < LIST.x + LIST.w, "{right}");
    }
}
