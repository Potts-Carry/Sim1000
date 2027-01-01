// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

fn read(line: &str) -> Result<Arguments, UsageError> {
    match parse(line.split_whitespace().map(str::to_owned))? {
        Wanted::Flight(arguments) => Ok(*arguments),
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
fn metric_is_enabled_only_when_asked_for() {
    assert!(!read("--window").unwrap().metric);
    assert!(read("--metric --window").unwrap().metric);
}

#[test]
fn no_maps_is_enabled_only_when_asked_for() {
    assert!(!read("--window").unwrap().no_maps);
    assert!(read("--no-maps --window").unwrap().no_maps);
}

#[test]
fn it_sounds_unless_it_is_told_not_to() {
    assert!(!read("--window").unwrap().silent);
    assert!(read("--silent --window").unwrap().silent);
}

#[test]
fn the_files_and_the_folder_for_what_is_kept_can_be_named() {
    assert_eq!(read("--window").unwrap().engine_hours, None);
    let read = read("--engine-hours engine.txt --window").unwrap();
    assert_eq!(read.engine_hours, Some("engine.txt".into()));
    assert_eq!(read.in_windows().count(), 1);
    assert_eq!(read.user_waypoints, None);
    let read = self::read("--user-waypoints points.txt").unwrap();
    assert_eq!(read.user_waypoints, Some("points.txt".into()));
    assert_eq!((read.engine_hours, read.memory), (None, None));
    assert_eq!(read.navigation_data, None);
    let read = self::read("--navigation-data packs").unwrap();
    assert_eq!(read.navigation_data, Some("packs".into()));
    assert_eq!(read.checklists, None);
    let read = self::read("--checklists mine.txt").unwrap();
    assert_eq!(read.checklists, Some("mine.txt".into()));
    assert_eq!(read.flight_log, None);
    let read = self::read("--flight-log card").unwrap();
    assert_eq!(read.flight_log, Some("card".into()));
    assert_eq!(read.checklists, None);
    assert_eq!((read.navigation_data, read.user_waypoints), (None, None));
    let read = self::read("--memory deck --window").unwrap();
    assert_eq!(read.memory, Some("deck".into()));
}

#[test]
fn faults_are_named_by_the_heads_of_their_messages() {
    let words = [
        "--fault",
        "com1 service",
        "--fault",
        "AHRS1 GPS",
        "--window",
    ];
    let Ok(Wanted::Flight(read)) = parse(words.map(str::to_owned)) else {
        panic!("no flight");
    };
    assert_eq!(read.windows, [true, false]);
    let heads: Vec<_> = read.faults.iter().map(|fault| fault.head).collect();
    assert_eq!(
        heads,
        ["AHRS1 GPS", "AHRS1 GPS", "AHRS1 GPS", "COM1 SERVICE"]
    );
    for (line, head) in [("--fault", ""), ("--fault nothing", "NOTHING")] {
        assert_eq!(self::read(line), Err(UsageError::Fault(head.to_owned())));
    }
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
fn the_deck_flies_beside_one_simulator() {
    assert_eq!(read("--window").unwrap().msfs, None);
    let msfs = read("--msfs 127.0.0.1:500").unwrap();
    assert_eq!(msfs.msfs, Some(([127, 0, 0, 1], 500).into()));
    // Nobody knows where it listens without being told.
    for line in ["--msfs", "--msfs --window"] {
        let address = Err(UsageError::Address("--msfs".to_owned()));
        assert_eq!(read(line), address);
    }
    for line in [
        "--msfs 127.0.0.1:500 --demo",
        "--demo --xplane 127.0.0.1:49000",
        "--xplane 127.0.0.1:49000 --msfs 127.0.0.1:500",
    ] {
        assert_eq!(read(line), Err(UsageError::Aircraft), "{line}");
    }
}

#[test]
fn a_demonstration_on_hardware_units_can_be_asked_for() {
    let nothing = read("--window").unwrap();
    assert_eq!((nothing.demo, nothing.full_screen), (false, false));
    assert_eq!(nothing.panels, None);
    let any = read("--demo --window --full-screen --panels").unwrap();
    assert_eq!((any.demo, any.full_screen), (true, true));
    assert_eq!(any.panels, Some(PanelPorts::default()));
    // To name a unit is to want it.
    let named = read("--panel-right COM4 --panel-left /dev/cu.a").unwrap();
    let ports = PanelPorts {
        left: Some("/dev/cu.a".to_owned()),
        right: Some("COM4".to_owned()),
        speed: 115_200,
    };
    assert_eq!(named.panels, Some(ports));
    let slow = read("--panel-speed 9600 --panels").unwrap();
    let ports = PanelPorts {
        speed: 9_600,
        ..PanelPorts::default()
    };
    assert_eq!(slow.panels, Some(ports));
    for line in [
        "--panel-speed",
        "--panel-speed fast",
        "--panel-speed 0",
        "--panel-speed --panels",
    ] {
        let refused = Err(UsageError::Speed("--panel-speed".to_owned()));
        assert_eq!(read(line), refused, "{line}");
    }
    for line in ["--panel-left", "--panel-right --window"] {
        let option = line.split_whitespace().next().unwrap().to_owned();
        assert_eq!(read(line), Err(UsageError::Port(option)));
    }
}

#[test]
fn a_display_fills_the_screen_that_is_named_for_it() {
    let arguments = read("--screen-right 3").unwrap();
    assert_eq!(arguments.windows, [false, true]);
    assert!(arguments.full_screen);
    assert_eq!(arguments.screens, [None, NonZeroUsize::new(3)]);
    let arguments = read("--screen-left 2 --screen-right 1").unwrap();
    assert_eq!(arguments.windows, [true; 2]);
    assert_eq!(arguments.screens, [2, 1].map(NonZeroUsize::new));
    let same = UsageError::SameScreen(NonZeroUsize::MIN);
    let both = "--screen-left 1 --screen-right 1";
    assert_eq!(read(both), Err(same));
    for line in ["--screen-left", "--screen-left 0", "--screen-left left"] {
        let refused = Err(UsageError::Screen("--screen-left".to_owned()));
        assert_eq!(read(line), refused, "{line}");
    }
}
