// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the flight display says of the unit that measures how the aircraft lies.

use avionics_base::cause::FaultKind;
use avionics_base::readings::{Attitude, Readings, State, Told, UnitKind};
use avionics_base::time::Time;

use crate::faults::{self, Faults};
use crate::unit::has_broken;

/// What there is to say. Which of the two words of an alignment stand when is assumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttitudeNotice {
    /// The unit finds out how it lies, on the ground: the aircraft is not to be moved.
    StandStill,
    /// It does so in the air, or nobody knows where: the wings are to stay level.
    WingsLevel,
    /// It is not calibrated, or its settings cannot be had.
    Calibrate,
}

/// The faults in the list of the units after which it has to be calibrated.
const TO_CALIBRATE: [&str; 3] = ["AHRS1 CAL", "AHRS1 CONFIG", "CNFG MODULE"];

/// What there is to say at `now`, with these faults beside those that come with the readings. An alignment goes
/// before a calibration, for which there is no attitude yet that it could spoil: assumed.
pub(crate) fn notice(readings: &Readings<'_>, faults: Faults, now: Time) -> Option<AttitudeNotice> {
    if aligns(readings, now) {
        let airframe = readings.airframe.map(|told| told.read_at(now));
        let on_ground = airframe.unwrap_or_default().on_ground.known();
        return Some(if on_ground == Some(true) {
            AttitudeNotice::StandStill
        } else {
            AttitudeNotice::WingsLevel
        });
    }
    let is_open = faults
        .and(faults::reported(readings, now))
        .iter()
        .any(|fault| TO_CALIBRATE.contains(&fault.head))
        || is_magnetometer_open(readings, now);
    is_open.then_some(AttitudeNotice::Calibrate)
}

/// Whether the unit works and has no attitude to give yet. One that reports that it has broken does not align. Nor
/// does one of which nothing is heard, or whose last message has become old, although there is no attitude in it
/// any more.
fn aligns(readings: &Readings<'_>, now: Time) -> bool {
    if has_broken(readings, UnitKind::Attitude, 1, now) {
        return false;
    }
    let mut messages = readings.attitude.iter();
    let its = messages.find(|told| {
        let unit = told.from().unit();
        unit.kind == UnitKind::Attitude && unit.number == 1
    });
    its.is_some_and(|told| {
        let is_new = Attitude::KIND.limits().state(told.at(), now) == State::Valid;
        let said = told.read_at(told.at());
        is_new && [said.pitch, said.bank].map(|it| it.state()) == [State::NoData; 2]
    })
}

/// Whether the magnetometer waits for its calibration, for which the list of the faults has no words.
fn is_magnetometer_open(readings: &Readings<'_>, now: Time) -> bool {
    let mut reports = readings.faults.iter();
    reports.any(|told| {
        let kind = told.from().unit().kind;
        let fault = told.read_at(now).fault.known();
        fault == Some(FaultKind::MagnetometerNotCalibrated)
            || (kind == UnitKind::Magnetometer && fault == Some(FaultKind::NotCalibrated))
    })
}

#[cfg(test)]
mod tests;
