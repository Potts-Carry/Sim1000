// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew hears of the altitudes that it has set.

use super::altitude_without_pfd::{BOTH, DARK, NEITHER, OTHER_DARK, step};
use super::*;
use crate::chimes::Sounds;
use crate::voices::Saying;

/// Opens the window and sets the minimum altitude to 1200 feet.
const A_MINIMUM: [Act; 5] = [
    Act::Softkey(10),
    Act::LargeFms(8),
    Act::SmallFms(1),
    Act::Enter,
    Act::SmallFms(120),
];

impl Flight {
    /// Goes on by a step at this altitude in feet, and tells whether the tone and the voice are heard.
    fn hears(&mut self, altitude: f64) -> (bool, bool) {
        self.says.altitude_ft = Some(altitude);
        self.step();
        let Sounds {
            chime,
            altitude_tone,
            autopilot_tone,
            says,
        } = self.deck.sounds();
        assert_eq!((chime, autopilot_tone), (None, None));
        assert!(says.is_none_or(|says| says == Saying::Minimums));
        (altitude_tone, says.is_some())
    }
}

/// At the selected altitude of 3500 feet, on the way down, with a minimum altitude of 1200 feet.
fn at_the_selected_altitude() -> Flight {
    let mut flight = Flight::new(&[&two_points]);
    flight.says.altitude_ft = Some(3_500.0);
    flight.work(&A_MINIMUM);
    flight.work(&[Act::SmallAltitude(1), Act::SmallAltitude(-1)]);
    assert_eq!(flight.hears(3_500.0), (false, false));
    flight
}

/// [2: ANN-048] [2: PFD-176] [2: PFD-192]
#[test]
fn the_tone_and_the_voice_are_heard_in_one_step_each() {
    let mut flight = at_the_selected_altitude();
    let heard = [3_290.0, 3_290.0, 1_201.0, 1_199.0, 1_199.0].map(|feet| flight.hears(feet));
    assert_eq!(
        heard,
        [
            (true, false),
            (false, false),
            (false, false),
            (false, true),
            (false, false),
        ]
    );
}

/// While the simulation stands still nobody hears anything, nor while neither display works. One is enough.
///
/// [2: PFD-268 failure]
#[test]
fn a_pause_and_two_dark_displays_are_silent() {
    let mut flight = at_the_selected_altitude();
    assert_eq!(flight.hears(3_290.0), (true, false));
    flight.deck.pause();
    assert_eq!(flight.deck.sounds(), Sounds::default());
    for (power, is_heard) in [
        (BOTH, true),
        (DARK, true),
        (OTHER_DARK, true),
        (NEITHER, false),
    ] {
        let mut flight = at_the_selected_altitude();
        step(&mut flight, Some(3_290.0), power, &[]);
        assert_eq!(flight.deck.sounds().altitude_tone, is_heard, "{power:?}");
        for feet in [1_201.0, 1_199.0] {
            step(&mut flight, Some(feet), power, &[]);
        }
        let says = is_heard.then_some(Saying::Minimums);
        assert_eq!(flight.deck.sounds().says, says, "{power:?}");
    }
}

/// A host may ask again when it has told the event.
///
/// [2: PFD-268 failure]
#[test]
fn what_sounds_once_is_over_with_an_event() {
    use avionics_base::step::{Happening, Of};
    let mut flight = at_the_selected_altitude();
    flight.hears(3_290.0);
    assert_eq!(flight.hears(1_100.0), (false, true));
    let event = flight
        .events
        .happen(flight.now, Of::Deck, Happening::Rewind);
    flight.deck.hear(&event).unwrap();
    assert_eq!(flight.deck.sounds(), Sounds::default());
    assert_eq!(flight.hears(1_100.0), (false, false));
}
