// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::navdata::WantedSurface;
use avionics_base::step::{Events, Pacer};
use avionics_base::time::STEP;
use sim1000_avionics::messages::Came;
use sim1000_avionics::setup::{Setup, TemperatureUnit, TimeFormat};

use super::waypoints::{until_it_is_there, work};
use super::*;
use crate::kept_setup::KeptSetup;

/// Opens the page, puts the cursor on the form of the time, which is universal, and chooses the one before.
const LOCAL: [Act; 7] = [
    Act::LargeFms(3),
    Act::SmallFms(3),
    Act::PushFms,
    Act::LargeFms(-60),
    Act::LargeFms(2),
    Act::SmallFms(-1),
    Act::Enter,
];

/// The deck begins with what the file has, and the file has what the crew sets while the program flies.
///
/// [2: SYS-446]
#[test]
fn what_the_crew_sets_outlives_the_program() {
    let folder = Folder::new("flight-setup");
    let kept = folder.file("setup.json");
    let before = r#"{"units":{"temperature":"Fahrenheit"},
        "near_airports":{"surface":"Any","runway_ft":600}}"#;
    std::fs::write(&kept, before).unwrap();
    let mut stand_in = StandIn::start().unwrap();
    let arguments = Arguments {
        memory: Some(folder.0.clone()),
        ..arguments(stand_in.address())
    };
    let pane = Pane::new(&Display::ALL);
    std::thread::scope(|scope| {
        let closes = Closes(&pane);
        let flight = scope.spawn(|| fly_blocking(arguments, [Black, Black], &pane));
        until_it_is_there(&mut stand_in, &pane);
        work(&pane, &LOCAL);
        // The hands are taken in their order, so this one is the last.
        let act = Act::Radios(tuning::Hand::Press(Kind::Com));
        let on = Display::Flight;
        pane.work(Hand { on, act });
        until(
            &mut stand_in,
            &(format!("{COM}frequency_hz_833"), 121_500.0),
        );
        drop(closes);
        assert!(flight.join().unwrap().is_ok());
    });
    let mut expected = Setup::default();
    expected.units.temperature = TemperatureUnit::Fahrenheit;
    expected.near_airports.surface = WantedSurface::Any;
    expected.near_airports.runway_ft = 600;
    expected.time.format = TimeFormat::LocalTwentyFour;
    // The stand-in flight reports NAV1 on 113.95 MHz, so DME pairing records it too.
    expected.dme.khz = Some(113_950);
    let now = KeptSetup::read_blocking(Some(&folder.0));
    assert_eq!((now.begins(), now.is_lost()), (expected, false));
}

/// A program that breaks off loses little: while the flight goes on the file is there, with what the deck has.
///
/// [2: SYS-446]
#[test]
fn what_the_crew_sets_is_kept_in_the_flight() {
    let mut fahrenheit = Setup::default();
    fahrenheit.units.temperature = TemperatureUnit::Fahrenheit;
    let has = r#"{"units":{"temperature":"Fahrenheit"}}"#;
    for (before, expected) in [(None, Setup::default()), (Some(has), fahrenheit)] {
        let folder = Folder::new("flight-setup-now");
        let file = folder.file("setup.json");
        if let Some(before) = before {
            std::fs::write(&file, before).unwrap();
        }
        let mut stand_in = StandIn::start().unwrap();
        let arguments = Arguments {
            memory: Some(folder.0.clone()),
            ..arguments(stand_in.address())
        };
        let pane = Pane::new(&Display::ALL);
        std::thread::scope(|scope| {
            let closes = Closes(&pane);
            let flight = scope.spawn(|| fly_blocking(arguments, [Black, Black], &pane));
            until_it_is_there(&mut stand_in, &pane);
            assert!(file.is_file());
            let now = KeptSetup::read_blocking(Some(&folder.0));
            assert_eq!((now.begins(), now.is_lost()), (expected, false));
            drop(closes);
            assert!(flight.join().unwrap().is_ok());
        });
    }
}

/// The crew reads of the damaged memory, and of the faults that were asked for.
///
/// [2: SYS-446 failure] [2: FPL-249]
#[test]
fn the_deck_tells_the_crew_of_a_damaged_memory() {
    for damaged in ["setup.json", "flight_plans.json"] {
        assert_eq!(told_with(damaged), ["COM1 TEMP", "DATA LOST"], "{damaged}");
    }
}

/// What the alerts say when this file is none, and one fault was asked for.
fn told_with(damaged: &str) -> Vec<&'static str> {
    const ALERTS: Act = Act::Softkey(12);
    let folder = Folder::new("flight-setup-told");
    std::fs::write(folder.file(damaged), "nothing").unwrap();
    let arguments = Arguments {
        memory: Some(folder.0.clone()),
        faults: Faults::of(|fault| fault.head == "COM1 TEMP"),
        ..arguments(([127, 0, 0, 1], 0).into())
    };
    let mut kept = Kept::read_blocking(&arguments).unwrap();
    let mut beside = deck_blocking(&arguments, &mut kept, Database::default());
    let mut aircraft = crate::demo::Aircraft::new();
    for turn in 0..100 {
        if turn == 90 {
            let on = Display::Flight;
            beside.take(Hand { on, act: ALERTS });
        }
        let turn = |pacer: &mut Pacer, events: &mut Events| aircraft.turn(&STEP, pacer, events);
        beside.go_on(turn).unwrap();
    }
    let shown = beside.left().unwrap().unit.shown();
    let all = shown.alerts().unwrap().all();
    let heads = all.filter_map(|came| match came {
        Came::Fault(fault) => Some(fault.head),
        _ => None,
    });
    heads.collect()
}

/// The message comes beside those of the faults that were asked for.
///
/// [2: SYS-446 failure]
#[test]
fn a_damaged_memory_is_a_fault_of_the_display() {
    let folder = Folder::new("flight-setup-damaged");
    let heads = |asked: Faults| {
        let kept = KeptSetup::read_blocking(Some(&folder.0));
        let all: Vec<_> = faults(asked, kept.is_lost())
            .iter()
            .map(|fault| fault.head)
            .collect();
        all
    };
    let asked = Faults::of(|fault| fault.head == "COM1 TEMP");
    assert_eq!(heads(asked), ["COM1 TEMP"]);
    let kept = folder.file("setup.json");
    std::fs::write(&kept, "no setup").unwrap();
    assert_eq!(heads(asked), ["COM1 TEMP", "DATA LOST"]);
    std::fs::write(&kept, "no setup").unwrap();
    assert_eq!(heads(Faults::NONE), ["DATA LOST"]);
}
