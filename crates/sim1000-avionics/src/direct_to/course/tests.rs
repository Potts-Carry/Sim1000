// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

#[test]
fn it_begins_with_the_course_that_is_shown_and_ends_at_its_last_figure() {
    let mut entry = CourseEntry::of(Some(47));
    assert_eq!((entry.figures, entry.degrees()), ([0, 4, 7], Some(47)));
    assert!(!entry.go_back());
    assert!(entry.go_on() && entry.go_on() && !entry.go_on());
    assert_eq!(entry.place, 2);
    assert!(entry.go_back());
    assert_eq!(entry.place, 1);
    assert_eq!(CourseEntry::of(None).figures, [0; 3]);
}

#[test]
fn a_figure_goes_round_and_what_is_above_a_whole_turn_is_no_course() {
    let mut entry = CourseEntry::of(Some(360));
    entry.turn(1);
    assert_eq!((entry.figures, entry.degrees()), ([0, 6, 0], Some(60)));
    entry.turn(-1);
    entry.go_on();
    entry.turn(i8::MAX);
    assert_eq!((entry.figures, entry.degrees()), ([3, 3, 0], Some(330)));
    entry.turn(i8::MIN);
    assert_eq!((entry.figures, entry.degrees()), ([3, 5, 0], Some(350)));
    entry.turn(1);
    entry.go_on();
    entry.turn(1);
    assert_eq!((entry.figures, entry.degrees()), ([3, 6, 1], None));
    // Nought is north too.
    assert_eq!(CourseEntry::of(None).degrees(), Some(360));
}
