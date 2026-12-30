// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The menu of the flight display in which the crew sets how light both displays and their keys are.
//!
//! What it sets counts at once and is that of both displays. Where the highlight goes, and by how much a click changes
//! the intensity: assumed, requirements SYS-460 and SYS-461.

use crate::setup::{Backlight, Backlights, Intensity, Lit};
use crate::softkeys::Display;
use crate::unit::Act;

/// Its title.
pub const TITLE: &str = "PFD Setup Menu";
/// By so many percent a click of the large ring changes the intensity. One of the small ring changes it by one.
const TENS: i32 = 10;

/// What is highlighted in a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Field {
    /// What the line sets.
    Name,
    /// By what that is dimmed.
    Choice,
    /// How light the crew has it.
    Intensity,
}

/// Where the large ring goes, from the top.
const WAY: [(Display, Field); 4] = [
    (Display::Flight, Field::Name),
    (Display::Flight, Field::Choice),
    (Display::MultiFunction, Field::Name),
    (Display::MultiFunction, Field::Choice),
];

/// A line of the menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    /// The display that it is about.
    pub display: Display,
    /// What of that it sets.
    pub lit: Lit,
    /// How that is dimmed.
    pub set: Backlight,
    /// How light it is.
    pub intensity: Intensity,
    /// What of it is highlighted, if the highlight is here.
    pub highlight: Option<Field>,
}

/// The menu as it is shown, with the flight display above the other one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BacklightMenu {
    /// Its lines.
    pub lines: [Line; 2],
}

/// The menu of one display, open or not. At first it is closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Work {
    /// Where the highlight of the open menu is.
    highlight: Option<(Display, Field)>,
    /// What the line of the flight display sets, and that of the other one.
    flight: Lit,
    multi_function: Lit,
}

impl Work {
    pub(crate) const fn is_open(&self) -> bool {
        self.highlight.is_some()
    }

    /// Opens it. Both lines are about the screens.
    pub(crate) const fn open(&mut self) {
        *self = Self {
            highlight: Some((Display::Flight, Field::Choice)),
            flight: Lit::Screen,
            multi_function: Lit::Screen,
        };
    }

    /// Closes it. What was set stays.
    pub(crate) const fn close(&mut self) {
        self.highlight = None;
    }

    const fn lit(&self, display: Display) -> Lit {
        match display {
            Display::Flight => self.flight,
            Display::MultiFunction => self.multi_function,
        }
    }

    /// Where the highlight is. The other display may have taken the intensity away from under it.
    fn at(&self, all: &Backlights) -> Option<(Display, Field)> {
        let (display, field) = self.highlight?;
        let is_gone = all.of(display, self.lit(display)) == Backlight::Automatic;
        let field = match field {
            Field::Intensity if is_gone => Field::Choice,
            _ => field,
        };
        Some((display, field))
    }

    /// Does what a hand does while it is open.
    pub(crate) fn work(&mut self, act: Act, all: &mut Backlights) {
        let Some((display, field)) = self.at(all) else {
            return;
        };
        match act {
            Act::LargeFms(clicks) if field == Field::Intensity => {
                self.brighten(display, i32::from(clicks).saturating_mul(TENS), all);
            }
            Act::LargeFms(clicks) => {
                let from = WAY.iter().position(|place| *place == (display, field));
                let to = from.unwrap_or(0).saturating_add_signed(clicks.into());
                self.highlight = WAY.get(to).or(WAY.last()).copied();
            }
            Act::SmallFms(clicks) => match field {
                Field::Name => self.choose_part(display, clicks),
                Field::Choice => self.choose(display, clicks, all),
                Field::Intensity => self.brighten(display, clicks.into(), all),
            },
            Act::Enter => {
                let is_set = all.of(display, self.lit(display)) != Backlight::Automatic;
                let to = match field {
                    Field::Choice if is_set => Field::Intensity,
                    Field::Intensity => Field::Choice,
                    Field::Name | Field::Choice => field,
                };
                self.highlight = Some((display, to));
            }
            Act::Clear | Act::Menu => self.close(),
            _ => {}
        }
    }

    /// Turns the name of a line to the keys, on the right, or back to the screen.
    const fn choose_part(&mut self, display: Display, clicks: i8) {
        let to = match clicks {
            0 => return,
            1.. => Lit::Keys,
            _ => Lit::Screen,
        };
        match display {
            Display::Flight => self.flight = to,
            Display::MultiFunction => self.multi_function = to,
        }
    }

    /// Has the crew dim it, on the right, from the light that it has, or leaves it to the dimmer again.
    fn choose(&self, display: Display, clicks: i8, all: &mut Backlights) {
        let lit = self.lit(display);
        let to = match clicks {
            0 => return,
            1.. => Backlight::Manual(all.intensity(display, lit)),
            _ => Backlight::Automatic,
        };
        all.set(display, lit, to);
    }

    /// Makes it so many percent lighter.
    fn brighten(&self, display: Display, percent: i32, all: &mut Backlights) {
        let lit = self.lit(display);
        let to: Intensity = all.intensity(display, lit).turned(percent);
        all.set(display, lit, Backlight::Manual(to));
    }

    /// The menu, if it is open.
    pub(crate) fn window(&self, all: &Backlights) -> Option<BacklightMenu> {
        let (at, field) = self.at(all)?;
        let lines = Display::ALL.map(|display| {
            let lit = self.lit(display);
            Line {
                display,
                lit,
                set: all.of(display, lit),
                intensity: all.intensity(display, lit),
                highlight: (display == at).then_some(field),
            }
        });
        Some(BacklightMenu { lines })
    }
}

#[cfg(test)]
mod tests;
