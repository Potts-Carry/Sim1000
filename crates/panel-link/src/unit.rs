// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! From the lines of a unit to the movements of a hand.

use cockpit_link::{Control, Movement};

use crate::names::{Does, NAMES, Named};

/// How the thing with a name is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Held {
    /// It is up.
    Not,
    /// It is held, and another name of the same control was pushed after it.
    Under,
    /// It is held, and is what the deck was told last of its control.
    Told,
}

/// What a hand did with a control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moved {
    /// The control.
    pub control: Control,
    /// What was done with it.
    pub movement: Movement,
    /// Whether it was let go at once. A key whose line says neither pressed nor released tells of a push that is
    /// over, so that nothing that needs a key to be held can be done with it.
    pub is_let_go: bool,
}

/// What a line says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Heard {
    /// A hand moved a control.
    Moved(Moved),
    /// The end of something that nobody was told of, such as the release of a key that was held when the line was
    /// opened.
    Nothing,
    /// The unit says something of itself: such a line does not begin with a letter.
    OfItself,
    /// No such name is known, or no such value behind it.
    Unknown,
}

/// A unit, with what is held on it.
///
/// It is kept by control and not by name: the four sides of the stick are four names, and it is in the middle only
/// when the last of them is let go.
#[derive(Debug, Clone)]
pub struct Unit {
    held: [Held; NAMES.len()],
}

impl Default for Unit {
    fn default() -> Self {
        Self::new()
    }
}

impl Unit {
    /// One on which nothing is held.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            held: [Held::Not; NAMES.len()],
        }
    }

    /// Says what a line means.
    pub fn hear(&mut self, line: &str) -> Heard {
        if !line.starts_with(|first: char| first.is_ascii_alphabetic()) {
            return Heard::OfItself;
        }
        let (name, value) = match line.split_once('=') {
            Some((name, value)) => (name, Some(value)),
            None => (line, None),
        };
        let found = NAMES.iter().enumerate().find(|(_, it)| it.name == name);
        let Some((place, named)) = found else {
            return Heard::Unknown;
        };
        match (named.does, value) {
            (Does::Turn(clicks), None | Some("1")) => moved(named, Movement::Turn(clicks)),
            // A click has no end.
            (Does::Turn(_), Some("0")) => Heard::Nothing,
            (_, Some("1")) => self.push(place, named),
            (_, Some("0")) => self.let_go(place, named.control),
            (does, None) => Heard::Moved(Moved {
                control: named.control,
                movement: pushed(does),
                is_let_go: true,
            }),
            _ => Heard::Unknown,
        }
    }

    /// The names of this control with how they are.
    fn of(&mut self, control: Control) -> impl Iterator<Item = (&'static Named, &mut Held)> {
        let all = NAMES.iter().zip(&mut self.held);
        all.filter(move |(it, _)| it.control == control)
    }

    /// The thing at `place` is pushed. When its release was lost, this is a push all the same.
    fn push(&mut self, place: usize, named: &Named) -> Heard {
        for (_, held) in self.of(named.control) {
            if *held == Held::Told {
                *held = Held::Under;
            }
        }
        if let Some(held) = self.held.get_mut(place) {
            *held = Held::Told;
        }
        moved(named, pushed(named.does))
    }

    /// The thing at `place` comes up. If another name of its control is still held, the deck is told of that.
    fn let_go(&mut self, place: usize, control: Control) -> Heard {
        let held = self.held.get_mut(place);
        let was = held.map_or(Held::Not, |held| core::mem::replace(held, Held::Not));
        if was != Held::Told {
            return Heard::Nothing;
        }
        let mut others = self.of(control);
        match others.find(|(_, held)| **held == Held::Under) {
            Some((still, held)) => {
                *held = Held::Told;
                moved(still, pushed(still.does))
            }
            None => Heard::Moved(Moved {
                control,
                movement: Movement::Release,
                is_let_go: false,
            }),
        }
    }
}

const fn moved(named: &Named, movement: Movement) -> Heard {
    Heard::Moved(Moved {
        control: named.control,
        movement,
        is_let_go: false,
    })
}

/// The movement when it goes down.
const fn pushed(does: Does) -> Movement {
    match does {
        Does::Press => Movement::Press,
        Does::Tilt(side) => Movement::Tilt(side),
        Does::Turn(clicks) => Movement::Turn(clicks),
    }
}

#[cfg(test)]
mod tests;
