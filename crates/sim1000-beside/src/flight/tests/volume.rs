// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const ACTUATORS: &str = "sim/cockpit2/radios/actuators";

/// A turn and a push of the knobs for the volume reach X-Plane, from either display. X-Plane has no switch for the
/// squelch, so that push writes nothing.
///
/// [2: CNS-005] [2: SYS-018] [2: SYS-019] [2: SYS-035]
#[test]
fn a_volume_that_is_turned_reaches_x_plane() {
    let mut stand_in = StandIn::start().unwrap();
    let [com, nav] = ["com1", "nav1"].map(|radio| format!("{ACTUATORS}/audio_volume_{radio}"));
    let letters = format!("{ACTUATORS}/audio_selection_nav1");
    stand_in.set(&com, 0.5);
    stand_in.set(&nav, 0.02);
    let arguments = arguments(stand_in.address());
    let pane = Pane::new(&Display::ALL);
    let work = |on, does| {
        let act = Act::Radios(does);
        pane.work(Hand { on, act });
    };
    std::thread::scope(|scope| {
        let closes = Closes(&pane);
        let flight = scope.spawn(|| fly_blocking(arguments, [Black, Black], &pane));
        let is_there = |stand_in: &mut StandIn| {
            assert_eq!(frames(stand_in, 1), []);
            matches!(pane.news(Display::Flight), News::Picture(_))
        };
        assert!((0..6_000).any(|_| is_there(&mut stand_in)));
        for (on, does, path, value) in [
            (
                Display::Flight,
                tuning::Hand::Volume(Kind::Com, 7),
                &com,
                0.57,
            ),
            // It goes no lower than silence.
            (
                Display::MultiFunction,
                tuning::Hand::Volume(Kind::Nav, -9),
                &nav,
                0.0,
            ),
            (
                Display::Flight,
                tuning::Hand::PushVolume(Kind::Nav),
                &letters,
                1.0,
            ),
            (
                Display::MultiFunction,
                tuning::Hand::PushVolume(Kind::Nav),
                &letters,
                0.0,
            ),
        ] {
            work(on, does);
            let one = (path.clone(), value);
            assert_eq!(until(&mut stand_in, &one), [one]);
            assert_eq!(frames(&mut stand_in, 100), [], "it is asked for once");
        }
        work(Display::Flight, tuning::Hand::PushVolume(Kind::Com));
        assert_eq!(frames(&mut stand_in, 100), []);
        drop(closes);
        assert!(flight.join().unwrap().is_ok());
    });
}
