// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use super::*;

const PAGE: [&str; 2] = ["Map", "Navigation Map"];

fn map(is_available: fn(&str) -> bool) -> Menu {
    let [group, page] = PAGE;
    Menu::of(group, page, is_available).unwrap()
}

/// [2: SYS-261, SYS-262]
#[test]
fn the_knob_passes_over_what_is_not_available_and_stops_at_the_ends() {
    const NOT_THERE: [&str; 3] = [
        "Declutter (Current Detail All)",
        "Clear Lightning",
        "Show VSD",
    ];
    let mut menu = map(|label| !NOT_THERE.contains(&label));
    assert_eq!(menu.chosen(), Some("Map Settings"));
    for (clicks, chosen) in [
        (1, "Measure Bearing/Distance"),
        (1, "Chart Mode On"),
        (1, "Chart Mode On"),
        (-1, "Measure Bearing/Distance"),
        (-128, "Map Settings"),
        (127, "Chart Mode On"),
        (0, "Chart Mode On"),
    ] {
        menu.turn(clicks);
        assert_eq!(menu.chosen(), Some(chosen), "{clicks}");
    }
}

/// [2: SYS-262 limit]
#[test]
fn nothing_is_highlighted_when_nothing_is_available() {
    let mut menu = map(|_| false);
    assert_eq!(menu.options().count(), 6);
    menu.turn(1);
    assert_eq!((menu.highlighted, menu.chosen()), (None, None));
}

/// [2: SYS-259]
#[test]
fn a_page_without_options_has_an_empty_menu() {
    // Pages of two groups may have one name.
    for [group, page] in [["NRST", "Nearest Intersections"], ["Aux", "Navigation Map"]] {
        assert_eq!(Menu::of(group, page, |_| true), Ok(Menu::default()));
    }
}

/// Nothing that is highlighted is out of sight, and with the last one that can be chosen the end is there.
///
/// [2: SYS-261]
#[test]
fn a_menu_that_is_longer_than_its_window_scrolls() {
    let mut menu = map(|label| label != "Clear Lightning" && label != "Show VSD");
    let mut seen = std::vec::Vec::new();
    for clicks in [0, 1, 1, 1, -1, -2] {
        menu.turn(clicks);
        seen.push((menu.highlighted.unwrap(), menu.above(2), menu.above(5)));
    }
    let expected = [
        (0, 0, 0),
        (1, 0, 0),
        (2, 1, 0),
        (4, 4, 1),
        (2, 1, 0),
        (0, 0, 0),
    ];
    assert_eq!(seen, expected);
    // The last one is not lost when many that cannot be chosen follow it.
    menu = map(|label| label == "Map Settings");
    assert_eq!((menu.above(2), menu.above(4), menu.above(5)), (0, 0, 0));
    menu = map(|label| label == "Measure Bearing/Distance");
    assert_eq!((menu.above(2), menu.above(5)), (2, 1));
    assert_eq!(map(|_| false).above(2), 0);
}
