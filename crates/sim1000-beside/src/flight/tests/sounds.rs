// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

/// What the oil pressure of X-Plane is.
const OIL: &str = "sim/cockpit2/engine/indicators/oil_pressure_psi[0]";

/// The pressure of the oil goes in the flight, and the programs of the computer get the chime of a warning.
///
/// [2: ANN-355]
#[cfg(unix)]
#[test]
fn a_warning_in_the_flight_is_heard() {
    let folder = Folder::new("flight-sounds");
    let heard = folder.file("heard");
    let speaker = Speaker::writing_blocking(&heard);
    let mut stand_in = StandIn::start().unwrap();
    let arguments = arguments(stand_in.address());
    let pane = Pane::new(&Display::ALL);
    let mut kept = Kept::read_blocking(&arguments).unwrap();
    let mut serving = Serving::new(arguments.cockpit, [Black, Black], || {}).unwrap();
    let xplane = xplane::Aircraft::open(arguments.xplane).unwrap();
    let pace = Pace::new(PICTURE);
    std::thread::scope(|scope| {
        let closes = Closes(&pane);
        let out = cabin(&pane, speaker);
        let flight = scope.spawn(|| {
            go_on_blocking(
                xplane,
                &mut serving,
                &mut kept,
                out,
                &mut FlightData::default(),
                pace,
                None,
            )
        });
        waypoints::until_it_is_there(&mut stand_in, &pane);
        frames(&mut stand_in, 50);
        assert!(!heard.exists());
        stand_in.set(OIL, 0.0);
        assert!((0..6_000).any(|_| {
            frames(&mut stand_in, 1);
            heard.exists()
        }));
        drop(closes);
        assert!(flight.join().unwrap().is_ok());
    });
    let text = std::fs::read_to_string(&heard).unwrap();
    assert!(
        text.lines().all(|line| line.ends_with("warning.wav")),
        "{text}"
    );
}
