// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_systems::timers::Counts;

use super::*;
use crate::utility::{Entry, Field};

/// On the page with the timers.
fn on_utility() -> Tried {
    let mut tried = Tried::new();
    tried.after(STEP, &[Act::LargeFms(3), Act::SmallFms(1)]);
    assert_eq!(tried.page(), (Group::Auxiliary, "Utility"));
    tried.after(WINDOW_TIME, &[]);
    assert_eq!(tried.window(), None);
    tried
}

/// The cursor on the page, if the page is open.
fn cursor(tried: &Tried) -> Option<Option<Cursor>> {
    Some(tried.unit.shown().utility?.cursor)
}

/// [2: SYS-044, SYS-045, SYS-353, SYS-440]
#[test]
fn a_push_of_the_knob_gives_the_page_a_cursor_that_takes_the_knob() {
    assert_eq!(cursor(&Tried::new()), None, "another page");
    let mut tried = on_utility();
    assert_eq!(cursor(&tried), Some(None));
    tried.after(STEP, &[Act::PushFms, Act::LargeFms(1), Act::SmallFms(1)]);
    let there = cursor(&tried).unwrap().unwrap();
    assert_eq!(there.field, Field::Time);
    assert_eq!(there.entry, Some(Entry::Time([1, 0, 0, 0, 0, 0], 0)));
    assert_eq!((tried.page().1, tried.window()), ("Utility", None));
    tried.after(STEP, &[Act::Clear, Act::ClearReleased]);
    assert_eq!(cursor(&tried).unwrap().unwrap().entry, None);
    tried.after(STEP, &[Act::PushFms]);
    assert_eq!(cursor(&tried), Some(None));
    // Where no field is it does not come.
    let mut tried = Tried::new();
    tried.after(STEP, &[Act::PushFms, Act::SmallFms(1)]);
    assert!(tried.window().is_some());
}

/// [2: SYS-044]
#[test]
fn the_cursor_flashes_and_goes_with_its_page() {
    let mut tried = on_utility();
    tried.after(STEP, &[Act::PushFms]);
    let dark: Vec<_> = (0..4)
        .map(|_| {
            tried.after(SECOND / 2, &[]);
            cursor(&tried).unwrap().unwrap().is_dark
        })
        .collect();
    assert!(dark.windows(2).all(|two| two[0] != two[1]), "{dark:?}");
    tried.after(STEP, &[Act::Clear]);
    tried.after(HELD, &[]);
    assert_eq!(tried.page().1, "Navigation Map");
    tried.after(STEP, &[Act::ClearReleased, Act::SmallFms(1)]);
    assert!(tried.window().is_some(), "the knob is not the cursor's");
}

/// [2: SYS-043, SYS-261, SYS-359, SYS-366]
#[test]
fn enter_does_what_is_highlighted_in_the_menu_and_closes_it() {
    let mut tried = on_utility();
    tried.after(STEP, &[Act::PushFms, Act::SmallFms(1), Act::Enter]);
    let page = |tried: &Tried| tried.unit.shown().utility.unwrap();
    assert_eq!(page(&tried).generic.counts, Counts::Down);
    // The menu takes the knob from the cursor.
    tried.after(STEP, &[Act::Menu, Act::SmallFms(5)]);
    let menu = tried.unit.shown().menu.unwrap();
    assert_eq!(menu.chosen(), Some("Reset All"));
    let before = cursor(&tried).unwrap().unwrap();
    assert_eq!((before.field, before.entry), (Field::Counts, None));
    tried.after(STEP, &[Act::Enter]);
    assert_eq!(tried.unit.shown().menu, None);
    assert_eq!(
        page(&tried).generic.counts,
        Counts::Down,
        "its own button sets it back"
    );
}
