// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which displays work, and what one still reaches when the other one does not.
//!
//! Each radio is in the avionics unit that talks through the display of the same number, and is lost to both
//! with that display: 02177-03b#s1-3-reversionary-mode. The units for attitude, air data and the engine and the
//! transponder have other ways.
//!
//! Not here yet: what the flight display loses while it no longer hears the other one and both work. No original
//! that was looked at says it, and it has the radios of both units until then.

use avionics_base::cause::FaultKind;
use avionics_base::readings::{Picture, Radio, Readings, UnitKind};
use avionics_base::time::Time;

use crate::unit::told;

/// From this voltage on a display works. Basis: assumed; no original that may be named here says it.
pub(crate) const LEAST_V: f64 = 9.0;

/// Whether the display of this number works at `now`: it has power, and does not say itself that its screen is
/// dark. Of one of which nobody knows it is not known that it has failed. Basis: assumed, requirement SYS-450.
pub(crate) fn works(readings: &Readings<'_>, number: u8, now: Time) -> bool {
    let display = told(readings.displays, UnitKind::Display, number, now);
    let supply = display.supply.valid();
    supply.is_none_or(|supply| supply.0 >= LEAST_V)
        && display.picture.known() != Some(Picture::Dark)
}

/// Whether the display of this number is heard by the other one: no fault says that nothing is. Only a host that
/// knows the link between them tells that fault: to the core a silent unit is one without a report.
pub(crate) fn is_heard(readings: &Readings<'_>, number: u8, now: Time) -> bool {
    // A display with several faults gives a message for each.
    !readings.faults.iter().any(|told| {
        let unit = told.from().unit();
        let is_its = unit.kind == UnitKind::Display && unit.number == number;
        is_its && told.read_at(now).fault.known() == Some(FaultKind::Silent)
    })
}

/// What this radio says at `now`. One that is not reached says nothing.
pub(crate) fn radio(readings: &Readings<'_>, kind: UnitKind, number: u8, now: Time) -> Radio {
    if works(readings, number, now) {
        told(readings.radios, kind, number, now)
    } else {
        Radio::default()
    }
}
