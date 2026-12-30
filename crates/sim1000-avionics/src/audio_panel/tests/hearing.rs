// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How loud each sound is at each place and in each ear. Who hears whom in the aircraft of this deck is a test of its
//! crate.

use super::super::hearing::{Alert, Ears, Headset, Heard, Sound, Wiring};
use super::*;

const OPEN: Wiring = Wiring {
    copilot_is_never_cut_off: true,
    passengers_hear_alerts: true,
};
const PLAIN: Headset = Headset {
    is_3d: false,
    is_swapped: false,
    is_mono: false,
};
const RADIOS: [Sound; 2] = [Sound::Com(FIRST), Sound::Com(SECOND)];
const ALERTS: [Alert; 4] = [
    Alert::Autopilot,
    Alert::Traffic,
    Alert::Altitude,
    Alert::Other,
];

const fn ears(left: f32, right: f32) -> Ears {
    Ears { left, right }
}

impl Cockpit {
    fn heard(&self, sound: Sound) -> Heard {
        self.panel().heard(sound, OPEN, [PLAIN; 2])
    }

    /// How loud each of these is from the speaker.
    fn speaker<const N: usize>(&self, sounds: [Sound; N]) -> [f32; N] {
        sounds.map(|sound| self.heard(sound).speaker)
    }

    /// How loud this is for the pilot, the copilot and the passengers, whose ears hear the same.
    fn places(&self, sound: Sound) -> [f32; 3] {
        let heard = self.heard(sound);
        [heard.pilot, heard.copilot, heard.passengers].map(|ears| {
            assert_eq!(ears.left, ears.right, "{sound:?}");
            ears.left
        })
    }
}

/// [2: CNS-145] [2: CNS-146] [2: CNS-147] [2: CNS-148] [2: CNS-216]
#[test]
fn two_radios_come_from_two_sides_and_nothing_else_does() {
    let three_d = Headset {
        is_3d: true,
        ..PLAIN
    };
    let swapped = Headset {
        is_swapped: true,
        ..three_d
    };
    let mono = Headset {
        is_mono: true,
        ..three_d
    };
    for mut cockpit in Cockpit::each() {
        let pilots = |cockpit: &Cockpit, sound, headsets| {
            let heard = cockpit.panel().heard(sound, OPEN, headsets);
            assert_eq!(
                heard.passengers,
                ears(heard.passengers.left, heard.passengers.left)
            );
            [heard.pilot, heard.copilot]
        };
        // One radio is in the middle.
        assert_eq!(
            pilots(&cockpit, RADIOS[0], [three_d; 2]),
            [ears(1.0, 1.0); 2]
        );
        assert_eq!(
            pilots(&cockpit, RADIOS[1], [three_d; 2]),
            [ears(0.0, 0.0); 2]
        );
        cockpit.press(Key::HearCom(SECOND));
        for (headset, first, second) in [
            (three_d, ears(1.0, 0.5), ears(0.5, 1.0)),
            (swapped, ears(0.5, 1.0), ears(1.0, 0.5)),
            (PLAIN, ears(1.0, 1.0), ears(1.0, 1.0)),
            (
                Headset {
                    is_swapped: true,
                    ..PLAIN
                },
                ears(1.0, 1.0),
                ears(1.0, 1.0),
            ),
            // The left channel, in both ears.
            (mono, ears(1.0, 1.0), ears(0.5, 0.5)),
        ] {
            // Each pilot has a headset with settings of its own.
            for (radio, its) in RADIOS.into_iter().zip([first, second]) {
                let middle = ears(1.0, 1.0);
                assert_eq!(
                    pilots(&cockpit, radio, [headset, PLAIN]),
                    [its, middle],
                    "{headset:?}"
                );
                assert_eq!(
                    pilots(&cockpit, radio, [PLAIN, headset]),
                    [middle, its],
                    "{headset:?}"
                );
            }
        }
        cockpit.press(Key::HearNav(FIRST));
        cockpit.press(Key::Marker);
        cockpit.go(&[Hand::Talk(Seat::Pilot), Hand::Talk(Seat::Copilot)]);
        let voices = Position::ALL.map(Sound::Voice);
        let others = ALERTS.map(Sound::Alert).into_iter().chain(voices);
        for sound in others.chain([Sound::Nav(FIRST), Sound::Marker]) {
            for one in pilots(&cockpit, sound, [three_d, swapped]) {
                assert_eq!(one.left, one.right, "{sound:?}");
                assert!(one.left > 0.0, "{sound:?}");
            }
        }
    }
}

