// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const LAPTOP: Screen = Screen {
    at: [0, 0],
    size: [3024, 1964],
    is_main: true,
};

fn unit(x: i32) -> Screen {
    Screen {
        at: [x, 0],
        size: [1024, 768],
        is_main: false,
    }
}

fn wide(x: i32) -> Screen {
    Screen {
        size: [3840, 2160],
        ..unit(x)
    }
}

#[test]
fn the_screens_of_the_units_are_filled_from_the_left() {
    // The order in which the system names them means nothing.
    for (all, [left, right]) in [
        (vec![LAPTOP, unit(-1024), unit(3024)], [1, 2]),
        (vec![unit(4048), wide(-3840), LAPTOP, unit(3024)], [3, 0]),
    ] {
        assert_eq!(places(&all, &Display::ALL), Some(vec![left, right]));
        assert_eq!(places(&all, &[Display::Flight]), Some(vec![left]));
        assert_eq!(places(&all, &[Display::MultiFunction]), Some(vec![right]));
    }
    // One unit is there, and it has whichever display is wanted.
    for which in Display::ALL {
        assert_eq!(places(&[LAPTOP, unit(3024)], &[which]), Some(vec![1]));
    }
}

#[test]
fn other_screens_do_where_there_is_no_unit_and_the_own_one_last() {
    let all = [LAPTOP, wide(-3840), wide(3024)];
    assert_eq!(places(&all, &Display::ALL), Some(vec![1, 2]));
    assert_eq!(places(&all[..2], &Display::ALL), Some(vec![1, 0]));
    assert_eq!(places(&all[..2], &[Display::MultiFunction]), Some(vec![1]));
    assert_eq!(places(&all[..1], &[Display::Flight]), Some(vec![0]));
    // The one unit there is comes first, and is still the one on the right.
    let one = [LAPTOP, unit(3024), wide(-3840)];
    assert_eq!(places(&one, &Display::ALL), Some(vec![2, 1]));
}

#[test]
fn there_have_to_be_enough_screens() {
    assert_eq!(places(&[LAPTOP], &Display::ALL), None);
    assert_eq!(places(&[], &[Display::Flight]), None);
    let none = Screen {
        size: [0, 0],
        ..LAPTOP
    };
    assert_eq!(places(&[none, unit(0)], &[Display::Flight]), Some(vec![1]));
}
