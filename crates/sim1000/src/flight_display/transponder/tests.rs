// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim_glass::Rgba8;
use sim1000_avionics::flight_display::FlightDisplay;

use super::*;
use crate::colours::{BLACK, CYAN};
use crate::seen::{Seen, Shape, answering, areas, instrument, lines, texts};

mod reply;

/// What the box shows.
fn told(transponder: Option<TransponderStatus>) -> Vec<Seen> {
    let display = FlightDisplay {
        transponder,
        ..FlightDisplay::default()
    };
    instrument(&display, 11)
}

/// The words of this colour from the left.
fn shown(status: TransponderStatus, colour: Rgba8) -> Vec<String> {
    let mut words = texts(&told(Some(status)), colour);
    words.sort_by(|(_, a), (_, b)| a[0].total_cmp(&b[0]));
    words.into_iter().map(|(word, _)| word).collect()
}

fn set(mode: ShownMode, on_ground: bool) -> TransponderStatus {
    TransponderStatus {
        mode,
        on_ground,
        ..answering()
    }
}

/// [2: CNS-004] [2: CNS-016]
#[test]
fn code_mode_and_reply_stand_beside_the_name() {
    let status = answering();
    assert_eq!(shown(status, WHITE), ["XPDR", "R"]);
    assert_eq!(shown(status, GREEN), ["6645", "ALT"]);
    let quiet = TransponderStatus {
        replies: false,
        ..status
    };
    assert_eq!(shown(quiet, WHITE), ["XPDR"]);
}

/// [2: CNS-126] [2: CNS-128] [2: CNS-130]
#[test]
fn the_colour_tells_the_air_from_the_ground() {
    for (mode, word) in [(Mode::On, "On"), (Mode::Altitude, "ALT")] {
        let air = set(ShownMode::Mode(mode), false);
        assert_eq!(shown(air, GREEN), ["6645", word]);
        let ground = set(ShownMode::Mode(mode), true);
        assert_eq!(shown(ground, WHITE)[..3], ["XPDR", "6645", word]);
        assert!(shown(ground, GREEN).is_empty());
    }
    for on_ground in [false, true] {
        let standby = set(ShownMode::Mode(Mode::Standby), on_ground);
        assert_eq!(shown(standby, WHITE)[..3], ["XPDR", "6645", "STBY"]);
        assert!(shown(standby, GREEN).is_empty());
    }
}

/// [2: CNS-138]
#[test]
fn the_identification_is_green_in_the_place_of_the_mode() {
    let identifies = |on_ground| TransponderStatus {
        identifies: true,
        ..set(ShownMode::Mode(Mode::Altitude), on_ground)
    };
    assert_eq!(shown(identifies(false), GREEN), ["6645", "Ident"]);
    assert_eq!(shown(identifies(true), GREEN), ["Ident"]);
}

#[test]
fn a_line_stands_for_a_digit_that_is_missing() {
    let entered = TransponderStatus {
        code: [Some(4), Some(0), None, None],
        ..answering()
    };
    assert_eq!(shown(entered, GREEN)[0], "40__");
}

/// The digits stand where they stand without the cursor, dark on its ground.
///
/// [2: CNS-201]
#[test]
fn the_cursor_of_the_knob_stands_on_two_digits() {
    let entered = |cursor| TransponderStatus {
        cursor,
        ..answering()
    };
    let whole = texts(&told(Some(entered(None))), GREEN)[0].1;
    for (pair, dark, light) in [(Pair::First, "66", "45"), (Pair::Last, "45", "66")] {
        let seen = told(Some(entered(Some(pair))));
        assert_eq!(shown(entered(Some(pair)), GREEN), [light, "ALT"]);
        let [(word, [x, y])] = &texts(&seen, BLACK)[..] else {
            panic!("{pair:?}");
        };
        assert_eq!(word, dark);
        let grounds = areas(&seen, CYAN);
        let [corners] = &grounds[..] else {
            panic!("{grounds:?}");
        };
        let ends = |at: usize| {
            let along = || corners.iter().map(|corner| corner[at]);
            (
                along().fold(f32::MAX, f32::min),
                along().fold(f32::MIN, f32::max),
            )
        };
        let ((left, right), (top, bottom)) = (ends(0), ends(1));
        assert!((left - x).abs() < 0.1 && right > left + 10.0);
        assert!(top < *y && *y < bottom);
        assert_eq!(pair == Pair::First, (x - whole[0]).abs() < 0.1);
        assert!(FIELD.contains(pt(left, top)) && FIELD.contains(pt(right, bottom)));
    }
}

/// [2: SYS-092] [2: CNS-195]
#[test]
fn a_transponder_that_has_failed_is_crossed_out_and_says_so() {
    let seen = told(None);
    let words: Vec<_> = texts(&seen, AMBER);
    let [(word, at)] = &words[..] else {
        panic!("{words:?}");
    };
    assert_eq!(word, "XPDR FAIL");
    assert!((at[0] - FIELD.centre().x).abs() < 0.1);
    assert_eq!(lines(&seen, LOST.cross, LOST.width).len(), 2);
    // The words lie over the cross, or nobody could read them.
    let top = seen.last().map(|top| &top.shape);
    assert!(matches!(top, Some(Shape::Text(word, ..)) if word == "XPDR FAIL"));
    assert!(texts(&seen, WHITE).is_empty() && texts(&seen, GREEN).is_empty());
}

/// [2: CNS-199]
#[test]
fn off_and_test_modes_render_in_white_without_failing() {
    for (mode, label) in [(ShownMode::Off, "OFF"), (ShownMode::Test, "TEST")] {
        let status = set(mode, false);
        assert_eq!(shown(status, WHITE)[..3], ["XPDR", "6645", label]);
        assert!(shown(status, GREEN).is_empty());
        assert!(texts(&told(Some(status)), AMBER).is_empty());
    }
}
