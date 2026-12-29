// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A latitude or a longitude as it is entered: the letter of its side, and then degrees and minutes figure by figure.

use crate::setup::PositionFormat;
use crate::setup_page::{NumberEntry, Shape};

/// The side of the earth on which the number is not negative.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    /// A latitude.
    North,
    /// A longitude.
    East,
}

impl Side {
    /// The largest that there is, in degrees.
    const fn most(self) -> f64 {
        match self {
            Self::North => 90.0,
            Self::East => 180.0,
        }
    }

    const fn shape(self, format: PositionFormat) -> Shape {
        let largest: &[u8] = match (self, format) {
            (Self::North, PositionFormat::Minutes) => &[9, 9, 5, 9, 9, 9],
            (Self::North, PositionFormat::Seconds) => &[9, 9, 5, 9, 5, 9, 9],
            (Self::East, PositionFormat::Minutes) => &[1, 9, 9, 5, 9, 9, 9],
            (Self::East, PositionFormat::Seconds) => &[1, 9, 9, 5, 9, 5, 9, 9],
        };
        Shape {
            has_sign: true,
            largest,
        }
    }
}

/// The parts below a degree: how many there are in one, and behind how many figures of them the minutes stand.
const HUNDREDTHS: i32 = 6_000;
const TENTHS: i32 = 36_000;

/// An entry that begins with so many degrees.
pub(super) fn entry(degrees: f64, side: Side, format: PositionFormat) -> NumberEntry {
    let in_a_degree = match format {
        PositionFormat::Minutes => HUNDREDTHS,
        PositionFormat::Seconds => TENTHS,
    };
    // Rounded as a whole, so that there are never sixty minutes or seconds.
    let parts = libm::round(degrees * f64::from(in_a_degree)) as i32;
    let whole = parts.checked_div(in_a_degree).unwrap_or_default();
    let rest = parts.checked_rem(in_a_degree).unwrap_or_default();
    let figures = match format {
        PositionFormat::Minutes => whole.saturating_mul(10_000).saturating_add(rest),
        PositionFormat::Seconds => {
            let (minutes, tenths) = (rest / 600, rest % 600);
            whole
                .saturating_mul(100_000)
                .saturating_add(minutes.saturating_mul(1_000))
                .saturating_add(tenths)
        }
    };
    NumberEntry::of(Some(figures), side.shape(format))
}

/// The degrees that stand in an entry. None: there is no such place.
pub(super) fn of(entry: &NumberEntry, side: Side, format: PositionFormat) -> Option<f64> {
    let figures = entry.number();
    let degrees = match format {
        PositionFormat::Minutes => {
            f64::from(figures / 10_000) + f64::from(figures % 10_000) / f64::from(HUNDREDTHS)
        }
        PositionFormat::Seconds => {
            let below = figures % 100_000;
            let tenths = (below / 1_000)
                .saturating_mul(600)
                .saturating_add(below % 1_000);
            f64::from(figures / 100_000) + f64::from(tenths) / f64::from(TENTHS)
        }
    };
    (degrees.abs() <= side.most()).then_some(degrees)
}
