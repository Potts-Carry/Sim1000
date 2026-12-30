// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The ranges of a map.
//!
//! There are 28 of them from 250 feet to 1000 nautical miles, says 02177-03b#s5-2-map-range, and nothing names them
//! all. What is named goes by the same figures from one power of ten to the next: 1, 1.5, 2.5, 4, 5 and 7.5. With
//! these there are just as many, if the feet end below half a mile. Basis: derived, requirement MAP-260.

use avionics_base::earth::METRES_PER_NM;
use serde::{Deserialize, Serialize};

/// The unit in which a range is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RangeUnit {
    /// Feet.
    Feet,
    /// Nautical miles.
    NauticalMiles,
}

/// A figure in hundredths, and its unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Figure(u32, RangeUnit);

const fn feet(whole: u32) -> Figure {
    Figure(whole.saturating_mul(100), RangeUnit::Feet)
}

pub(super) const fn miles(hundredths: u32) -> Figure {
    Figure(hundredths, RangeUnit::NauticalMiles)
}

/// Every range, the smallest first.
const ALL: [Figure; 28] = [
    feet(250),
    feet(400),
    feet(500),
    feet(750),
    feet(1_000),
    feet(1_500),
    feet(2_500),
    miles(50),
    miles(75),
    miles(100),
    miles(150),
    miles(250),
    miles(400),
    miles(500),
    miles(750),
    miles(1_000),
    miles(1_500),
    miles(2_500),
    miles(4_000),
    miles(5_000),
    miles(7_500),
    miles(10_000),
    miles(15_000),
    miles(25_000),
    miles(40_000),
    miles(50_000),
    miles(75_000),
    miles(100_000),
];
/// The place of the largest one.
const LAST: u8 = 27;

/// One of the ranges that a map can have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "Figure", into = "Figure")]
pub struct MapRange(u8);

/// It is none of the ranges.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("no map has this range")]
pub struct NoRange;

impl MapRange {
    /// The smallest one, 250 feet.
    pub const SMALLEST: Self = Self(0);
    /// The largest one, 1000 nautical miles.
    pub const LARGEST: Self = Self(LAST);
    /// The one with which a map begins, 25 nautical miles.
    pub const FIRST: Self = Self(17);
    pub(super) const NM_1: Self = Self(9);
    pub(super) const NM_1_5: Self = Self(10);
    pub(super) const NM_2_5: Self = Self(11);
    pub(super) const NM_4: Self = Self(12);
    pub(crate) const NM_7_5: Self = Self(14);
    pub(super) const NM_10: Self = Self(15);
    pub(super) const NM_15: Self = Self(16);
    pub(super) const NM_40: Self = Self(18);
    pub(super) const NM_50: Self = Self(19);
    pub(super) const NM_75: Self = Self(20);
    pub(super) const NM_100: Self = Self(21);
    pub(crate) const NM_150: Self = Self(22);
    pub(super) const NM_250: Self = Self(23);
    pub(super) const NM_400: Self = Self(24);

    fn written(self) -> Figure {
        // There is no other number than one of the list.
        let its = ALL.get(usize::from(self.0));
        its.copied().unwrap_or(Figure(0, RangeUnit::Feet))
    }

    /// Its figure in its unit.
    #[must_use]
    pub fn figure(self) -> f64 {
        let Figure(hundredths, _) = self.written();
        f64::from(hundredths) / 100.0
    }

    /// Its unit.
    #[must_use]
    pub fn unit(self) -> RangeUnit {
        let Figure(_, unit) = self.written();
        unit
    }

    /// How far it is.
    #[must_use]
    pub fn metres(self) -> f64 {
        match self.unit() {
            RangeUnit::Feet => self.figure() * 0.304_8,
            RangeUnit::NauticalMiles => self.figure() * METRES_PER_NM,
        }
    }

    /// The range so many clicks farther, and not beyond either end. Basis of the ends: assumed.
    #[must_use]
    pub fn turned(self, clicks: i8) -> Self {
        Self(self.0.saturating_add_signed(clicks).min(LAST))
    }

    /// The smallest one that is as far as this or farther. The largest one if none is.
    pub(super) fn at_least(nm: f64) -> Self {
        let mut all = (0..=LAST).map(Self);
        let its = all.find(|range| range.metres() >= nm * METRES_PER_NM);
        its.unwrap_or(Self::LARGEST)
    }

    /// The largest one that is not farther than this. The smallest one if none is.
    pub(super) fn at_most(nm: f64) -> Self {
        let mut all = (0..=LAST).rev().map(Self);
        let its = all.find(|range| range.metres() <= nm * METRES_PER_NM);
        its.unwrap_or(Self::SMALLEST)
    }

    /// The ranges up to `most` that can be set for something on the maps, the smallest first: requirement MAP-293.
    pub(super) fn settable(most: Self) -> impl Iterator<Item = Self> {
        (Self::NM_1.0..=most.0).map(Self)
    }

    /// The one of these that is so many clicks farther.
    pub(super) fn turned_within(self, clicks: i8, most: Self) -> Self {
        self.turned(clicks).min(most).max(Self::NM_1)
    }
}

/// Basis of the first range: assumed.
impl Default for MapRange {
    fn default() -> Self {
        Self::FIRST
    }
}

impl From<MapRange> for Figure {
    fn from(range: MapRange) -> Self {
        range.written()
    }
}

impl TryFrom<Figure> for MapRange {
    type Error = NoRange;

    fn try_from(figure: Figure) -> Result<Self, NoRange> {
        let place = ALL.iter().position(|one| *one == figure);
        let place = place.and_then(|place| u8::try_from(place).ok());
        place.map(Self).ok_or(NoRange)
    }
}
