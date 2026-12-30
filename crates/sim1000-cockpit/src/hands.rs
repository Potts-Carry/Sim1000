// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! From a control of the cockpit to what it does on this deck.

mod audio;

use cockpit_link::{Control, Direction, Key, Movement, Place, Ring, TwoRings};
use sim1000_avionics::autopilot::AutopilotKey;
use sim1000_avionics::deck::Hand;
use sim1000_avionics::map::Toward;
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::tuning::{self, Kind};
use sim1000_avionics::unit::Act;

/// What a hand in the cockpit does on this deck; none for a control or a movement that does nothing here
/// yet.
///
/// A softkey works when it is pressed, so its release and a long hold say nothing more. Both displays have
/// the same bezel, and each hand belongs to the display that it is on. The keys of the audio panel are on neither, and
/// the red one there works for both.
#[must_use]
pub fn hand(moved: &cockpit_link::Hand) -> Option<Hand> {
    if moved.place == Place::AUDIO {
        let act = audio::act(moved.control, moved.movement)?;
        let on = Display::Flight;
        return Some(Hand { on, act });
    }
    let on = match moved.place {
        Place::LEFT => Display::Flight,
        Place::RIGHT => Display::MultiFunction,
        _ => return None,
    };
    let act = match (moved.control, moved.movement) {
        (Control::Softkey(slot), Movement::Press) => Act::Softkey(slot),
        (Control::Knob(TwoRings::SettingAndCourse, ring), Movement::Turn(clicks)) => match ring {
            Ring::Large => Act::AltimeterSetting(near(clicks)),
            Ring::Small => Act::SelectedCourse(near(clicks)),
        },
        (Control::Knob(TwoRings::SettingAndCourse, _), Movement::Press) => Act::PushCourse,
        (Control::Key(Key::Heading), Movement::Turn(clicks)) => Act::SelectedHeading(near(clicks)),
        (Control::Key(Key::Heading), Movement::Press) => Act::PushHeading,
        (Control::Knob(TwoRings::Altitude, ring), Movement::Turn(clicks)) => match ring {
            Ring::Large => Act::LargeAltitude(near(clicks)),
            Ring::Small => Act::SmallAltitude(near(clicks)),
        },
        (Control::Knob(TwoRings::Pages, ring), Movement::Turn(clicks)) => match ring {
            Ring::Large => Act::LargeFms(near(clicks)),
            Ring::Small => Act::SmallFms(near(clicks)),
        },
        (Control::Knob(TwoRings::Pages, _), Movement::Press) => Act::PushFms,
        (Control::Key(Key::Stick), Movement::Turn(clicks)) => Act::Range(near(clicks)),
        (Control::Key(Key::Stick), Movement::Press) => Act::PushStick,
        (Control::Key(Key::Stick), Movement::Tilt(side)) => Act::TiltStick(toward(side)),
        (Control::Key(Key::Stick), Movement::Release) => Act::ReleaseStick,
        (Control::Key(Key::Enter), Movement::Press) => Act::Enter,
        (Control::Key(Key::Menu), Movement::Press) => Act::Menu,
        (Control::Key(Key::FlightPlan), Movement::Press) => Act::FlightPlan,
        (Control::Key(Key::DirectTo), Movement::Press) => Act::DirectTo,
        (Control::Key(Key::Procedures), Movement::Press) => Act::Procedures,
        (Control::Key(Key::Clear), Movement::Press) => Act::Clear,
        (Control::Key(Key::Clear), Movement::Release) => Act::ClearReleased,
        (Control::Key(key), Movement::Press) if let Some(key) = autopilot(key) => {
            Act::Autopilot(key)
        }
        (control, movement) => Act::Radios(radios(control, movement)?),
    };
    Some(Hand { on, act })
}

/// The same side for the deck.
const fn toward(side: Direction) -> Toward {
    let (right, up) = match side {
        Direction::Up => (0, 1),
        Direction::UpRight => (1, 1),
        Direction::Right => (1, 0),
        Direction::DownRight => (1, -1),
        Direction::Down => (0, -1),
        Direction::DownLeft => (-1, -1),
        Direction::Left => (-1, 0),
        Direction::UpLeft => (-1, 1),
    };
    Toward { right, up }
}

/// Which key for the autopilot this is.
const fn autopilot(key: Key) -> Option<AutopilotKey> {
    Some(match key {
        Key::Autopilot => AutopilotKey::Autopilot,
        Key::Director => AutopilotKey::Director,
        Key::HeadingMode => AutopilotKey::Heading,
        Key::AltitudeMode => AutopilotKey::Altitude,
        Key::NavMode => AutopilotKey::Navigation,
        Key::VerticalNavMode => AutopilotKey::VerticalNavigation,
        Key::ApproachMode => AutopilotKey::Approach,
        Key::BackCourseMode => AutopilotKey::BackCourse,
        Key::VerticalSpeedMode => AutopilotKey::VerticalSpeed,
        Key::NoseUp => AutopilotKey::NoseUp,
        Key::AirspeedMode => AutopilotKey::LevelChange,
        Key::NoseDown => AutopilotKey::NoseDown,
        _ => return None,
    })
}

/// What it does to the radios. How long the transfer key is held the deck finds out by its own clock, so
/// that a simulator's word for that says nothing.
fn radios(control: Control, movement: Movement) -> Option<tuning::Hand> {
    let kind = match control {
        Control::Knob(TwoRings::Com, _) | Control::Key(Key::ComTransfer | Key::ComVolume) => {
            Kind::Com
        }
        Control::Knob(TwoRings::Nav, _) | Control::Key(Key::NavTransfer | Key::NavVolume) => {
            Kind::Nav
        }
        _ => return None,
    };
    Some(match (control, movement) {
        (Control::Knob(_, Ring::Large), Movement::Turn(clicks)) => {
            tuning::Hand::Large(kind, near(clicks))
        }
        (Control::Knob(_, Ring::Small), Movement::Turn(clicks)) => {
            tuning::Hand::Small(kind, near(clicks))
        }
        (Control::Knob(..), Movement::Press) => tuning::Hand::Push(kind),
        (Control::Key(Key::ComVolume | Key::NavVolume), Movement::Turn(clicks)) => {
            tuning::Hand::Volume(kind, near(clicks))
        }
        (Control::Key(Key::ComVolume | Key::NavVolume), Movement::Press) => {
            tuning::Hand::PushVolume(kind)
        }
        (Control::Key(Key::ComTransfer | Key::NavTransfer), Movement::Press) => {
            tuning::Hand::Press(kind)
        }
        (Control::Key(Key::ComTransfer | Key::NavTransfer), Movement::Release) => {
            tuning::Hand::Release(kind)
        }
        _ => return None,
    })
}

/// So many clicks, or as many as there can be in one movement.
fn near(clicks: i16) -> i8 {
    i8::try_from(clicks).unwrap_or(if clicks > 0 { i8::MAX } else { i8::MIN })
}

#[cfg(test)]
mod tests;
