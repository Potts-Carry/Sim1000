// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::Readings;
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::{STEP, Time};
use sim1000_avionics::audio_panel::hearing::{Alert, Headset, Sound};
use sim1000_avionics::audio_panel::lamps::Lamp;
use sim1000_avionics::audio_panel::{AudioPanel, Hand, Key, Position};
use sim1000_avionics::deck::{self, Deck};
use sim1000_avionics::radios::Which;
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;

use super::HEARING;

const PILOT: Position = Position::Pilot;
const COPILOT: Position = Position::Copilot;
const PASSENGERS: Position = Position::Passengers;

type Places = &'static [Position];

/// The keys of the intercom that are lit; whom the pilot, the copilot and the passengers hear; and whether the
/// passengers hear the radios and the alerts: 02177-03b#s4-5-intercom.
const TABLE: [(Places, [Places; 3], bool); 8] = [
    (&[], [&[], &[], &[PASSENGERS]], false),
    (&[PILOT], [&[], &[], &[PASSENGERS]], false),
    (&[COPILOT], [&[], &[], &[PASSENGERS]], false),
    (&[PASSENGERS], [&[], &[], &[PASSENGERS]], true),
    (
        &[PILOT, COPILOT],
        [&[COPILOT], &[PILOT], &[PASSENGERS]],
        false,
    ),
    (
        &[COPILOT, PASSENGERS],
        [&[], &[PASSENGERS], &[COPILOT, PASSENGERS]],
        true,
    ),
    (
        &[PILOT, PASSENGERS],
        [&[PASSENGERS], &[], &[PILOT, PASSENGERS]],
        true,
    ),
    (
        &Position::ALL,
        [&[COPILOT, PASSENGERS], &[PILOT, PASSENGERS], &Position::ALL],
        true,
    ),
];

/// A panel on which the keys of the intercom have been pressed until these are lit.
fn with_lit(lit: &[Position]) -> AudioPanel {
    let mut deck = Box::<Deck>::default();
    let now = Time::START.after(STEP);
    let hands: Vec<_> = Position::ALL
        .into_iter()
        .filter(|position| !lit.contains(position))
        .map(Key::Intercom)
        .flat_map(|key| [Hand::Press(key), Hand::Release(key)])
        .map(|hand| deck::Hand {
            on: Display::Flight,
            act: Act::Audio(hand),
        })
        .collect();
    let handed = HandedOver::new(Events::new().last(), &Readings::NONE);
    deck.step(now, handed, &hands, &EmptyNavDb).unwrap();
    let panel = *deck.audio_panel();
    for position in Position::ALL {
        let light = panel.light(Lamp::Intercom(position));
        assert_eq!(light.is_some(), lit.contains(&position));
    }
    panel
}

/// Whether the pilot, the copilot and the passengers hear this.
fn hears(panel: &AudioPanel, sound: Sound) -> [bool; 3] {
    let heard = panel.heard(sound, HEARING, [Headset::default(); 2]);
    [heard.pilot, heard.copilot, heard.passengers].map(|ears| {
        assert_eq!(ears.left > 0.0, ears.right > 0.0);
        ears.left > 0.0
    })
}

/// [2: CNS-156] [2: CNS-157] [2: CNS-158] [2: CNS-159] [2: CNS-160] [2: CNS-161] [2: CNS-162] [2: CNS-163]
/// [2: CNS-164] [2: CNS-165] [2: CNS-166]
#[test]
fn each_place_hears_what_the_lit_keys_of_the_intercom_give_it_and_nothing_else() {
    for (lit, places, is_shared) in TABLE {
        let panel = with_lit(lit);
        for from in Position::ALL {
            let expected = places.map(|heard| heard.contains(&from));
            assert_eq!(
                hears(&panel, Sound::Voice(from)),
                expected,
                "{lit:?}: {from:?}"
            );
        }
        let radio = Sound::Com(Which::First);
        assert_eq!(hears(&panel, radio), [true, true, is_shared], "{lit:?}");
        for alert in [
            Alert::Autopilot,
            Alert::Traffic,
            Alert::Altitude,
            Alert::Other,
        ] {
            let heard = hears(&panel, Sound::Alert(alert));
            assert_eq!(heard, [true, true, is_shared], "{lit:?}: {alert:?}");
        }
        // Nobody listens to these.
        for sound in [
            Sound::Com(Which::Second),
            Sound::Nav(Which::First),
            Sound::Marker,
        ] {
            assert_eq!(hears(&panel, sound), [false; 3], "{lit:?}: {sound:?}");
        }
    }
    // The table has each of the eight ways in which three keys are lit.
    for (at, (lit, ..)) in TABLE.iter().enumerate() {
        assert!(TABLE.iter().skip(at + 1).all(|(other, ..)| other != lit));
    }
}
