// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which pieces of a line make one turn. What is told of it is tested with the deck.

use super::*;

/// The core works out the centre for each half of a turn, so the two are not the same to the last bit.
#[test]
fn two_arcs_are_one_turn_where_they_go_round_one_centre() {
    let centre = LatLon::new(0.1, 0.0);
    let arc = |off_nm: f64| Segment::Arc {
        centre: centre.moved(90.0, off_nm),
        radius_nm: 0.8,
        turn: Side::Right,
        from_deg: 270.0,
        sweep_deg: 45.0,
    };
    let line = Segment::Line {
        from: centre,
        course_deg: 0.0,
        length_nm: 1.0,
    };
    assert!(is_one_turn(&arc(0.0), &arc(0.001)));
    assert!(!is_one_turn(&arc(0.0), &arc(1.6)));
    assert!(!is_one_turn(&line, &arc(0.0)));
    assert!(!is_one_turn(&arc(0.0), &line));
}
