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
use crate::flight_id::FlightId;
use crate::flight_plan::FlightPlan;
use crate::menu::Menu;
use crate::minimum_altitude::Minimum;
use crate::utility::{self, Cursor, Entry, Utility};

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

/// The speeds, and the window, open or not.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct References {
    speeds: [Reference; SPEEDS],
    /// Where the cursor of the open window is: the fields from the top, and in a line from the left.
    open: Option<usize>,
    /// What is entered there for the timer.
    entry: Option<Entry>,
    menu: Option<Menu>,
    /// The minimum altitude.
    pub(crate) minimum: Minimum,
    /// The identification of the flight.
    pub(crate) flight_id: FlightId,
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
            menu: None,
            minimum: Minimum::default(),
            flight_id: FlightId::default(),
        }
    }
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
        self.flight_id.entry.take().is_some() || of_timer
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
    fn choose(&mut self, menu: &Menu) {
        match menu.chosen() {
            Some(ALL_ON) => self.switch_all(true),
            Some(ALL_OFF) => self.switch_all(false),
            Some(DEFAULTS) => self.speeds = Self::default().speeds,
            _ => {}
        }
    }

    fn switch_all(&mut self, is_on: bool) {
        for speed in &mut self.speeds {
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
    pub(crate) fn enter(&mut self, utility: &mut Utility) {
        if let Some(menu) = self.menu.take() {
            self.choose(&menu);
            return;
        }
        let is_button = self.field() == Some(Field::Button);
        self.at_timer(|cursor| cursor.enter(utility));
        self.flight_id.enter();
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
        if let Some(menu) = &mut self.menu {
            menu.turn(clicks);
            return;
        }
        if matches!(self.entry, Some(Entry::Time(..))) {
            self.at_timer(|cursor| cursor.large(clicks, utility));
            return;
        }
        if self.flight_id.go(clicks) {
            return;
        }
        self.entry = None;
        if let Some(field) = &mut self.open {
            let to = field.saturating_add_signed(isize::from(clicks));
            let of_minimum = of_minimum(&self.minimum).len();
            *field = to.min(MINIMUM.saturating_add(of_minimum));
        }
    }

    /// Turns the small ring, which sets what the cursor stands on. The temperature is that of the `plan`.
    pub(crate) fn turn(&mut self, clicks: i8, utility: &Utility, plan: &mut FlightPlan) {
        if let Some(menu) = &mut self.menu {
            menu.turn(clicks);
            return;
        }
        self.at_timer(|cursor| cursor.small(clicks, utility));
        let Some(field) = self.field() else {
            return;
        };
        let line = match field {
            Field::Knots(line) | Field::Switch(line) => line,
            Field::Minimum => return self.minimum.choose(clicks),
            Field::MinimumFeet => return self.minimum.turn(clicks),
            Field::MinimumCelsius => return plan.turn_temperature(clicks),
            Field::FlightId => return self.flight_id.turn(clicks),
            _ => return,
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

    /// Whether the window is open.
    pub(crate) const fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// The window, if it is open.
    pub(crate) fn window(&self) -> Option<ReferencesWindow> {
        let field = self.field()?;
        let (entry, menu) = (self.entry, self.menu);
        Some(ReferencesWindow { field, entry, menu })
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
        if let Some(place) = place.checked_sub(MINIMUM) {
            let field = of_minimum(&self.minimum).get(place).copied();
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
