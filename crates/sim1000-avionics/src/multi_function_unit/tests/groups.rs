// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pages that the knobs reach in each group, with nothing fitted besides.

use super::*;

/// The names of the pages of the group so far from the first one, as the small knob goes through them.
fn group(tried: &mut Tried, number: i8) -> Vec<&'static str> {
    // The first click opens the window, and moves nothing.
    tried.after(STEP, &[Act::SmallFms(1)]);
    tried.after(STEP, &[Act::LargeFms(-128)]);
    if number > 0 {
        tried.after(STEP, &[Act::LargeFms(number)]);
    }
    tried.after(STEP, &[Act::SmallFms(-128)]);
    let mut pages = Vec::new();
    while pages.last() != Some(&tried.page().1) {
        pages.push(tried.page().1);
        tried.after(STEP, &[Act::SmallFms(1)]);
    }
    pages
}

/// [2: SYS-268, SYS-269, SYS-270, SYS-272, SYS-273]
#[test]
fn the_group_of_the_maps_has_its_pages() {
    let mut tried = Tried::new();
    let wanted = [
        "Navigation Map",
        "IFR/VFR Charts",
        "Traffic Map",
        "Weather Data Link",
        "Terrain-SVS",
    ];
    assert_eq!(group(&mut tried, 0), wanted);
    assert_eq!(tried.page().0, Group::Map);
}

/// [2: SYS-275, SYS-276, SYS-277, SYS-278, SYS-279]
#[test]
fn the_group_of_the_waypoints_has_its_pages() {
    let mut tried = Tried::new();
    let wanted = [
        "Airport Information",
        "Intersection Information",
        "NDB Information",
        "VOR Information",
        "VRP Information",
        "User Waypoint Information",
    ];
    assert_eq!(group(&mut tried, 1), wanted);
    assert_eq!(tried.page().0, Group::Waypoint);
}

/// [2: SYS-280, SYS-281, SYS-282, SYS-286, SYS-288, SYS-289, SYS-290]
#[test]
fn the_auxiliary_group_has_its_pages() {
    let mut tried = Tried::new();
    let wanted = [
        "Trip Planning",
        "Utility",
        "GPS Status",
        "System Setup 1/2",
        "System Status",
        "ADS-B Status",
        "Gateway Setup",
        "Databases",
    ];
    assert_eq!(group(&mut tried, 2), wanted);
    assert_eq!(tried.page().0, Group::Auxiliary);
}

/// The labels of the keys in the third and the twelfth slot.
fn third_and_last(tried: &Tried) -> [&'static str; 2] {
    let keys = tried.unit.shown().softkeys;
    [keys[2], keys[11]].map(|key| key.map_or("", |key| key.label))
}

/// [2: SYS-413]
#[test]
fn back_stands_last_beside_the_map_and_returns_one_level() {
    let mut tried = Tried::new();
    let first = third_and_last(&tried);
    tried.after(STEP, &[Act::Softkey(3)]);
    let map = third_and_last(&tried);
    assert_eq!(map, ["Inset", "Back"]);
    tried.after(STEP, &[Act::Softkey(3)]);
    assert_eq!(third_and_last(&tried)[1], "Back");
    assert_ne!(third_and_last(&tried), map);
    tried.after(STEP, &[Act::Softkey(12)]);
    assert_eq!(third_and_last(&tried), map);
    tried.after(STEP, &[Act::Softkey(12)]);
    assert_eq!(third_and_last(&tried), first);
}
