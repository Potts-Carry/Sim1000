// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The altitude at which the crew wants to cross a point, and how it is entered figure by figure: in feet above the
//! sea, as a flight level, or in feet above the field of an airport.
//!
//! Before the first figure of so many feet stand the letters of a flight level, on the way round from nought to nine:
//! 02177-03b#s5-5-entering-designating-or-modifying-an-altitude-constraint. What was entered goes when one becomes
//! the other, which is assumed.
//!
//! Not here yet: heights by the pressure at a field.

use avionics_base::navdata::AltitudeLimit;
use avionics_plan::CrewAltitude;

use crate::setup_page::{NumberEntry, Shape};

/// Five figures for so many feet.
const FEET: Shape = Shape {
    has_sign: false,
    largest: &[9, 9, 9, 9, 9],
};
/// The most of them.
const MOST_FT: f64 = 99_999.0;
/// What the first of them stands for.
const FIRST_FT: i32 = 10_000;
/// Three for a flight level.
const LEVEL: Shape = Shape {
    has_sign: false,
    largest: &[9, 9, 9],
};
/// The place of the letters behind the ten figures.
const LETTERS: i32 = 10;

/// An altitude at which a point is crossed, as the crew reads it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CrossingAltitude {
    /// Feet above the sea by the setting of the altimeter.
    Feet(f64),
    /// A flight level: hundreds of feet by the standard pressure.
    Level(u16),
}

impl CrossingAltitude {
    /// That of the crew, where it has given one, and otherwise the `published` one.
    pub(crate) fn of(crew: CrewAltitude, published: Option<AltitudeLimit>) -> Option<Self> {
        let limit = match crew {
            CrewAltitude::Level(level) => return Some(Self::Level(level)),
            CrewAltitude::Own(limit) => Some(limit),
            CrewAltitude::Published => published,
            CrewAltitude::Off => None,
        };
        limit.map(AltitudeLimit::named_ft).map(Self::Feet)
    }
}

impl From<CrossingAltitude> for CrewAltitude {
    fn from(altitude: CrossingAltitude) -> Self {
        match altitude {
            CrossingAltitude::Feet(ft) => Self::Own(AltitudeLimit::At(ft)),
            CrossingAltitude::Level(level) => Self::Level(level),
        }
    }
}

/// From where feet are counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CountedFrom {
    /// The sea.
    Sea,
    /// The field of the airport.
    Field,
}

/// An altitude that is being entered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AltitudeEntry {
    /// Feet, figure by figure.
    Feet(NumberEntry),
    /// A flight level.
    Level {
        /// Its three figures.
        figures: NumberEntry,
        /// The cursor stands on the letters before them.
        is_on_letters: bool,
    },
    /// So many feet at an airport, and the crew is to say from where they count.
    From(i32, CountedFrom),
}

impl AltitudeEntry {
    /// One that begins with what is there already, or with noughts, at the first place.
    pub fn of(altitude: Option<CrossingAltitude>) -> Self {
        match altitude {
            Some(CrossingAltitude::Level(level)) => Self::level(Some(level)),
            Some(CrossingAltitude::Feet(ft)) => {
                let ft = libm::round(ft).clamp(0.0, MOST_FT);
                Self::Feet(NumberEntry::of(Some(ft as i32), FEET))
            }
            None => Self::Feet(NumberEntry::of(None, FEET)),
        }
    }

    fn level(level: Option<u16>) -> Self {
        Self::Level {
            figures: NumberEntry::of(level.map(i32::from), LEVEL),
            is_on_letters: true,
        }
    }

    /// Goes so many places on, and not beyond the first and the last.
    pub fn go(&mut self, clicks: i8) {
        match self {
            Self::Feet(figures) => figures.go(clicks),
            Self::Level {
                figures,
                is_on_letters,
            } => {
                let place = if *is_on_letters {
                    0
                } else {
                    figures.place.saturating_add(1)
                };
                let to = place.saturating_add_signed(isize::from(clicks));
                *is_on_letters = to == 0;
                figures.place = 0;
                let behind = i8::try_from(to.saturating_sub(1));
                figures.go(behind.unwrap_or(i8::MAX));
            }
            Self::From(..) => {}
        }
    }

    /// Chooses another figure at the cursor, or from where the feet count.
    pub fn turn(&mut self, clicks: i8) {
        match self {
            Self::Feet(figures) if figures.place == 0 => {
                let first = figures.number().checked_div(FIRST_FT).unwrap_or_default();
                let to = round_from(first, clicks);
                if to == LETTERS {
                    *self = Self::level(None);
                } else {
                    figures.turn(to.saturating_sub(first) as i8);
                }
            }
            Self::Feet(figures) => figures.turn(clicks),
            Self::Level {
                is_on_letters: true,
                ..
            } => {
                let to = round_from(LETTERS, clicks);
                if to != LETTERS {
                    let ft = to.saturating_mul(FIRST_FT);
                    *self = Self::Feet(NumberEntry::of(Some(ft), FEET));
                }
            }
            Self::Level { figures, .. } => figures.turn(clicks),
            Self::From(_, from) => match clicks {
                0 => {}
                1.. => *from = CountedFrom::Field,
                _ => *from = CountedFrom::Sea,
            },
        }
    }

    /// The altitude that was entered. Where a field lies so high above the sea the crew has to say first from where the
    /// feet count: then it is the entry that asks for that.
    pub(crate) fn enter(self, field_ft: Option<i16>) -> Result<CrossingAltitude, Self> {
        let feet = |ft: i32, more: i16| {
            let ft = ft.saturating_add(more.into());
            Ok(CrossingAltitude::Feet(ft.into()))
        };
        match (self, field_ft) {
            (Self::Feet(figures), None) => feet(figures.number(), 0),
            (Self::Feet(figures), Some(_)) => Err(Self::From(figures.number(), CountedFrom::Sea)),
            (Self::Level { figures, .. }, _) => {
                let level = u16::try_from(figures.number());
                Ok(CrossingAltitude::Level(level.unwrap_or_default()))
            }
            (Self::From(ft, CountedFrom::Sea), _) => feet(ft, 0),
            (Self::From(ft, CountedFrom::Field), Some(field_ft)) => feet(ft, field_ft),
            // The field is not there any more. Then they are not to become feet above the sea unseen.
            (Self::From(ft, CountedFrom::Field), None) => Err(Self::From(ft, CountedFrom::Sea)),
        }
    }
}

/// So many clicks from this figure or from the letters.
fn round_from(place: i32, clicks: i8) -> i32 {
    let to = place.saturating_add(clicks.into());
    let all = LETTERS.saturating_add(1);
    to.checked_rem_euclid(all).unwrap_or_default()
}

#[cfg(test)]
mod tests;
