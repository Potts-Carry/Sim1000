// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How far the numbers of the setup go: for what the crew enters, and for what a host has kept and reads again.

use serde::Deserialize;
use serde::de::{Deserializer, Error, Unexpected};

use super::{TimeSetting, TransitionAlert};

/// The highest transition altitude in feet and the highest transition level, as high as an altitude can be
/// selected. Basis: assumed.
pub(crate) const HIGHEST_FT: u16 = 50_000;
pub(crate) const HIGHEST_LEVEL: u16 = 500;
/// The largest distance of the alert of the arrival, in tenths of a nautical mile.
pub(crate) const FARTHEST: u16 = 999;
/// The longest runway that an airport can be asked for, in feet.
pub(crate) const LONGEST_FT: u16 = 25_000;

/// What stands in place of a number that the page does not take.
const WANTED: &str = "a number that the crew can enter";

fn refused<E: Error>(number: i64) -> E {
    E::invalid_value(Unexpected::Signed(number), &WANTED)
}

/// Reads a number up to `MOST`.
pub(super) fn at_most<'de, const MOST: u16, D: Deserializer<'de>>(
    from: D,
) -> Result<u16, D::Error> {
    let number = u16::deserialize(from)?;
    if number > MOST {
        return Err(refused(number.into()));
    }
    Ok(number)
}

/// Reads one of the two alerts, which is `MOST` high at the most.
pub(super) fn alert<'de, const MOST: u16, D: Deserializer<'de>>(
    from: D,
) -> Result<TransitionAlert, D::Error> {
    let alert = TransitionAlert::deserialize(from)?;
    if alert.at > MOST {
        return Err(refused(alert.at.into()));
    }
    Ok(alert)
}

/// Reads how far local time is ahead.
pub(super) fn offset<'de, D: Deserializer<'de>>(from: D) -> Result<i16, D::Error> {
    let minutes = i16::deserialize(from)?;
    if !TimeSetting::is_offset(minutes) {
        return Err(refused(minutes.into()));
    }
    Ok(minutes)
}
