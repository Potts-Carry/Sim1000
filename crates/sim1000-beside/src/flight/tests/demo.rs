// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The loop without any simulator.

use avionics_base::step::{Events, Pacer};
use avionics_base::time::STEP;

use super::*;

/// The demonstration needs no X-Plane: with nobody at its address both displays get a picture.
#[test]
fn the_demonstration_shows_both_displays_by_itself() {
    let nobody = UdpSocket::bind("127.0.0.1:0").unwrap();
    let arguments = Arguments {
        demo: true,
        ..arguments(nobody.local_addr().unwrap())
    };
    let pane = Pane::new(&Display::ALL);
    std::thread::scope(|scope| {
        let closes = Closes(&pane);
        let flight = scope.spawn(|| fly_blocking(arguments, [Black, Black], &pane));
        let begun = Instant::now();
        for which in Display::ALL {
            while !matches!(pane.news(which), News::Picture(_)) {
                assert!(begun.elapsed() < Duration::from_secs(60), "{which:?}");
                assert!(!flight.is_finished());
                std::thread::yield_now();
            }
        }
        drop(closes);
        assert!(flight.join().unwrap().is_ok());
    });
}

/// The engine of a real flight gets no older by one that is made up.
#[test]
fn the_demonstration_leaves_the_hours_of_the_engine_alone() {
    let folder = Folder::new("demo-hours");
    let file = folder.file("engine");
    for (demo, holds) in [(true, "3600"), (false, "7200\n")] {
        std::fs::write(&file, "3600").unwrap();
        let arguments = Arguments {
            demo,
            engine_hours: Some(file.clone()),
            ..arguments(([127, 0, 0, 1], 0).into())
        };
        let mut kept = Kept::read_blocking(&arguments).unwrap();
        assert_eq!(kept.hours.kept(), Duration::from_secs(3_600));
        kept.hours.keep_blocking(Duration::from_secs(7_200));
        assert_eq!(std::fs::read_to_string(&file).unwrap(), holds);
    }
}

/// The window with the nearest airports, from the key on the flight display to the lines in it. Beside X-Plane the crew
/// must not find what is made up, nor in a demonstration for which data are named.
///
/// [2: WPT-033]
#[test]
fn only_the_crew_of_the_demonstration_finds_its_airports() {
    let folder = || Some(PathBuf::from("a folder"));
    for (demo, navigation_data) in [
        (true, None),
        (false, None),
        (false, folder()),
        (true, folder()),
    ] {
        let made_up = demo && navigation_data.is_none();
        let wanted = navigation_data.clone();
        let arguments = Arguments {
            demo,
            navigation_data,
            ..arguments(([127, 0, 0, 1], 0).into())
        };
        let mut kept = Kept::read_blocking(&arguments).unwrap();
        // What the computer has of its own must not count here.
        let database = chosen(&arguments, |named| {
            assert_eq!(named, wanted);
            Database::default()
        });
        let mut beside = deck_blocking(&arguments, &mut kept, database);
        let mut aircraft = crate::demo::Aircraft::new();
        for turn in 0..150 {
            if turn == 50 {
                let (on, act) = (Display::Flight, Act::Softkey(11));
                beside.take(Hand { on, act });
            }
            let turn = |pacer: &mut Pacer, events: &mut Events| aircraft.turn(&STEP, pacer, events);
            beside.go_on(turn).unwrap();
        }
        let shown = format!("{:?}", beside.left().unwrap().unit.shown().window);
        assert_ne!(shown, "None");
        let places = ["DMHB", "DMVY", "DMPL"].map(|name| shown.find(name));
        assert!(
            places.iter().all(|place| place.is_some() == made_up),
            "{shown}"
        );
        assert!(places.is_sorted(), "{shown}");
        // Its runway is too short for the setting that the crew begins with.
        assert!(!shown.contains("DMRG"), "{shown}");
    }
}
