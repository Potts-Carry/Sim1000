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
    assert!(!read.window);
    assert_eq!((read.cockpit.port(), read.xplane.port()), (5, 6));
}

#[test]
fn a_window_is_shown_when_it_is_asked_for() {
    let read = read("--window --cockpit 127.0.0.1:5").unwrap();
    assert!(read.window);
    assert_eq!(read.cockpit.port(), 5);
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
    assert_eq!(
        read("--msfs"),
        Err(UsageError::Unknown("--msfs".to_owned()))
    );
}
