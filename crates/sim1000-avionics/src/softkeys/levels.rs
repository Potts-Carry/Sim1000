// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which softkeys a display shows now: the level that is open, and how each key of it looks.

use core::time::Duration;

use avionics_base::time::Time;

use super::{Display, Key, Kind, SLOTS, SoftkeysError, TOP, keys};
use crate::transponder::{DIGITS, MODES};

/// How long a level stays open without use.
pub const LEVEL_TIME: Duration = Duration::from_secs(45);

/// More levels than lie one in another.
const DEEPEST: usize = 8;

/// How a key stands, which whatever it works on says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyState {
    /// What it needs is not installed: there is no such key.
    Missing,
    /// It is there and does nothing now.
    Unavailable,
    /// It can be pressed. A switch is off.
    Ready,
    /// It is a switch, and it is on.
    On,
    /// It can be pressed and asks for it.
    Calls,
}

/// How a label looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Look {
    /// Light letters.
    #[default]
    Plain,
    /// Subdued letters: a press does nothing.
    Subdued,
    /// Dark letters on a light ground.
    Marked,
    /// The colours of a warning.
    Warning,
    /// The colours of a caution.
    Caution,
}

/// A softkey as it is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Softkey {
    /// Its label.
    pub label: &'static str,
    /// How the label looks.
    pub look: Look,
    /// Whether the bar under the label shows on; nothing for a key without a bar.
    pub bar: Option<bool>,
    /// The word after the label of a key that goes through choices: the one that is taken.
    pub choice: Option<&'static str>,
}

/// The softkeys of a display from the left. A slot without one is blank.
pub type Row = [Option<Softkey>; 12];

/// The level that is open on one display.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Levels {
    display: Display,
    page: &'static str,
    open: &'static str,
    used: Time,
}

impl Levels {
    /// The first level of this page.
    pub const fn new(display: Display, page: &'static str, now: Time) -> Self {
        Self {
            display,
            page,
            open: TOP,
            used: now,
        }
    }

    /// The level that is open.
    pub const fn open(&self) -> &'static str {
        self.open
    }

    /// Goes to another page, which begins with its first level. The same page stays as it is.
    pub fn turn_to(&mut self, page: &'static str, now: Time) {
        if self.page != page {
            *self = Self::new(self.display, page, now);
        }
    }

    /// Shows the keys of another page and keeps the level that is open, which both pages have.
    pub const fn show_on(&mut self, page: &'static str) {
        self.page = page;
    }

    /// Goes back to the first level, as after a key that does so by itself.
    pub const fn close(&mut self, now: Time) {
        self.open = TOP;
        self.used = now;
    }

    /// Counts the time of the open level from `now`, as something else than its keys was used for it.
    pub const fn touch(&mut self, now: Time) {
        self.used = now;
    }

    /// Goes back a level when the open one has not been used for [`LEVEL_TIME`]. The level before then
    /// has the same time. Those of the transponder go to the first level at once.
    ///
    /// When the clock was set back the time begins anew.
    pub fn advance(&mut self, now: Time) -> Result<(), SoftkeysError> {
        self.used = self.used.min(now);
        for _ in 0..DEEPEST {
            let unused = now.since(self.used).unwrap_or_default();
            if self.open == TOP || unused < LEVEL_TIME {
                break;
            }
            self.open = match self.open {
                MODES | DIGITS => TOP,
                _ => self.before()?,
            };
            self.used = self.used.after(LEVEL_TIME);
        }
        Ok(())
    }

    /// Presses the key in `slot`. It opens its level if it has one. The answer is the key that was
    /// pressed, for whatever else it does; there is none when the slot is blank or the key does nothing
    /// now.
    pub fn press(
        &mut self,
        slot: u8,
        now: Time,
        state: impl Fn(&Key<'_>) -> KeyState,
    ) -> Result<Option<Key<'static>>, SoftkeysError> {
        self.advance(now)?;
        let pressed = self.key(slot, &state)?;
        let Some(key) = pressed.filter(|key| state(key) != KeyState::Unavailable) else {
            return Ok(None);
        };
        self.used = now;
        if let Kind::Level(to) = key.kind {
            self.open = to;
        }
        Ok(Some(key))
    }

    /// The labels of the open level.
    pub fn row(&self, state: impl Fn(&Key<'_>) -> KeyState) -> Result<Row, SoftkeysError> {
        let mut row = Row::default();
        for (slot, place) in SLOTS.zip(&mut row) {
            *place = self.key(slot, &state)?.map(|key| {
                let now = state(&key);
                let own = key.kind == Kind::Level(self.open);
                Softkey {
                    label: key.label,
                    look: match now {
                        KeyState::Unavailable => Look::Subdued,
                        KeyState::Calls => Look::Marked,
                        _ if own => Look::Marked,
                        _ => Look::Plain,
                    },
                    bar: key.bar.then_some(now == KeyState::On),
                    choice: None,
                }
            });
        }
        Ok(row)
    }

    /// The key in this slot. Of two the one that needs an option wins.
    fn key(
        &self,
        slot: u8,
        state: &impl Fn(&Key<'_>) -> KeyState,
    ) -> Result<Option<Key<'static>>, SoftkeysError> {
        let mut found: Option<Key<'static>> = None;
        for key in keys()? {
            let key = key?;
            let here = key.slot == slot && key.is_on(self.display, self.page, self.open);
            let better = found.is_none_or(|other| other.needs.is_none() && key.needs.is_some());
            if here && better && state(&key) != KeyState::Missing {
                found = Some(key);
            }
        }
        Ok(found)
    }

    /// The level that the key back opens.
    fn before(&self) -> Result<&'static str, SoftkeysError> {
        for key in keys()? {
            let key = key?;
            if let Kind::Level(to) = key.kind
                && key.label == BACK
                && key.is_on(self.display, self.page, self.open)
            {
                return Ok(to);
            }
        }
        Ok(TOP)
    }
}

/// The label of the key that goes back a level.
const BACK: &str = "Back";

#[cfg(test)]
mod tests;
