// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! From a control of the cockpit to what it does on this deck.

use cockpit_link::{Control, Movement, Place, Ring, TwoRings};
use sim1000_avionics::deck::Hand;
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;

/// What a hand in the cockpit does on this deck; none for a control or a movement that does nothing here
/// yet.
///
/// A softkey works when it is pressed, so its release and a long hold say nothing more. Both displays have
/// the same bezel, and each hand belongs to the display that it is on.
#[must_use]
pub fn hand(moved: &cockpit_link::Hand) -> Option<Hand> {
    let on = match moved.place {
        Place::LEFT => Display::Flight,
        Place::RIGHT => Display::MultiFunction,
        _ => return None,
    };
    let act = match (moved.control, moved.movement) {
        (Control::Softkey(slot), Movement::Press) => Act::Softkey(slot),
        (Control::Knob(TwoRings::SettingAndCourse, Ring::Large), Movement::Turn(clicks)) => {
            Act::AltimeterSetting(near(clicks))
        }
        (Control::Knob(TwoRings::Pages, ring), Movement::Turn(clicks)) => match ring {
            Ring::Large => Act::LargeFms(near(clicks)),
            Ring::Small => Act::SmallFms(near(clicks)),
        },
        _ => return None,
    };
    Some(Hand { on, act })
}

/// So many clicks, or as many as there can be in one movement.
fn near(clicks: i16) -> i8 {
    i8::try_from(clicks).unwrap_or(if clicks > 0 { i8::MAX } else { i8::MIN })
}

#[cfg(test)]
mod tests;
