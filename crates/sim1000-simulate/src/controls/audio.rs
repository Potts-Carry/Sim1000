// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The audio panel in the cockpit of the simulator: its keys, its knob and its lamps.
//!
//! Not here yet: its place in the model of the aircraft, without which nobody sees or reaches it; the bar of the level,
//! which is no lamp; and what is heard, for which the simulator offers nothing.

use avionics_simulate::{Fitted, FittedLamp};
use cockpit_link::Way::{Press, Turn};
use cockpit_link::{Control, Key, Part, Place, Ring, TwoRings, Way};
use sim_avionics_bay::LampLight;
use sim1000_avionics::audio_panel::lamps::{COUNT, Colour, Lamp};
use sim1000_avionics::audio_panel::{AudioPanel, Extra, Position};
use sim1000_avionics::radios::Which;

/// What the model of a cockpit calls the panel.
pub(crate) const AUDIO: &str = "audio_panel";

/// The light of a blue lamp, as linear red, green and blue. Basis: assumed.
const BLUE: [f32; 3] = [0.02, 0.2, 1.0];

/// Its keys and its knob, with what a person calls them.
const CONTROLS: [(Control, Way, &str); 23] = [
    (Control::Key(Key::MicCom1), Press, "COM1 MIC key"),
    (Control::Key(Key::HearCom1), Press, "COM1 key"),
    (Control::Key(Key::MicCom2), Press, "COM2 MIC key"),
    (Control::Key(Key::HearCom2), Press, "COM2 key"),
    (Control::Key(Key::MicCom3), Press, "AUX MIC key"),
    (Control::Key(Key::HearAuxiliary), Press, "AUX key"),
    (Control::Key(Key::HearNav1), Press, "NAV1 key"),
    (Control::Key(Key::HearNav2), Press, "NAV2 key"),
    (Control::Key(Key::IntercomPilot), Press, "PILOT ICS key"),
    (Control::Key(Key::IntercomCopilot), Press, "COPLT ICS key"),
    (Control::Key(Key::IntercomPassengers), Press, "PASS ICS key"),
    (Control::Key(Key::Telephone), Press, "TEL key"),
    (Control::Key(Key::Music1), Press, "MUS1 key"),
    (Control::Key(Key::Music2), Press, "MUS2 key"),
    (Control::Key(Key::Speaker), Press, "SPKR/PA key"),
    (Control::Key(Key::Marker), Press, "MKR/MUTE key"),
    (Control::Key(Key::MarkerSensitivity), Press, "HI SENS key"),
    (Control::Key(Key::Play), Press, "PLAY key"),
    (Control::Key(Key::Squelch), Press, "MAN SQ key"),
    (Control::Key(Key::Backup), Press, "DISPLAY BACKUP button"),
    (
        Control::Knob(TwoRings::Audio, Ring::Large),
        Turn,
        "CRSR knob",
    ),
    (
        Control::Knob(TwoRings::Audio, Ring::Small),
        Turn,
        "VOL/SQ knob",
    ),
    (
        Control::Knob(TwoRings::Audio, Ring::Small),
        Press,
        "VOL/SQ knob, push",
    ),
];

/// Its lamps, in the order in which their light is told.
pub(crate) const LAMPS: [FittedLamp<Lamp>; COUNT] = [
    FittedLamp::beside(Lamp::Talk(Which::First), Key::MicCom1, "COM1 MIC lamp"),
    FittedLamp::beside(Lamp::Talk(Which::Second), Key::MicCom2, "COM2 MIC lamp"),
    FittedLamp::beside(Lamp::HearCom(Which::First), Key::HearCom1, "COM1 lamp"),
    FittedLamp::beside(Lamp::HearCom(Which::Second), Key::HearCom2, "COM2 lamp"),
    FittedLamp::beside(Lamp::HearNav(Which::First), Key::HearNav1, "NAV1 lamp"),
    FittedLamp::beside(Lamp::HearNav(Which::Second), Key::HearNav2, "NAV2 lamp"),
    FittedLamp::beside(
        Lamp::Intercom(Position::Pilot),
        Key::IntercomPilot,
        "PILOT ICS lamp",
    ),
    FittedLamp::beside(
        Lamp::Intercom(Position::Copilot),
        Key::IntercomCopilot,
        "COPLT ICS lamp",
    ),
    FittedLamp::beside(
        Lamp::Intercom(Position::Passengers),
        Key::IntercomPassengers,
        "PASS ICS lamp",
    ),
    FittedLamp::beside(Lamp::Extra(Extra::Telephone), Key::Telephone, "TEL lamp"),
    FittedLamp::beside(Lamp::Extra(Extra::Music1), Key::Music1, "MUS1 lamp"),
    FittedLamp::beside(Lamp::Extra(Extra::Music2), Key::Music2, "MUS2 lamp"),
    FittedLamp::beside(Lamp::Speaker, Key::Speaker, "SPKR lamp"),
    FittedLamp::beside(Lamp::Address, Key::Address, "PA lamp"),
    FittedLamp::beside(Lamp::Marker, Key::Marker, "MKR/MUTE lamp"),
    FittedLamp::beside(Lamp::Sensitivity, Key::MarkerSensitivity, "HI SENS lamp"),
    FittedLamp::beside(Lamp::Play, Key::Play, "PLAY lamp"),
    FittedLamp::beside(Lamp::ManualSquelch, Key::Squelch, "MAN SQ lamp"),
    FittedLamp::called(Lamp::Volume, "volume", "VOL lamp"),
    FittedLamp::called(Lamp::Squelch, "squelch_level", "SQ lamp"),
];

/// Its keys and its knob for the simulator.
pub(crate) fn fitted() -> impl Iterator<Item = Fitted> {
    let controls = CONTROLS.into_iter();
    controls
        .map(|(control, way, label)| Fitted::new(Place::AUDIO, AUDIO, Part { control, way }, label))
}

/// How each of the [`LAMPS`] of `panel` is lit after its last step.
pub(crate) fn lights(panel: &AudioPanel) -> [LampLight; COUNT] {
    let lamps = panel.lamps(1.0);
    LAMPS.map(|fitted| {
        let lamp = fitted.lamp();
        let white = LampLight::white(f64::from(lamps.brightness(lamp)));
        match panel.light(lamp).map(|light| light.colour) {
            Some(Colour::Blue) => LampLight {
                colour: BLUE,
                ..white
            },
            Some(Colour::White) | None => white,
        }
    })
}
