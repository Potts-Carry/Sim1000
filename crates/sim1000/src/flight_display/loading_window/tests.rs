// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::procedure_loading::Cursor;

use crate::procedure_loading::tests::{
    approach, both, by_radio, departure, has, listing, lit, written,
};
use crate::seen::Shape;

/// Of the legs it has the number. An approach has two buttons there too.
///
/// [2: PRC-108]
#[test]
fn the_window_has_the_boxes_as_lines() {
    let [seen, _] = both(departure());
    has(&seen, &["Departure Loading", "Runway", "Transition"]);
    has(&seen, &["Sequence", "4 legs"]);
    let all = written(&seen);
    assert!(
        !all.iter()
            .any(|(word, _)| word == "Activate?" || word == "MANSEQ")
    );
    let [seen, _] = both(approach());
    has(
        &seen,
        &["Approach Loading", "Minimums", "Load?", "Activate?"],
    );
    let [seen, _] = both(by_radio());
    has(&seen, &["TEMP COMP", "-15", "6390"]);
}

/// They stand over the window while the cursor is on their line, and one of them is highlighted.
///
/// [2: PRC-108 limit]
#[test]
fn the_legs_open_over_the_window() {
    let mut page = departure();
    page.cursor = Cursor::Sequence;
    page.sequence.selected = 2;
    let [seen, _] = both(page);
    has(&seen, &["2000", "FT", "AWAYS", "4 legs"]);
    let lit = lit(&seen);
    assert!(lit.contains("4 legs") && lit.contains("MANSEQ"), "{lit}");
    assert!(!lit.contains("2000"), "{lit}");
    // Of more there are only those in sight.
    let mut page = approach();
    page.cursor = Cursor::Sequence;
    let [seen, _] = both(page);
    has(&seen, &["TURNS", " faf", " map", "6 legs"]);
    assert!(!written(&seen).iter().any(|(word, _)| word == "HOLDS"));
}

/// The longest one begins above its box and ends within the window.
#[test]
fn an_open_list_stays_on_the_screen() {
    let [seen, _] = both(listing());
    for one in seen {
        let foot = match one.shape {
            Shape::Text(_, at, ..) => at[1],
            Shape::Area(corners) => corners.iter().map(|corner| corner[1]).fold(0.0, f32::max),
            _ => 0.0,
        };
        assert!(foot <= super::FIELD.y + super::FIELD.h + 0.1, "{foot}");
    }
}
