// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The speeds that a crew refers to, each with a flag beside the airspeed, and the window in which they are
//! set.
//!
//! The same window has the timer of the crew, which is that of the utility page.
//!
//! Not here yet: the minimum altitude and the flight identification, which are in the same window, and its
//! menu.

use crate::airspeed_ranges::OF_172S;
use crate::utility::{self, Cursor, Entry, Utility};

/// The softkey that opens the window and closes it.
pub(crate) const KEY: &str = "TMR/REF";

/// How many speeds there are.
pub const SPEEDS: usize = 4;

/// What can be set in the window: three things of the timer, and for each speed how high it is and whether it
/// has its flag.
const OF_TIMER: usize = 3;
const FIELDS: usize = OF_TIMER + 2 * SPEEDS;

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
    /// From where the timer counts.
    Time,
    /// Which way it counts.
    Counts,
    /// What starts it, stops it and sets it back.
    Button,
    /// How high the speed in this line is, counted from zero at the top.
    Knots(usize),
    /// Whether it has its flag.
    Switch(usize),
}

/// The window as it is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReferencesWindow {
    /// What the cursor stands on.
    pub field: Field,
    /// What the crew enters for the timer and has not confirmed yet.
    pub entry: Option<Entry>,
}

/// The speeds, and the window, open or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct References {
    speeds: [Reference; SPEEDS],
    /// Where the cursor of the open window is: the fields from the top, and in a line from the left.
    open: Option<usize>,
    /// What is entered there for the timer.
    entry: Option<Entry>,
}

impl Default for References {
    /// The window is closed, and each speed is as at first and has its flag. Basis: assumed.
    fn default() -> Self {
        let speeds = OF_THE_172S.map(|speed| Reference {
            knots: speed.first,
            is_on: true,
        });
        Self {
            speeds,
            open: None,
            entry: None,
        }
    }
}

impl References {
    /// Presses the softkey. The cursor of the open window stands on the first speed. Basis: assumed.
    pub(crate) const fn press(&mut self) {
        self.entry = None;
        self.open = match self.open {
            Some(_) => None,
            None => Some(OF_TIMER),
        };
    }

    /// Closes the window. What was set stays.
    pub(crate) const fn close(&mut self) {
        self.open = None;
        self.entry = None;
    }

    /// Presses the key that takes back: first what is being entered, and then the window. Basis of the
    /// first: assumed, as on the page.
    pub(crate) const fn clear(&mut self) {
        if self.entry.take().is_none() {
            self.open = None;
        }
    }

    /// Presses the key that confirms. It goes on to the next field, but stays on the button of the timer.
    pub(crate) fn enter(&mut self, utility: &mut Utility) {
        let is_button = self.field() == Some(Field::Button);
        self.at_timer(|cursor| cursor.enter(utility));
        if !is_button {
            self.go(1, utility);
        }
    }

    /// Does something with the cursor of the timer, if it stands there.
    fn at_timer(&mut self, act: impl FnOnce(&mut Cursor)) {
        let field = match self.field() {
            Some(Field::Time) => utility::Field::Time,
            Some(Field::Counts) => utility::Field::Counts,
            Some(Field::Button) => utility::Field::Button,
            _ => return,
        };
        let mut cursor = Cursor {
            field,
            entry: self.entry,
            is_dark: false,
        };
        act(&mut cursor);
        self.entry = cursor.entry;
    }

    /// Turns the large ring of the knob, which moves the cursor: to another field, or to another figure of a time
    /// that is being entered. Basis of that it does not go beyond the first and the last field: assumed, as
    /// with the pages.
    pub(crate) fn go(&mut self, clicks: i8, utility: &Utility) {
        if matches!(self.entry, Some(Entry::Time(..))) {
            self.at_timer(|cursor| cursor.large(clicks, utility));
            return;
        }
        self.entry = None;
        if let Some(field) = &mut self.open {
            let to = field.saturating_add_signed(isize::from(clicks));
            *field = to.min(FIELDS.saturating_sub(1));
        }
    }

    /// Turns the small ring, which sets what the cursor stands on.
    pub(crate) fn turn(&mut self, clicks: i8, utility: &Utility) {
        self.at_timer(|cursor| cursor.small(clicks, utility));
        let Some(field) = self.field() else {
            return;
        };
        let (Field::Knots(line) | Field::Switch(line)) = field else {
            return;
        };
        let Some(speed) = self.speeds.get_mut(line) else {
            return;
        };
        match field {
            Field::Knots(_) => {
                let to = speed.knots.saturating_add_signed(i16::from(clicks));
                speed.knots = to.clamp(LEAST, OF_172S.never_exceed as u16);
            }
            Field::Switch(_) if clicks != 0 => speed.is_on = clicks > 0,
            _ => {}
        }
    }

    /// The window, if it is open.
    pub(crate) fn window(&self) -> Option<ReferencesWindow> {
        let field = self.field()?;
        let entry = self.entry;
        Some(ReferencesWindow { field, entry })
    }

    /// The speeds as the crew has set them.
    pub(crate) const fn speeds(&self) -> [Reference; SPEEDS] {
        self.speeds
    }

    /// What the cursor stands on, if the window is open.
    fn field(&self) -> Option<Field> {
        let place = self.open?;
        let of_timer = [Field::Time, Field::Counts, Field::Button];
        if let Some(field) = of_timer.get(place) {
            return Some(*field);
        }
        let place = place.saturating_sub(OF_TIMER);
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