/// Each at the volume that the knob gave it.
///
/// [2: CNS-021] [2: CNS-022] [2: CNS-026] [2: CNS-027]
#[test]
fn each_sound_has_its_key_and_its_volume() {
    for mut cockpit in Cockpit::each() {
        assert_eq!(cockpit.places(RADIOS[0]), [1.0; 3]);
        cockpit.press(Key::HearCom(FIRST));
        for (key, sound, share) in [
            (Key::HearCom(FIRST), Sound::Com(FIRST), 1.0),
            (Key::HearCom(SECOND), Sound::Com(SECOND), 1.0),
            (Key::HearNav(FIRST), Sound::Nav(FIRST), 1.0),
            (Key::HearNav(SECOND), Sound::Nav(SECOND), 1.0),
            (Key::Marker, Sound::Marker, 0.5),
            (
                Key::Extra(Extra::Telephone),
                Sound::Extra(Extra::Telephone),
                0.5,
            ),
            (Key::Extra(Extra::Music1), Sound::Extra(Extra::Music1), 0.5),
            (Key::Extra(Extra::Music2), Sound::Extra(Extra::Music2), 0.5),
        ] {
            assert_eq!(cockpit.places(sound), [0.0; 3], "{sound:?}");
            cockpit.press(key);
            assert_eq!(cockpit.places(sound), [share; 3], "{sound:?}");
        }
        for (key, sound) in [
            (Key::HearCom(SECOND), Sound::Com(SECOND)),
            (Key::HearNav(FIRST), Sound::Nav(FIRST)),
            (Key::HearNav(SECOND), Sound::Nav(SECOND)),
        ] {
            cockpit.press(key);
            assert_eq!(cockpit.places(sound), [0.0; 3], "{sound:?}");
            cockpit.press(key);
        }
        // The cursor: the intercom of the copilot, the speaker, the markers and the first source of music.
        cockpit.go(&[
            Hand::Large(2),
            Hand::Small(4),
            Hand::Large(2),
            Hand::Small(-5),
        ]);
        cockpit.go(&[
            Hand::Large(1),
            Hand::Small(6),
            Hand::Large(6),
            Hand::Small(-9),
        ]);
        assert_eq!(cockpit.places(Sound::Voice(PASSENGERS)), [0.5, 0.7, 0.5]);
        assert_eq!(cockpit.places(Sound::Marker), [0.8; 3]);
        assert_eq!(cockpit.places(Sound::Extra(Extra::Music1)), [0.05; 3]);
        assert_eq!(
            cockpit.places(RADIOS[0]),
            [1.0; 3],
            "the radio turns its volume itself"
        );
        assert_eq!(
            cockpit.speaker([RADIOS[0], Sound::Marker]),
            [0.25, 0.25 * 0.8]
        );
        // The recorder is heard while it plays.
        assert_eq!(cockpit.places(Sound::Recording), [0.0; 3]);
        cockpit.com(FIRST).receiving = Reading::told(true);
        cockpit.wait(Duration::from_secs(3));
        cockpit.com(FIRST).receiving = Reading::told(false);
        cockpit.go(&[]);
        cockpit.press(Key::Play);
        assert_eq!(cockpit.places(Sound::Recording), [1.0; 3]);
        assert_eq!(cockpit.speaker([Sound::Recording]), [0.25]);
    }
}

/// [2: CNS-184]
#[test]
fn what_is_given_out_does_not_ask_the_keys_of_the_intercom() {
    for mut cockpit in Cockpit::each() {
        let music = Sound::Extra(Extra::Music1);
        cockpit.press(Key::Extra(Extra::Music1));
        // Out of the mode the keys of the places work the intercom, and in it they give out.
        for position in Position::ALL {
            cockpit.press(Key::Intercom(position));
            assert_eq!(cockpit.places(music), [0.5; 3], "{position:?}");
        }
        cockpit.go(&[Hand::Push, Hand::Large(1)]);
        for (position, places) in [
            (COPILOT, [0.5, 0.0, 0.5]),
            (PILOT, [0.0, 0.0, 0.5]),
            (PASSENGERS, [0.0; 3]),
            (PILOT, [0.5, 0.0, 0.0]),
        ] {
            cockpit.press(Key::Intercom(position));
            assert_eq!(cockpit.places(music), places, "{position:?}");
            assert_eq!(cockpit.speaker([music]), [0.0]);
        }
        cockpit.go(&[Hand::Push]);
        for position in Position::ALL {
            cockpit.press(Key::Intercom(position));
            assert_eq!(cockpit.places(music), [0.5, 0.0, 0.0], "{position:?}");
        }
    }
}

