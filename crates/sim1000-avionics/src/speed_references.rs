// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The speeds that a crew refers to, each with a flag beside the airspeed, and the window in which they are
//! set.
//!
//! Not here yet: the timer, the minimum altitude and the flight identification, which are in the same
//! window, and its menu.

use crate::airspeed_ranges::OF_172S;

/// The softkey that opens the window and closes it.
pub(crate) const KEY: &str = "TMR/REF";

/// How many speeds there are.
pub const SPEEDS: usize = 4;

/// What can be set in the window for a speed: how high it is, and whether it has its flag.
const FIELDS: usize = 2 * SPEEDS;

/// A speed that a crew refers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Speed {
    /// Its name in the window.
    pub name: &'static str,
    /// The letter on its flag.
    pub letter: &'static str,
    /// How high it is until the crew sets it, in knots.
    pub first: u16,
}

/// The speeds of the 172S, as the window lists them.
pub const OF_THE_172S: [Speed; SPEEDS] = [
    Speed {
        name: "GLIDE",
        letter: "G",
        first: 68,
    },
    Speed {
        name: "VR",
        letter: "R",
        first: 55,
    },
    Speed {
        name: "Vx",
        letter: "X",
        first: 62,
    },
    Speed {
        name: "Vy",
        letter: "Y",
        first: 74,
    },
];

/// The least that a speed can be set to, where the scale of the airspeed begins. The most is the never exceed
/// speed. Basis of both: assumed.
const LEAST: u16 = 20;

/// What the crew has set for a speed. The default has no flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Reference {
    /// How high it is, in knots.
    pub knots: u16,
    /// Whether it has its flag.
    pub is_on: bool,
}

/// What the cursor of the window stands on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Field {
    /// How high the speed in this line is, counted from zero at the top.
    Knots(usize),
    /// Whether it has its flag.
    Switch(usize),
}

/// The speeds, and the window, open or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct References {
    speeds: [Reference; SPEEDS],
    /// Where the cursor of the open window is: the fields from the top, and in a line from the left.
    open: Option<usize>,
}

impl Default for References {
    /// The window is closed, and each speed is as at first and has its flag. Basis: assumed.
    fn default() -> Self {
        let speeds = OF_THE_172S.map(|speed| Reference {
            knots: speed.first,
            is_on: true,
        });
        Self { speeds, open: None }
    }
}

impl References {
    /// Presses the softkey.
    pub(crate) const fn press(&mut self) {
        self.open = match self.open {
            Some(_) => None,
            None => Some(0),
        };
    }

    /// Closes the window. What was set stays.
    pub(crate) const fn close(&mut self) {
        self.open = None;
    }

    /// Turns the large ring of the knob, which moves the cursor. Basis of that it does not go beyond the first
    /// and the last field: assumed, as with the pages.
    pub(crate) fn go(&mut self, clicks: i8) {
        if let Some(field) = &mut self.open {
            let to = field.saturating_add_signed(isize::from(clicks));
            *field = to.min(FIELDS.saturating_sub(1));
        }
    }

    /// Turns the small ring, which sets what the cursor stands on.
    pub(crate) fn turn(&mut self, clicks: i8) {
        let Some(field) = self.field() else {
            return;
        };
        let (Field::Knots(line) | Field::Switch(line)) = field;
        let Some(speed) = self.speeds.get_mut(line) else {
            return;
        };
        match field {
            Field::Knots(_) => {
                let to = speed.knots.saturating_add_signed(i16::from(clicks));
                speed.knots = to.clamp(LEAST, OF_172S.never_exceed as u16);
            }
            Field::Switch(_) if clicks != 0 => speed.is_on = clicks > 0,
            Field::Switch(_) => {}
        }
    }

    /// The speeds as the crew has set them.
    pub(crate) const fn speeds(&self) -> [Reference; SPEEDS] {
        self.speeds
    }

    /// What the cursor stands on, if the window is open.
    pub(crate) fn field(&self) -> Option<Field> {
        let place = self.open?;
        let line = place / 2;
        Some(if place % 2 == 0 {
            Field::Knots(line)
        } else {
            Field::Switch(line)
        })
    }
}

#[cfg(test)]
mod tests;
