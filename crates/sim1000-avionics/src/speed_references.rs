// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The speeds that a crew refers to, each with a flag beside the airspeed, and the window in which they are
//! set.
//!
//! The same window has the timer of the crew, which is that of the utility page.
//!
//! Its menu sets all the switches at once, or everything as it was at first.
//!
//! Below them the crew sets the minimum altitude and the identification of the flight.

use crate::airspeed_ranges::OF_172S;
use crate::engine_strip::Counted;
use crate::flight_id::{self, FlightId, Letters};
use crate::instruments::Instruments;
use crate::menu::Menu;
use crate::minimum_altitude::Minimum;
use crate::utility::{self, Cursor, Entry};

/// The softkey that opens the window and closes it.
pub(crate) const KEY: &str = "TMR/REF";

/// What the menu of the window offers.
const ALL_ON: &str = "All References On";
const ALL_OFF: &str = "All References Off";
const DEFAULTS: &str = "Restore Defaults";

/// How many speeds there are.
pub const SPEEDS: usize = 4;

/// What can be set in the window: three things of the timer, for each speed how high it is and whether it
/// has its flag, the minimum altitude, whose figures can be set only while there is one, with the temperature if
/// it goes by that, and last the identification of the flight. Basis of the figures: assumed.
const OF_TIMER: usize = 3;
const MINIMUM: usize = OF_TIMER + 2 * SPEEDS;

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
    /// Whether there is a minimum altitude.
    Minimum,
    /// How high that is.
    MinimumFeet,
    /// The temperature at the destination, by which it is corrected.
    MinimumCelsius,
    /// The identification of the flight.
    FlightId,
}

/// What can be set of the minimum altitude, in the order of the window.
const fn of_minimum(minimum: &Minimum) -> &'static [Field] {
    if minimum.is_compensated() {
        &[Field::Minimum, Field::MinimumFeet, Field::MinimumCelsius]
    } else if minimum.is_on() {
        &[Field::Minimum, Field::MinimumFeet]
    } else {
        &[Field::Minimum]
    }
}

/// The window as it is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReferencesWindow {
    /// What the cursor stands on.
    pub field: Field,
    /// What the crew enters for the timer and has not confirmed yet.
    pub entry: Option<Entry>,
    /// Its menu, if that is open. It stands in the place of the window.
    pub menu: Option<Menu>,
}

/// Each speed as at first, with its flag. Basis of the flag: assumed.
pub(crate) fn first_speeds() -> [Reference; SPEEDS] {
    OF_THE_172S.map(|speed| Reference {
        knots: speed.first,
        is_on: true,
    })
}

/// The window of one display, open or not. What is set in it is the deck's. At first it is closed.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct References {
    /// Where the cursor of the open window is: the fields from the top, and in a line from the left.
    open: Option<usize>,
    /// What is entered there for the timer.
    entry: Option<Entry>,
    menu: Option<Menu>,
    /// What is entered for the identification of the flight.
    letters: Option<flight_id::Entry>,
}

impl References {
    /// Presses the softkey. The cursor of the open window stands on the first speed. Basis: assumed.
    pub(crate) const fn press(&mut self) {
        self.forget();
        self.menu = None;
        self.open = match self.open {
            Some(_) => None,
            None => Some(OF_TIMER),
        };
    }

    /// Closes the window. What was set stays.
    pub(crate) const fn close(&mut self) {
        self.open = None;
        self.forget();
        self.menu = None;
    }

    /// Forgets what is entered and not confirmed, and tells whether there was something.
    const fn forget(&mut self) -> bool {
        let of_timer = self.entry.take().is_some();
        self.letters.take().is_some() || of_timer
    }

    /// Presses the key for the menu, which the open window has. One that is open stays as it is, and what
    /// was entered and not confirmed is lost. Basis of both: assumed, as with the pages.
    pub(crate) fn open_menu(&mut self) {
        if self.open.is_some() && self.menu.is_none() {
            self.forget();
            self.menu = Some(Menu::with(&[ALL_ON, ALL_OFF, DEFAULTS]));
        }
    }

    /// Closes the menu and leaves the window.
    pub(crate) const fn close_menu(&mut self) {
        self.menu = None;
    }

    /// Does what is highlighted in the menu.
    fn choose(menu: &Menu, speeds: &mut [Reference; SPEEDS]) {
        let is_on = match menu.chosen() {
            Some(ALL_ON) => true,
            Some(ALL_OFF) => false,
            Some(DEFAULTS) => {
                *speeds = first_speeds();
                return;
            }
            _ => return,
        };
        for speed in speeds {
            speed.is_on = is_on;
        }
    }

