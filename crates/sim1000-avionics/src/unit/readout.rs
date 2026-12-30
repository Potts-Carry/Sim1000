// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the units of the aircraft say, as a display reads it.

use avionics_base::cause::FaultKind;
use avionics_base::laws;
use avionics_base::readings::{
    AirData, AltimeterSetting, Attitude, Bearing, Degrees, Failure, Feet, Heading, Knots, Message,
    Range, Reading, Readings, State, Told, UnitKind,
};
use avionics_base::time::Time;

use crate::flight_display::Marker;

/// What the altitude can be when the altimeter is set. It is no limit of the aircraft. Basis: assumed.
const ALTITUDE_FT: Option<Range<Feet>> = Range::new(-4_000.0, 62_000.0);
/// What fits into the three figures of its box.
const TRUE_AIRSPEED_KT: Option<Range<Knots>> = Range::new(0.0, 999.0);
/// Every direction there is.
const ROUND: Option<Range<Bearing>> = Range::new(0.0, 360.0);

/// What unit `number` of its `kind` says at `now`. Without a message nothing is known.
pub(crate) fn told<T: Told + Default>(
    messages: &[Message<T>],
    kind: UnitKind,
    number: u8,
    now: Time,
) -> T {
    let mut messages = messages.iter();
    let its = messages.find(|told| {
        let unit = told.from().unit();
        unit.kind == kind && unit.number == number
    });
    its.map(|told| told.read_at(now)).unwrap_or_default()
}

/// What the first unit of its `kind` says, which this display goes by. The standby instrument
/// measures the same and is none of them.
pub(super) fn first<T: Told + Default>(messages: &[Message<T>], kind: UnitKind, now: Time) -> T {
    told(messages, kind, 1, now)
}

/// Whether this unit reports that it has broken. One with several faults gives a message for each, in any order.
pub(crate) fn has_broken(readings: &Readings<'_>, kind: UnitKind, number: u8, now: Time) -> bool {
    let mut reports = readings.faults.iter();
    reports.any(|told| {
        let unit = told.from().unit();
        let fault = told.read_at(now).fault.known();
        unit.kind == kind && unit.number == number && fault == Some(FaultKind::Hardware)
    })
}

/// How a value stands of a unit that reports that it has broken: that counts and no value beside it.
const BROKEN: State = State::Failed(Failure::Told);

/// How the aircraft lies.
pub(crate) fn attitude(readings: &Readings<'_>, now: Time) -> Attitude {
    let said: Attitude = first(readings.attitude, UnitKind::Attitude, now);
    if has_broken(readings, UnitKind::Attitude, 1, now) {
        said.outdated(BROKEN)
    } else {
        said
    }
}

/// Where its nose points. How the magnetometer is stays as it was said, since that is a unit of its own.
pub(crate) fn nose(readings: &Readings<'_>, now: Time) -> Heading {
    let mut said: Heading = first(readings.heading, UnitKind::Attitude, now);
    if has_broken(readings, UnitKind::Attitude, 1, now) {
        said.magnetic = said.magnetic.outdated(BROKEN);
    }
    said
}

/// How far magnetic north lies to the east of true north where the aircraft is.
pub(crate) fn variation(readings: &Readings<'_>, now: Time) -> Reading<Degrees> {
    let told = readings.variation.map(|told| told.read_at(now));
    told.unwrap_or_default().east
}

/// The marker beacon that is heard. Of two that are heard it is the one nearer to the runway. Basis: assumed.
pub(crate) fn marker(readings: &Readings<'_>, now: Time) -> Option<Marker> {
    let markers = first(readings.markers, UnitKind::MarkerReceiver, now);
    let heard = [
        (markers.inner, Marker::Inner),
        (markers.middle, Marker::Middle),
        (markers.outer, Marker::Outer),
    ];
    let mut heard = heard.into_iter().filter(|(is, _)| is.known() == Some(true));
    heard.next().map(|(_, marker)| marker)
}

/// The true airspeed, which needs the Mach number and the temperature of the air outside.
pub(crate) fn true_airspeed(air: &AirData) -> Reading<Knots> {
    let Some(range) = TRUE_AIRSPEED_KT else {
        return Reading::no_data();
    };
    let Some(outside) = air.outside_temperature.valid() else {
        // It is missing for the reason for which the temperature is.
        return air.outside_temperature.map(range, |_| f64::NAN);
    };
    air.mach.map(range, |mach| {
        laws::true_airspeed(mach, outside).map_or(f64::NAN, |speed| speed.0)
    })
}

/// The altitude at the pressure altitude `pressure`, when the altimeter is set to `setting`.
pub(crate) fn altitude(pressure: Reading<Feet>, setting: AltimeterSetting) -> Reading<Feet> {
    let Some(range) = ALTITUDE_FT else {
        return Reading::no_data();
    };
    pressure.map(range, |pressure| {
        laws::altitude(pressure, setting).map_or(f64::NAN, |altitude| altitude.0)
    })
}

/// The same direction from 1 to 360 degrees.
pub(crate) fn once_round(degrees: i32) -> u16 {
    let into = degrees.saturating_sub(1).checked_rem_euclid(360);
    let into = u16::try_from(into.unwrap_or_default()).unwrap_or_default();
    into.saturating_add(1)
}

/// A direction from magnetic north, which lies `variation` to the east of true north.
pub(crate) fn magnetic(
    direction: Reading<Bearing>,
    variation: Reading<Degrees>,
) -> Reading<Bearing> {
    let (Some(range), Some(variation)) = (ROUND, variation.valid()) else {
        // Without the variation a direction from the other north is not known.
        return match direction.valid() {
            Some(_) => Reading::no_data(),
            None => direction,
        };
    };
    direction.map(range, |direction| {
        let turned = direction.0 - variation.0;
        if turned < 0.0 {
            // Next to a whole turn the sum may be rounded up to it.
            let whole = turned + 360.0;
            if whole < 360.0 { whole } else { 0.0 }
        } else if turned >= 360.0 {
            turned - 360.0
        } else {
            turned
        }
    })
}
