// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

fn read(line: &str) -> Result<Arguments, UsageError> {
    match parse(line.split_whitespace().map(str::to_owned))? {
        Wanted::Flight(arguments) => Ok(arguments),
        Wanted::Help => panic!("no help was asked for"),
    }
}

#[test]
fn each_address_can_be_given() {
    assert_eq!(read(""), Ok(Arguments::default()));
    let read = read("--cockpit 127.0.0.1:5 --xplane 127.0.0.1:6").unwrap();
    assert_eq!(read.in_windows().count(), 0);
    assert_eq!((read.cockpit.port(), read.xplane.port()), (5, 6));
}

#[test]
fn a_window_is_shown_when_it_is_asked_for() {
    let both = "--window --window-right";
    for (line, windows) in [
        ("--window", vec![Display::Flight]),
        ("--window-right", vec![Display::MultiFunction]),
        (both, Display::ALL.to_vec()),
    ] {
        let read = read(&format!("{line} --cockpit 127.0.0.1:5")).unwrap();
        assert!(read.in_windows().eq(windows));
        assert_eq!(read.cockpit.port(), 5);
    }
}

#[test]
fn instants_are_told_only_when_that_is_asked_for() {
    assert!(!read("--window").unwrap().instants);
    assert!(read("--instants --window").unwrap().instants);
}

#[test]
fn the_files_of_the_engine_and_the_waypoints_can_be_named() {
    assert_eq!(read("--window").unwrap().engine_hours, None);
    let read = read("--engine-hours engine.txt --window").unwrap();
    assert_eq!(read.engine_hours, Some("engine.txt".into()));
    assert_eq!(read.in_windows().count(), 1);
    assert_eq!(read.user_waypoints, None);
    let read = self::read("--user-waypoints points.txt").unwrap();
    assert_eq!(read.user_waypoints, Some("points.txt".into()));
    assert_eq!(read.engine_hours, None);
}

#[test]
fn help_is_given_without_a_flight() {
    let wanted = parse(["--window", "--help"].map(str::to_owned));
    assert_eq!(wanted, Ok(Wanted::Help));
    assert!(USAGE.contains("--release"));
}

#[test]
fn what_is_not_understood_is_refused() {
    let address = |option: &str| Err(UsageError::Address(option.to_owned()));
    assert_eq!(read("--xplane"), address("--xplane"));
    assert_eq!(read("--cockpit here"), address("--cockpit"));
    for line in ["--engine-hours", "--engine-hours --window"] {
        let file = Err(UsageError::File("--engine-hours".to_owned()));
        assert_eq!(read(line), file);
    }
    assert_eq!(
        read("--fast"),
        Err(UsageError::Unknown("--fast".to_owned()))
    );
}

#[test]
fn the_deck_flies_beside_one_simulator_and_writes_to_the_other_only_when_told_to() {
    let read_only = read("--msfs 127.0.0.1:500").unwrap();
    assert_eq!(read_only.msfs, Some(([127, 0, 0, 1], 500).into()));
    assert!(!read_only.msfs_writes);
    assert!(
        read("--msfs 127.0.0.1:500 --msfs-writes")
            .unwrap()
            .msfs_writes
    );
    assert_eq!(read("").unwrap().msfs, None);
    for line in [
        "--msfs 127.0.0.1:500 --xplane 127.0.0.1:6",
        "--xplane 127.0.0.1:6 --msfs 127.0.0.1:500",
    ] {
        assert_eq!(read(line), Err(UsageError::Both));
    }
    assert_eq!(read("--msfs-writes"), Err(UsageError::WritesNowhere));
    let address = Err(UsageError::Address("--msfs".to_owned()));
    assert_eq!(read("--msfs --window"), address);
}
