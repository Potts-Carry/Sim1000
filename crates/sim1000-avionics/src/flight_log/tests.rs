// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::string::ToString;
use std::vec::Vec;

use super::columns::Cell;
use super::*;

/// The instants, in milliseconds, of the lines and of those that begin a file, of steps at these instants with a card.
fn due(log: &mut Log, steps: impl IntoIterator<Item = u64>) -> (Vec<u64>, Vec<u64>) {
    let (mut lines, mut files) = (Vec::new(), Vec::new());
    for ms in steps {
        log.step(Time::from_micros(ms.saturating_mul(1_000)), true, true);
        lines.extend(log.due.map(|_| ms));
        files.extend(log.due.filter(|due| *due == Due::First).map(|_| ms));
    }
    (lines, files)
}

/// [2: ADD-229 normal]
#[test]
fn steps_that_do_not_fit_into_a_second_do_not_add_up() {
    let mut log = Log::default();
    let (lines, files) = due(&mut log, (0..=5_010).step_by(30));
    assert_eq!(lines, [1_020, 2_010, 3_000, 4_020, 5_010]);
    assert_eq!(files, [1_020]);
}

/// A step that comes after a long while has one line, and the next is a second later.
///
/// [2: ADD-229 limit]
#[test]
fn what_was_not_stepped_through_has_no_lines() {
    let mut log = Log::default();
    let (lines, _) = due(&mut log, [0, 1_000, 9_500, 10_000, 10_480, 10_500]);
    assert_eq!(lines, [1_000, 9_500, 10_500]);
}

/// The file goes on when the clock is set back.
#[test]
fn a_clock_that_is_set_back_takes_no_lines_away() {
    let mut log = Log::default();
    due(&mut log, [60_000, 61_000, 62_000]);
    let (lines, files) = due(&mut log, [20, 500, 1_020]);
    assert_eq!((lines, files), (std::vec![1_020], std::vec![]));
}

/// Nothing in a name ends a cell or leads out of the folder.
///
/// [2: ADD-232]
#[test]
fn a_name_has_only_letters_and_figures() {
    let named = |near| file_name([21, 2, 19, 11, 24, 8], near).to_string();
    assert_eq!(named("KNPA"), "log_210219_112408_KNPA.csv");
    assert_eq!(named("../K,\"\n1"), "log_210219_112408_K1.csv");
    assert_eq!(named(""), "log_210219_112408_.csv");
    let longest = named("ABCDEFGHIJKLMNOP");
    assert_eq!(longest, "log_210219_112408_ABCDEFGHIJKLMNOP.csv");
}

/// [2: ADD-317 limit]
#[test]
fn what_is_no_number_is_an_empty_cell() {
    let cell = |value| Cell::number(Some(value), 1).to_string();
    assert_eq!(cell(2.04), "2.0");
    for bad in [f64::NAN, f64::INFINITY] {
        assert_eq!(cell(bad), "");
    }
}

/// Which columns each requirement asks for. Two of them are only there in part, and four without a value.
const ASKED: [(u16, &[&str]); 20] = [
    (234, &["Local Date", "Local Time"]),
    (235, &["GPS Altitude MSL (ft)", "GPS Altitude WGS84 (ft)"]),
    (236, &["Baro Altitude (ft)", "Baro Correction (inHg)"]),
    (
        237,
        &[
            "Indicated Airspeed (kt)",
            "Vertical Speed (fpm)",
            "GPS Vertical Speed (fpm)",
        ],
    ),
    (238, &["OAT (deg C)", "True Airspeed (kt)"]),
    (239, &["Pitch (deg)", "Roll (deg)"]),
    (240, &["Lateral G (g)", "Vertical G (g)"]),
    (241, &["Ground Speed (kt)", "Ground Track (deg mag)"]),
    (
        242,
        &["Latitude (deg N)", "Longitude (deg E)", "Heading (deg mag)"],
    ),
    (243, &["HSI Source", "Selected Course (deg mag)"]),
    (
        244,
        &["COM1 (MHz)", "COM2 (MHz)", "NAV1 (MHz)", "NAV2 (MHz)"],
    ),
    (
        245,
        &[
            "CDI Deflection (full scale right)",
            "VDI/GP/GS Deflection (full scale up)",
        ],
    ),
    (246, &["Wind Direction (deg mag)", "Wind Speed (kt)"]),
    (
        247,
        &[
            "Active Waypoint",
            "Waypoint Distance (nm)",
            "Waypoint Bearing (deg mag)",
        ],
    ),
    (248, &["Magnetic Variation (deg E)"]),
    (249, &["Autopilot", "AFCS Roll Mode", "AFCS Pitch Mode"]),
    (
        250,
        &["AFCS Roll Command (deg)", "AFCS Pitch Command (deg)"],
    ),
    (251, &["GPS Fix"]),
    (
        252,
        &[
            "GPS Horizontal Alert Limit (m)",
            "GPS Vertical Alert Limit (m)",
            "SBAS Horizontal Protection Level (m)",
            "SBAS Vertical Protection Level (m)",
        ],
    ),
    (
        253,
        &[
            "Fuel Right (gal)",
            "Fuel Left (gal)",
            "Fuel Flow (gph)",
            "Oil Pressure (psi)",
            "Oil Temperature (deg F)",
        ],
    ),
];

/// [2: ADD-317]
#[test]
fn the_head_names_each_value_that_is_asked_for_in_that_order() {
    let head = Head.to_string();
    let named: Vec<_> = head.split(',').collect();
    let asked: Vec<_> = ASKED.iter().flat_map(|(_, names)| *names).collect();
    assert_eq!(named.iter().collect::<Vec<_>>(), asked);
    assert!(ASKED.iter().map(|(row, _)| *row).eq(234..=253));
}
