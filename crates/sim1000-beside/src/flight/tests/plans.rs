// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::waypoints::{until_it_is_there, work};
use super::*;
use crate::kept_plans::tests::{file, numbers_blocking, two};

/// Opens the page with the plans, and takes away the first.
const DELETE_THE_FIRST: [Act; 5] = [
    Act::FlightPlan,
    Act::SmallFms(2),
    Act::PushFms,
    Act::Softkey(9),
    Act::Enter,
];

/// The deck begins with the plans of the file, and the file has at the end what the crew has made of them.
///
/// [2: FPL-249]
#[test]
fn the_stored_plans_outlive_the_program() {
    let folder = Folder::new("flight-plans");
    std::fs::write(file(&folder), two()).unwrap();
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
        assert_eq!(numbers_blocking(&folder), [1, 99]);
        work(&pane, &DELETE_THE_FIRST);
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
    assert_eq!(numbers_blocking(&folder), [99]);
}
