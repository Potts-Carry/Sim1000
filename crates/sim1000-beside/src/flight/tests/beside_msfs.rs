// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The whole program beside a stand-in for Microsoft Flight Simulator.

use avionics_msfs::StandIn;

use super::*;

const STANDBY: &str = "COM_STBY_RADIO_SET_HZ";

/// Turns the tuning knob once and works the softkeys of the transponder. Says what was sent.
fn sent(writes: bool) -> Vec<(&'static str, u32)> {
    let mut stand_in = StandIn::start();
    let way = stand_in.way();
    let nowhere = ([127, 0, 0, 1], 9).into();
    let pane = Pane::new(&Display::ALL);
    let fly = |stand_in: &mut StandIn, frames: usize| {
        for _ in 0..frames {
            stand_in.fly(0.02);
            stand_in.send();
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    std::thread::scope(|scope| {
        let closes = Closes(&pane);
        let open = || msfs::Aircraft::behind(way, writes);
        let pace = Pace::new(PICTURE);
        let flight = scope
            .spawn(|| fly_beside_blocking(open, arguments(nowhere), [Black, Black], &pane, pace));
        // Before there is a picture there is no deck that takes a hand.
        assert!((0..6_000).any(|_| {
            fly(&mut stand_in, 1);
            matches!(pane.news(Display::Flight), News::Picture(_))
        }));
        fly(&mut stand_in, 100);
        assert_eq!(stand_in.events(), [], "no hand has moved");
        let large = Act::Radios(tuning::Hand::Large(Kind::Com, 1));
        for act in [large, Act::Softkey(8), Act::Softkey(3), Act::Softkey(7)] {
            pane.work(Hand {
                on: Display::Flight,
                act,
            });
            fly(&mut stand_in, 100);
        }
        drop(closes);
        assert!(flight.join().unwrap().is_ok());
    });
    let events = stand_in.events().into_iter();
    events.map(|event| (event.name, event.value)).collect()
}

/// Nothing is written to it unless that is asked for, and then a frequency alone.
#[test]
fn a_hand_reaches_the_radios_only_when_the_program_may_write() {
    assert_eq!(sent(false), []);
    assert_eq!(sent(true), [(STANDBY, 122_500_000)]);
}
