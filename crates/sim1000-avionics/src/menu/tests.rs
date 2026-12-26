// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const PAGE: [&str; 2] = ["Map", "Navigation Map"];

fn map(is_available: fn(&str) -> bool) -> Menu {
    let [group, page] = PAGE;
    Menu::of(group, page, is_available).unwrap()
}

/// [2: SYS-261, SYS-262] [2: MAP-074]
#[test]
fn the_knob_passes_over_what_is_not_available_and_stops_at_the_ends() {
    let mut menu = map(|label| label != "Declutter (Current Detail All)" && label != "Show VSD");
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
    assert_eq!(menu.options.iter().flatten().count(), 5);
    menu.turn(1);
    assert_eq!((menu.highlighted, menu.chosen()), (None, None));
}

/// [2: SYS-259]
#[test]
fn a_page_without_options_has_an_empty_menu() {
    // Pages of two groups may have one name.
    for [group, page] in [["Aux", "Databases"], ["Aux", "Navigation Map"]] {
        assert_eq!(Menu::of(group, page, |_| true), Ok(Menu::default()));
    }
}
