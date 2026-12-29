// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the units report of themselves and no reading tells: that their software or their settings are wrong,
//! that they are too hot, that they need service.
//!
//! Whoever hands over the readings says which faults there are, in the words of the list or as reports among the
//! readings, and each has a message. What a fault takes from
//! the crew is not known here: a radio that does not work any more says so in its readings.
//!
//! That the display has lost what the crew had set is one of them: whoever keeps it for the deck knows that.
//!
//! Not here yet: the faults of the databases and of what works with them, that a unit was replaced or a display has
//! other software, the failures of the traffic and of the terrain voices, and that a key of a display is stuck.

mod list;
pub(crate) mod reported;

pub use list::{COUNT, all};
pub(crate) use reported::reported;

/// The head of the fault that what the crew had set is lost.
pub const DATA_LOST: &str = "DATA LOST";

/// A fault that a unit reports of itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fault {
    /// The requirement that states it. Both units of a pair have the same.
    pub row: &'static str,
    /// The head of its message. Several faults can have the same.
    pub head: &'static str,
    /// The sentence behind the head.
    pub words: &'static str,
}

/// Which of the faults there are at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Faults([bool; COUNT]);

impl Faults {
    /// Every unit works as it should.
    pub const NONE: Self = Self([false; COUNT]);

    /// Those of which this is true.
    #[must_use]
    pub fn of(is_there: impl FnMut(Fault) -> bool) -> Self {
        Self::from_each(all().map(is_there))
    }

    fn from_each(mut each: impl Iterator<Item = bool>) -> Self {
        Self([(); COUNT].map(|()| each.next().unwrap_or_default()))
    }

    /// Those of both.
    #[must_use]
    pub fn and(self, others: Self) -> Self {
        let both = self.0.into_iter().zip(others.0);
        Self::from_each(both.map(|(one, other)| one || other))
    }

    /// Whether each of [`all`] is there, in that order.
    pub(crate) const fn each(self) -> [bool; COUNT] {
        self.0
    }

    /// Whether one of them calls this unit inoperative, by the name that it has in the list.
    pub(crate) fn stop(&self, name: &str, number: u8) -> bool {
        self.iter()
            .any(|fault| is_stopped(fault.head, name, number))
    }

    /// Those that are there, in the order of [`all`].
    pub fn iter(&self) -> impl Iterator<Item = Fault> + Clone + use<> {
        let each = all().zip(self.0);
        each.filter_map(|(fault, is_there)| is_there.then_some(fault))
    }
}

/// Whether this head calls the unit inoperative itself, and not a part of it.
fn is_stopped(head: &str, name: &str, number: u8) -> bool {
    let its = head
        .strip_prefix(name)
        .and_then(|rest| rest.strip_prefix(" #"));
    let digit = char::from_digit(number.into(), 10);
    let its = its
        .zip(digit)
        .and_then(|(rest, digit)| rest.strip_prefix(digit));
    its.is_some_and(|rest| rest.starts_with(" INOP"))
}

impl Default for Faults {
    fn default() -> Self {
        Self::NONE
    }
}

#[cfg(test)]
mod tests;
