// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! From a key or a ring of the audio panel to what it does there.

use cockpit_link::{Control, Key as Named, Movement, Ring, TwoRings};
use sim1000_avionics::audio_panel::{Extra, Hand, Key, Position};
use sim1000_avionics::radios::Which;
use sim1000_avionics::unit::Act;

use super::near;

/// What a hand on the panel does. How long a key is held the deck finds out by its own clock, so that a
/// simulator's word for that says nothing. The red key is not the panel's: it works for the displays.
pub(super) fn act(control: Control, movement: Movement) -> Option<Act> {
    let hand = match (control, movement) {
        (Control::Key(Named::Backup), Movement::Press) => return Some(Act::DisplayBackup),
        (Control::Key(key), Movement::Press) => Hand::Press(its(key)?),
        (Control::Key(key), Movement::Release) => Hand::Release(its(key)?),
        (Control::Knob(TwoRings::Audio, Ring::Large), Movement::Turn(clicks)) => {
            Hand::Large(near(clicks))
        }
        (Control::Knob(TwoRings::Audio, Ring::Small), Movement::Turn(clicks)) => {
            Hand::Small(near(clicks))
        }
        (Control::Knob(TwoRings::Audio, _), Movement::Press) => Hand::Push,
        _ => return None,
    };
    Some(Act::Audio(hand))
}

/// The key as the deck knows it. This panel has none for a third radio but the microphone, none for distances or a
/// direction finder, and none that is only for talking to the passengers or for the frequency of the radio in use.
const fn its(key: Named) -> Option<Key> {
    Some(match key {
        Named::MicCom1 => Key::Talk(Which::First),
        Named::MicCom2 => Key::Talk(Which::Second),
        Named::MicCom3 => Key::TalkAuxiliary,
        Named::HearCom1 => Key::HearCom(Which::First),
        Named::HearCom2 => Key::HearCom(Which::Second),
        Named::HearAuxiliary => Key::HearAuxiliary,
        Named::HearNav1 => Key::HearNav(Which::First),
        Named::HearNav2 => Key::HearNav(Which::Second),
        Named::IntercomPilot => Key::Intercom(Position::Pilot),
        Named::IntercomCopilot => Key::Intercom(Position::Copilot),
        Named::IntercomPassengers => Key::Intercom(Position::Passengers),
        Named::Telephone => Key::Extra(Extra::Telephone),
        Named::Music1 => Key::Extra(Extra::Music1),
        Named::Music2 => Key::Extra(Extra::Music2),
        Named::Speaker => Key::Speaker,
        Named::Marker => Key::Marker,
        Named::MarkerSensitivity => Key::Sensitivity,
        Named::Play => Key::Play,
        Named::Squelch => Key::ManualSquelch,
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
