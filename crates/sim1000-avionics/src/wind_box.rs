// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The wind: in which of its three forms the crew wants it, and what the display works out of the motion
//! through the air and over the ground.

use avionics_base::laws;
use avionics_base::readings::{Bearing, Knots, Reading};

use crate::dead_reckoning::Placed;
use crate::softkeys::levels::KeyState;

/// The level of its softkeys, and the key there that takes the box away.
const LEVEL: &str = "Wind";
const OFF: &str = "Off";
/// The keys of the three forms.
const FORMS: [(&str, Form); 3] = [
    ("Option 1", Form::Parts),
    ("Option 2", Form::Speed),
    ("Option 3", Form::Whole),
];

/// How the wind is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Form {
    /// Its part along the nose and the one across, each with an arrow.
    Parts,
    /// One arrow, and the speed.
    Speed,
    /// The same with the direction from which it comes.
    Whole,
}

/// The wind.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wind {
    /// The direction from which it comes, against the same north as the heading.
    pub from: Bearing,
    /// How fast it is.
    pub speed: Knots,
    /// How fast it carries the aircraft ahead; below zero it blows against the nose.
    pub ahead: Knots,
    /// How fast it carries the aircraft to the right.
    pub right: Knots,
}

/// The box beside the compass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindBox {
    /// How the wind is written there.
    pub form: Form,
    /// The wind; nothing while it cannot be told.
    pub wind: Option<Placed<Wind>>,
}

/// What the crew has chosen. At first there is no box. Basis: assumed.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Choice(Option<Form>);

impl Choice {
    /// Presses the softkey of this label in this level.
    pub(crate) fn press(&mut self, level: &str, label: &str) {
        if level != LEVEL {
            return;
        }
        if label == OFF {
            self.0 = None;
        } else if let Some((_, form)) = FORMS.iter().find(|(key, _)| *key == label) {
            self.0 = Some(*form);
        }
    }

    /// How that softkey stands; nothing when it is another's.
    pub(crate) fn state(self, level: &str, label: &str) -> Option<KeyState> {
        let key = if label == OFF {
            None
        } else {
            let (_, form) = FORMS.iter().find(|(key, _)| *key == label)?;
            Some(*form)
        };
        let state = if self.0 == key {
            KeyState::On
        } else {
            KeyState::Ready
        };
        (level == LEVEL).then_some(state)
    }

    /// The box, when there is one, of an aircraft that flies so. None: what it flies tells no wind.
    pub(crate) fn shown(self, flown: Option<Placed<Flown>>) -> Option<WindBox> {
        self.0.map(|form| WindBox {
            form,
            wind: flown.and_then(|flown| flown.map(|flown| flown.wind()).transpose()),
        })
    }
}

/// How an aircraft moves through the air and over the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Flown {
    pub(crate) heading: Reading<Bearing>,
    pub(crate) true_airspeed: Reading<Knots>,
    pub(crate) track: Reading<Bearing>,
    pub(crate) ground_speed: Reading<Knots>,
}

impl Flown {
    pub(crate) fn wind(&self) -> Option<Wind> {
        let heading = self.heading.valid()?;
        // Zero is what is measured while the wind from behind is the faster one. The way of an aircraft that
        // taxies so is no wind. Basis: assumed.
        let through_air = self.true_airspeed.valid();
        let (from, speed) = laws::wind(
            heading,
            through_air.filter(|speed| speed.0 > 0.0)?,
            self.track.valid()?,
            self.ground_speed.valid()?,
        )?;
        let [ahead, right] = laws::wind_parts(from, speed, heading);
        Some(Wind {
            from,
            speed,
            ahead,
            right,
        })
    }
}

#[cfg(test)]
mod tests;
