// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The numbers by which the way down is guided, from their table.

use avionics_plan::DescentRules;
use avionics_scales::table::{TableError, entries};

/// The names in the table with their units, in its order.
const NAMES: [(&str, &str); 13] = [
    ("usual angle", "deg"),
    ("steepest angle", "deg"),
    ("fastest descent", "ft/min"),
    ("too high", "ft"),
    ("two dots", "ft"),
    ("beside the course", "nm"),
    ("off the track", "deg"),
    ("below the target", "ft"),
    ("before the top", "s"),
    ("again", "s"),
    ("least descent", "ft"),
    ("step of the angle", "deg"),
    ("step of the rate", "ft/min"),
];

/// The table cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum VerticalNumbersError {
    /// It is no table of these numbers.
    #[error(transparent)]
    Table(#[from] TableError),
    /// Another name or unit than the one whose turn it is.
    #[error("line {line}: another number stands here")]
    OtherNumber {
        /// Where.
        line: usize,
    },
    /// No number above zero.
    #[error("line {line}: this is no number above zero")]
    NoNumber {
        /// Where.
        line: usize,
    },
    /// Numbers are missing at its end, or there are more than there should be.
    #[error("there are other numbers than those of the path")]
    OtherCount,
}

/// What the table says.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Numbers {
    /// What the core has to know.
    pub(super) rules: DescentRules,
    /// How far the path lies away at the second dot, feet.
    pub(super) two_dots_ft: f64,
    /// The farthest beside the course, nautical miles.
    pub(super) beside_nm: f64,
    /// The farthest off the track, degrees.
    pub(super) off_deg: f64,
    /// The farthest below the target, feet.
    pub(super) below_ft: f64,
    /// So many seconds before the top the crew is told.
    pub(super) before_s: f64,
    /// With so many more it is taken back.
    pub(super) again_s: f64,
    /// The shortest descent that is told, feet.
    pub(super) least_ft: f64,
    /// By so much a click changes the angle, degrees.
    pub(super) angle_step_deg: f64,
    /// And by so much the rate, feet per minute.
    pub(super) rate_step_fpm: f64,
}

impl Numbers {
    /// Those of this deck.
    pub(super) fn load() -> Result<Self, VerticalNumbersError> {
        Self::read(include_str!("../../data/vertical-navigation.tsv"))
    }

    pub(super) fn read(text: &str) -> Result<Self, VerticalNumbersError> {
        let mut values = [0.0; NAMES.len()];
        let mut places = values.iter_mut().zip(NAMES);
        for entry in entries(text, ["rows", "name", "value", "unit"])? {
            let entry = entry?;
            let (line, [_, name, value, unit]) = (entry.line, entry.cells);
            let (place, named) = places.next().ok_or(VerticalNumbersError::OtherCount)?;
            if (name, unit) != named {
                return Err(VerticalNumbersError::OtherNumber { line });
            }
            let value = value.parse().ok();
            let value = value.filter(|value: &f64| value.is_finite() && *value > 0.0);
            *place = value.ok_or(VerticalNumbersError::NoNumber { line })?;
        }
        if places.next().is_some() {
            return Err(VerticalNumbersError::OtherCount);
        }
        let [
            usual_deg,
            steepest_deg,
            fastest_fpm,
            above_steepest_ft,
            two_dots_ft,
            beside_nm,
            off_deg,
            below_ft,
            before_s,
            again_s,
            least_ft,
            angle_step_deg,
            rate_step_fpm,
        ] = values;
        Ok(Self {
            rules: DescentRules {
                usual_deg,
                steepest_deg,
                fastest_fpm,
                above_steepest_ft,
                // Once the crew is no longer told of it, the descent has not begun either.
                begins_again_s: before_s + again_s,
            },
            two_dots_ft,
            beside_nm,
            off_deg,
            below_ft,
            before_s,
            again_s,
            least_ft,
            angle_step_deg,
            rate_step_fpm,
        })
    }
}
