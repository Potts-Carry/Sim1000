// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Rendering tests for the `NRST - Nearest Frequencies` page.

use avionics_base::earth::LatLon;
use avionics_base::memory::{Ident, Name};
use avionics_base::readings::Bearing;
use sim1000_avionics::navigation_status::Ahead;
use sim1000_avionics::nearest::Nobody;
use sim1000_avionics::nearest_page::{
    Cursor, FREQ_SHOWN, FreqService, FrequencyEntry, FrequencySection, NearestFrequencies,
    NearestPage, Sort,
};

use super::{beacons, edges, find, seen, words};
use crate::colours::{AMBER, BLACK, CYAN, WHITE};
use crate::nearest_words::{INCOMPLETE, UNREADABLE};

fn entry(
    ident: &str,
    name: &str,
    service: FreqService,
    khz: u32,
    bearing: f64,
    distance_nm: f64,
) -> FrequencyEntry {
    FrequencyEntry {
        ident: Ident::new(ident).unwrap(),
        name: Name::new(name).unwrap(),
        service,
        khz,
        at: LatLon::new(39.0, -75.5),
        way: Ahead {
            bearing: Some(Bearing(bearing)),
            distance_nm: Some(distance_nm),
        },
    }
}

fn empty_section(why: Nobody) -> FrequencySection {
    FrequencySection {
        lines: Err(why),
        above: 0,
        all: 0,
        is_reckoned: false,
        may_lack: false,
    }
}

fn section(items: &[FrequencyEntry]) -> FrequencySection {
    let mut lines = [None; FREQ_SHOWN];
    for (slot, item) in lines.iter_mut().zip(items) {
        *slot = Some(*item);
    }
    FrequencySection {
        lines: Ok(lines),
        above: 0,
        all: items.len(),
        is_reckoned: false,
        may_lack: false,
    }
}

pub(super) fn populated() -> NearestPage {
    use FreqService::{Artcc, Asos, Atis, Awos, Fss};
    let artcc = [
        entry("ZDC", "Washington Center", Artcc, 125_450, 142.0, 12.4),
        entry("ZNY", "New York Center", Artcc, 132_175, 28.0, 34.8),
    ];
    let fss = [
        entry("MIV", "Millville Radio", Fss, 122_200, 96.0, 18.2),
        entry("ENO", "Smyrna RCO", Fss, 111_400, 355.0, 22.5),
    ];
    let wx = [
        entry("KILG", "New Castle", Atis, 123_950, 14.0, 6.1),
        entry("KDOV", "Dover AFB", Asos, 127_875, 182.0, 29.0),
        entry("KEVY", "Summit", Awos, 118_325, 251.0, 11.3),
    ];
    NearestPage {
        sort: Sort::Frequencies,
        list: super::ranges().list,
        selected: None,
        frequencies: Some(NearestFrequencies {
            artcc: section(&artcc),
            fss: section(&fss),
            wx: section(&wx),
        }),
        cursor: None,
        is_dark: false,
    }
}

/// [2: SYS-300]
#[test]
fn nearest_frequencies_draws_three_windows_with_services_and_cursor() {
    let page = populated();
    assert_eq!(edges(page).len(), 3);
    let white = words(page, WHITE);
    for expected in [
        "ARTCC",
        "FSS",
        "WX",
        "Washington Center",
        "Millville Radio",
        "New Castle",
        "125.450",
        "122.200",
        "111.400",
        "123.950",
        "ASOS",
        "ATIS",
        "AWOS",
    ] {
        find(&white, expected);
    }
    let cyan = words(page, CYAN);
    for ident in ["ZDC", "ZNY", "MIV", "ENO", "KILG", "KDOV", "KEVY"] {
        find(&cyan, ident);
    }

    let mut lit = page;
    lit.cursor = Some(Cursor::Wx(1));
    let black = words(lit, BLACK);
    assert_eq!(black.len(), 1);
    assert_eq!(black[0].0, "127.875");

    lit.is_dark = true;
    assert!(words(lit, BLACK).is_empty());
    find(&words(lit, WHITE), "127.875");
}

#[test]
fn nearest_frequencies_shows_empty_reasons_incomplete_and_reckoned_amber() {
    let mut empty = populated();
    let freqs = empty.frequencies.as_mut().unwrap();
    freqs.artcc = empty_section(Nobody::NoneNear);
    freqs.fss = empty_section(Nobody::NoPosition);
    freqs.wx = empty_section(Nobody::Unreadable);
    let white = words(empty, WHITE);
    find(&white, "None Within 200nm");
    find(&white, "NO GPS POSITION");
    find(&white, UNREADABLE);

    let mut reckoned = populated();
    let freqs = reckoned.frequencies.as_mut().unwrap();
    freqs.artcc.is_reckoned = true;
    freqs.artcc.may_lack = true;
    let amber = words(reckoned, AMBER);
    assert!(amber.iter().any(|(text, _)| text == INCOMPLETE));
    assert!(amber.iter().any(|(text, _)| text == "12.4"));
    assert!(seen(reckoned).len() > 10);
}

/// Under the cursor a waypoint is dark on cyan, in the lit half of its flashing.
#[test]
fn the_cursor_stands_on_the_waypoint_that_is_selected() {
    let mut page = beacons();
    page.list.selected = 1;
    page.cursor = Some(Cursor::Waypoint);
    let black = words(page, BLACK);
    assert_eq!(black.len(), 1);
    assert_eq!(black[0].0, "FNB");
    page.is_dark = true;
    assert_eq!(words(page, BLACK), []);
    assert_eq!(words(page, CYAN), words(beacons(), CYAN));
}
