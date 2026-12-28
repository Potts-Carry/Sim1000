// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What a display still reaches when the other one has no power.
//!
//! Each radio is in the avionics unit that talks through the display of the same number, and is lost to both
//! with that display: 02177-03b#s1-3-reversionary-mode. The units for attitude, air data and the engine and the
//! transponder have other ways.

use avionics_base::readings::{Radio, Readings, UnitKind};
use avionics_base::time::Time;

use crate::unit::told;

/// From this voltage on a display works. Basis: assumed; no original that may be named here says it.
pub(crate) const LEAST_V: f64 = 9.0;

/// Whether the display of this number has power at `now`. Of one whose supply nobody knows it is not
/// known that it has none.
pub(crate) fn has_power(readings: &Readings<'_>, number: u8, now: Time) -> bool {
    let display = told(readings.displays, UnitKind::Display, number, now);
    display
        .supply
        .valid()
        .is_none_or(|supply| supply.0 >= LEAST_V)
}

/// What this radio says at `now`. One that is not reached says nothing.
pub(crate) fn radio(readings: &Readings<'_>, kind: UnitKind, number: u8, now: Time) -> Radio {
    if has_power(readings, number, now) {
        told(readings.radios, kind, number, now)
    } else {
        Radio::default()
    }
}