/// [2: CNS-152] [2: CNS-153] [2: CNS-216]
#[test]
fn the_speaker_is_quiet_while_somebody_transmits_but_for_three_kinds_of_alerts() {
    for mut cockpit in Cockpit::each() {
        cockpit.press(Key::HearNav(FIRST));
        cockpit.press(Key::Marker);
        let radios = [
            RADIOS[0],
            Sound::Nav(FIRST),
            Sound::Marker,
            Sound::Alert(Alert::Other),
        ];
        let alerts = [ALERTS[0], ALERTS[1], ALERTS[2]].map(Sound::Alert);
        let loud = [0.5, 0.5, 0.25, 1.0];
        let all = |cockpit: &Cockpit| (cockpit.speaker(radios), cockpit.speaker(alerts));
        assert_eq!(all(&cockpit), (loud, [1.0; 3]));
        for seat in [Seat::Pilot, Seat::Copilot] {
            cockpit.go(&[Hand::Talk(seat)]);
            assert_eq!(all(&cockpit), ([0.0; 4], [1.0; 3]), "{seat:?}");
            // The headsets hear on.
            assert_eq!(cockpit.places(Sound::Nav(FIRST)), [1.0; 3]);
            // The radio of a stuck key stops, and then there is nothing to pick up.
            cockpit.wait(Duration::from_secs(35));
            assert_eq!(all(&cockpit), (loud, [1.0; 3]), "{seat:?}");
            cockpit.go(&[Hand::Hush(seat)]);
        }
        // Some simulators have the key and tell only of the radio.
        for which in [FIRST, SECOND] {
            cockpit.com(which).transmitting = Reading::told(true);
            cockpit.go(&[]);
            assert_eq!(all(&cockpit), ([0.0; 4], [1.0; 3]), "{which:?}");
            cockpit.com(which).transmitting = Reading::told(false);
            cockpit.go(&[]);
            assert_eq!(all(&cockpit), (loud, [1.0; 3]), "{which:?}");
        }
        cockpit.press(Key::Speaker);
        assert_eq!(all(&cockpit), ([0.0; 4], [1.0; 3]));
        // The volume of the speaker is not that of the alerts.
        cockpit.press(Key::Speaker);
        cockpit.go(&[Hand::Large(4), Hand::Small(-10)]);
        assert_eq!(all(&cockpit), ([0.0, 0.0, 0.0, 1.0], [1.0; 3]));
    }
}

/// The key is for the speaker alone, also for the alerts that it silences there.
#[test]
fn the_key_of_the_speaker_leaves_the_alerts_in_the_headsets() {
    for mut cockpit in Cockpit::each() {
        for speaker in [WHITE, None] {
            assert_eq!(cockpit.light(Lamp::Speaker), speaker);
            for alert in ALERTS {
                let heard = cockpit.places(Sound::Alert(alert));
                assert_eq!(heard, [1.0; 3], "{alert:?} {speaker:?}");
            }
            cockpit.press(Key::Speaker);
        }
    }
}

