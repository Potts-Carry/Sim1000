// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::navdata::WantedSurface;
use sim1000_avionics::setup::{Setup, TemperatureUnit, TimeFormat};

use super::waypoints::{until_it_is_there, work};
use super::*;
use crate::kept_setup::KeptSetup;

/// Opens the page, puts the cursor on the form of the time, which is universal, and chooses the one before.
const LOCAL: [Act; 6] = [
    Act::LargeFms(3),
    Act::SmallFms(3),
    Act::PushFms,
    Act::LargeFms(-60),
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
    let now = KeptSetup::read_blocking(Some(&folder.0));
    assert_eq!((now.begins(), now.is_lost()), (expected, false));
}

/// The message comes beside those of the faults that were asked for.
///
/// [2: SYS-446 failure]
#[test]
fn a_damaged_memory_is_a_fault_of_the_display() {
    let folder = Folder::new("flight-setup-damaged");
    let heads = |asked: Faults| {
        let kept = KeptSetup::read_blocking(Some(&folder.0));
        let all: Vec<_> = faults(asked, &kept)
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
