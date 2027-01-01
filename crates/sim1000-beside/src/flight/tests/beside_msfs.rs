// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The whole program beside a stand-in for Microsoft Flight Simulator.

use avionics_msfs::StandIn;

use super::*;

/// Whatever the crew does, the simulator hears nothing of it: not of a frequency, of a volume or of the
/// transponder.
#[test]
fn no_hand_reaches_the_simulator() {
    let mut stand_in = StandIn::start();
    let aircraft = msfs::Aircraft::behind(stand_in.way()).unwrap();
    let arguments = arguments(([127, 0, 0, 1], 9).into());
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
        let flight = scope.spawn(|| {
            fly_in_blocking(
                aircraft,
                arguments,
                [Black, Black],
                &pane,
                Database::default(),
                Pace::new(PICTURE),
                None,
            )
        });
        // Before there is a picture there is no deck that takes a hand.
        assert!((0..6_000).any(|_| {
            fly(&mut stand_in, 1);
            matches!(pane.news(Display::Flight), News::Picture(_))
        }));
        for act in [
            Act::Radios(tuning::Hand::Large(Kind::Com, 1)),
            Act::Radios(tuning::Hand::Press(Kind::Com)),
            Act::Radios(tuning::Hand::Release(Kind::Com)),
            Act::Radios(tuning::Hand::Small(Kind::Nav, 1)),
            Act::Radios(tuning::Hand::Volume(Kind::Com, 3)),
            Act::Radios(tuning::Hand::PushVolume(Kind::Nav)),
            // The level of the transponder, and in it standby and the visual code.
            Act::Softkey(8),
            Act::Softkey(3),
            Act::Softkey(7),
        ] {
            pane.work(Hand {
                on: Display::Flight,
                act,
            });
            fly(&mut stand_in, 50);
        }
        drop(closes);
        assert!(flight.join().unwrap().is_ok());
    });
    assert_eq!(stand_in.events(), []);
}