/// [2: CNS-216]
#[test]
fn a_pilot_who_talks_on_a_radio_or_to_the_passengers_hears_the_own_voice() {
    for mut cockpit in Cockpit::each() {
        let own = [Sound::Voice(PILOT), Sound::Voice(COPILOT)];
        let hears = |cockpit: &Cockpit| {
            let [pilot, copilot] = own.map(|voice| cockpit.places(voice));
            [pilot[0], copilot[1]]
        };
        cockpit.go(&[Hand::Small(6)]);
        for is_address in [false, true] {
            assert_eq!(hears(&cockpit), [0.0, 0.0]);
            cockpit.go(&[Hand::Talk(Seat::Pilot)]);
            assert_eq!(hears(&cockpit), [0.8, 0.0]);
            // The voice comes from the speaker only when it is for the passengers, also with the speaker off.
            let shares = if is_address { [1.0, 0.0] } else { [0.0; 2] };
            assert_eq!(cockpit.speaker(own), shares);
            cockpit.go(&[Hand::Hush(Seat::Pilot), Hand::Talk(Seat::Copilot)]);
            assert_eq!(hears(&cockpit), [0.0, 0.5]);
            assert_eq!(
                cockpit.speaker(own),
                if is_address { [0.0, 1.0] } else { [0.0; 2] }
            );
            assert_eq!(cockpit.speaker([RADIOS[0]]), [0.0]);
            cockpit.go(&[Hand::Hush(Seat::Copilot)]);
            cockpit.press(Key::Speaker);
            cockpit.hold(Key::Speaker, HELD);
        }
    }
}

/// The simulator may have the microphones on no radio. Who holds the key then is not on the air.
#[test]
fn a_key_for_talking_that_reaches_no_radio_leaves_the_speaker_on() {
    for mut cockpit in Cockpit::each() {
        for which in [FIRST, SECOND] {
            cockpit.com(which).selected_to_transmit = Reading::told(false);
        }
        cockpit.go(&[]);
        assert_eq!(cockpit.panel().talks_on(), [false; 2]);
        cockpit.press(Key::HearCom(FIRST));
        cockpit.go(&[Hand::Talk(Seat::Pilot)]);
        assert_eq!(cockpit.speaker([RADIOS[0]]), [0.5]);
        assert_eq!(cockpit.places(Sound::Voice(PILOT))[0], 0.0);
    }
}

/// [2: CNS-189]
#[test]
fn a_panel_that_does_not_work_leaves_the_pilot_the_first_radio_alone() {
    for mut cockpit in Cockpit::each() {
        cockpit.press(Key::Talk(SECOND));
        cockpit.press(Key::HearNav(FIRST));
        cockpit.press(Key::Marker);
        cockpit.press(Key::Extra(Extra::Music1));
        cockpit.fault = Some(FaultKind::Hardware);
        cockpit.go(&[Hand::Talk(Seat::Pilot)]);
        assert!(cockpit.panel().transmits(FIRST));
        assert_eq!(cockpit.places(RADIOS[0]), [1.0, 0.0, 0.0]);
        assert_eq!(cockpit.speaker([RADIOS[0]]), [0.0]);
        let voices = Position::ALL.map(Sound::Voice).into_iter();
        for sound in voices.chain(ALERTS.map(Sound::Alert)).chain([
            RADIOS[1],
            Sound::Nav(FIRST),
            Sound::Marker,
            Sound::Recording,
            Sound::Extra(Extra::Music1),
        ]) {
            assert_eq!(cockpit.heard(sound), Heard::default(), "{sound:?}");
        }
    }
}

/// [2: CNS-217]
#[test]
fn an_aircraft_may_cut_off_the_copilot_and_keep_the_alerts_from_the_passengers() {
    let closed = Wiring {
        copilot_is_never_cut_off: false,
        passengers_hear_alerts: false,
    };
    for mut cockpit in Cockpit::each() {
        for is_on in [true, false, true] {
            for (wiring, copilot, alerts) in [
                (OPEN, true, true),
                (closed, false, false),
                (
                    Wiring {
                        copilot_is_never_cut_off: true,
                        ..closed
                    },
                    true,
                    false,
                ),
                (
                    Wiring {
                        passengers_hear_alerts: true,
                        ..closed
                    },
                    false,
                    true,
                ),
            ] {
                let hears = |sound| {
                    let heard = cockpit.panel().heard(sound, wiring, [PLAIN; 2]);
                    [heard.pilot, heard.copilot, heard.passengers].map(|ears| ears.left > 0.0)
                };
                assert_eq!(
                    hears(RADIOS[0]),
                    [true, copilot || is_on, true],
                    "{wiring:?}"
                );
                let alert = Sound::Alert(Alert::Other);
                assert_eq!(hears(alert), [true, copilot || is_on, alerts], "{wiring:?}");
            }
            cockpit.press(Key::Intercom(COPILOT));
        }
    }
}
