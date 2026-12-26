// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const CODE: &str = "sim/cockpit2/radios/actuators/transponder_code";
const MODE: &str = "sim/cockpit2/radios/actuators/transponder_mode";
const IDENTIFY: &str = "sim/transponder/transponder_ident";

/// Mode, code and identification reach X-Plane by the softkeys, each once.
///
/// [2: SYS-203] [2: SYS-206]
#[test]
fn a_softkey_reaches_the_transponder_of_x_plane() {
    let mut stand_in = StandIn::start().unwrap();
    stand_in.set(CODE, 4_521.0);
    let arguments = arguments(stand_in.address());
    let pane = Pane::new(&Display::ALL);
    let press = |slot| {
        pane.work(Hand {
            on: Display::Flight,
            act: Act::Softkey(slot),
        });
    };
    std::thread::scope(|scope| {
        let closes = Closes(&pane);
        let flight = scope.spawn(|| fly_blocking(arguments, [Black, Black], &pane));
        let is_there = |stand_in: &mut StandIn| {
            assert_eq!(frames(stand_in, 1), []);
            matches!(pane.news(Display::Flight), News::Picture(_))
        };
        assert!((0..6_000).any(|_| is_there(&mut stand_in)));
        // The level of the transponder, and in it standby, the visual code twice, and altitude.
        press(8);
        assert_eq!(frames(&mut stand_in, 50), []);
        for (slot, path, value) in [
            (3, MODE, 1.0),
            (7, CODE, 1_200.0),
            (7, CODE, 4_521.0),
            (5, MODE, 3.0),
        ] {
            press(slot);
            let one = (path.to_owned(), value);
            assert_eq!(until(&mut stand_in, &one), [one]);
            assert_eq!(frames(&mut stand_in, 50), []);
        }
        assert!(stand_in.commands.is_empty());
        press(9);
        let ran = |stand_in: &mut StandIn| {
            assert_eq!(frames(stand_in, 1), []);
            !stand_in.commands.is_empty()
        };
        assert!((0..2_000).any(|_| ran(&mut stand_in)));
        assert_eq!(frames(&mut stand_in, 100), []);
        assert_eq!(stand_in.commands, [IDENTIFY]);
        drop(closes);
        assert!(flight.join().unwrap().is_ok());
    });
}