    /// Presses the key that takes back: first the menu or what is being entered, and then the window. Basis
    /// of the first: assumed, as with the pages.
    pub(crate) const fn clear(&mut self) {
        if self.menu.take().is_none() && !self.forget() {
            self.open = None;
        }
    }

    /// Presses the key that confirms. In the menu it does what is highlighted and closes it. Otherwise it goes
    /// on to the next field, but stays on the button of the timer.
    pub(crate) fn enter(&mut self, counted: &mut Counted) {
        let instruments = &mut counted.instruments;
        if let Some(menu) = self.menu.take() {
            Self::choose(&menu, &mut instruments.speeds);
            return;
        }
        let field = self.field(&instruments.minimum);
        self.at_timer(field, |cursor| cursor.enter(&mut counted.utility));
        self.at_letters(&mut instruments.flight_id, FlightId::enter);
        if field != Some(Field::Button) {
            self.go(1, counted);
        }
    }

    /// Does something with the identification of the flight and what is entered for it.
    fn at_letters<T>(&mut self, letters: &mut Letters, act: impl FnOnce(&mut FlightId) -> T) -> T {
        let mut both = self.flight_id(*letters);
        let done = act(&mut both);
        *letters = both.letters;
        self.letters = both.entry;
        done
    }

    /// The identification of the flight with these `letters`, and what is entered here for it.
    pub(crate) const fn flight_id(&self, letters: Letters) -> FlightId {
        let entry = self.letters;
        FlightId { letters, entry }
    }

    /// Does something with the cursor of the timer, if it stands on a `field` of that.
    fn at_timer(&mut self, field: Option<Field>, act: impl FnOnce(&mut Cursor)) {
        let field = match field {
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
    pub(crate) fn go(&mut self, clicks: i8, counted: &mut Counted) {
        if let Some(menu) = &mut self.menu {
            menu.turn(clicks);
            return;
        }
        let Counted {
            instruments,
            utility,
            ..
        } = counted;
        if matches!(self.entry, Some(Entry::Time(..))) {
            let field = self.field(&instruments.minimum);
            self.at_timer(field, |cursor| cursor.large(clicks, utility));
            return;
        }
        if self.at_letters(&mut instruments.flight_id, |id| id.go(clicks)) {
            return;
        }
        self.entry = None;
        if let Some(field) = &mut self.open {
            // The other display may have taken fields away under the cursor, which stands on the last one then.
            let last = MINIMUM.saturating_add(of_minimum(&instruments.minimum).len());
            let from = (*field).min(last);
            *field = from.saturating_add_signed(isize::from(clicks)).min(last);
        }
    }

    /// Turns the small ring, which sets what the cursor stands on. The temperature is that of the plan.
    pub(crate) fn turn(&mut self, clicks: i8, counted: &mut Counted) {
        if let Some(menu) = &mut self.menu {
            menu.turn(clicks);
            return;
        }
        let Counted {
            instruments,
            utility,
            plan,
            ..
        } = counted;
        let field = self.field(&instruments.minimum);
        self.at_timer(field, |cursor| cursor.small(clicks, utility));
        let Some(field) = field else {
            return;
        };
        let line = match field {
            Field::Knots(line) | Field::Switch(line) => line,
            Field::Minimum | Field::MinimumFeet => {
                if field == Field::Minimum {
                    instruments.minimum.choose(clicks);
                } else {
                    instruments.minimum.turn(clicks);
                }
                return instruments.minimum_of.set(plan.approach());
            }
            Field::MinimumCelsius => return plan.turn_temperature(clicks),
            Field::FlightId => {
                return self.at_letters(&mut instruments.flight_id, |id| id.turn(clicks));
            }
            _ => return,
        };
        let Some(speed) = instruments.speeds.get_mut(line) else {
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

    /// Whether the window is open.
    pub(crate) const fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// The window, if it is open.
    pub(crate) fn window(&self, instruments: &Instruments) -> Option<ReferencesWindow> {
        let field = self.field(&instruments.minimum)?;
        let (entry, menu) = (self.entry, self.menu);
        Some(ReferencesWindow { field, entry, menu })
    }

    /// What the cursor stands on, if the window is open. The `minimum` has more fields or fewer.
    fn field(&self, minimum: &Minimum) -> Option<Field> {
        let place = self.open?;
        let of_timer = [Field::Time, Field::Counts, Field::Button];
        if let Some(field) = of_timer.get(place) {
            return Some(*field);
        }
        if let Some(place) = place.checked_sub(MINIMUM) {
            let field = of_minimum(minimum).get(place).copied();
            return Some(field.unwrap_or(Field::FlightId));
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
