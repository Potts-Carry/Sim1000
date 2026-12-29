// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The faults that come with the readings, by the words of the list. A report says what is wrong with a unit and
//! not how a deck calls that, and which of its faults that is follows from the words. One without words that fit
//! has no message.
//!
//! A report about the temperature or the supply does not say on which side of its limits that is. Where the list
//! has one message about it, that is the one. A transponder has one for too hot and one for too cold, and none of
//! them is shown. That the magnetic models of two attitude units differ is no fault that one of them can have.

use avionics_base::cause::FaultKind;
use avionics_base::readings::{Readings, Unit, UnitKind};
use avionics_base::time::Time;

use super::Faults;

/// The faults that the units report at `now`.
pub(crate) fn reported(readings: &Readings<'_>, now: Time) -> Faults {
    let mut heads = readings.faults.iter().filter_map(|told| {
        let fault = told.read_at(now).fault.known()?;
        head(told.from().unit(), fault)
    });
    // Almost always there is none.
    let Some(first) = heads.next() else {
        return Faults::NONE;
    };
    Faults::of(|fault| fault.head == first || heads.clone().any(|head| fault.head == head))
}

/// Whether `unit` is not at work with this `fault`. The list says so with `INOP` or `FAIL`. It has no words for the
/// hardware of each unit, but one whose hardware has failed is not at work either.
pub(crate) const fn stops(unit: Unit, fault: FaultKind) -> bool {
    use FaultKind::{
        ConfigurationError, ConfigurationMissing, Hardware, NotCalibrated, PowerSupply, Temperature,
    };
    matches!(
        (unit.kind, fault),
        (_, Hardware)
            | (UnitKind::Com, NotCalibrated | PowerSupply)
            | (
                UnitKind::Nav,
                NotCalibrated | ConfigurationError | ConfigurationMissing
            )
            | (UnitKind::SatelliteReceiver, NotCalibrated)
            | (
                UnitKind::EngineInterface,
                NotCalibrated | ConfigurationError | Temperature | PowerSupply
            )
    )
}

/// The head of the message for this fault of this unit.
const fn head(unit: Unit, fault: FaultKind) -> Option<&'static str> {
    use FaultKind::{
        ConfigurationError, ConfigurationMissing, FieldModelOutOfDate, Hardware, NotCalibrated,
        PowerSupply, Temperature,
    };
    Some(match (unit.kind, unit.number, fault) {
        (UnitKind::Attitude, 1, NotCalibrated) => "AHRS1 CAL",
        (UnitKind::Attitude, 1, ConfigurationError | ConfigurationMissing) => "AHRS1 CONFIG",
        (UnitKind::Attitude, 1, FieldModelOutOfDate) => "AHRS1 SERVICE",
        (UnitKind::Display, 1, ConfigurationMissing) => "CNFG MODULE",
        (UnitKind::Display, 1, ConfigurationError) => "PFD1 CONFIG",
        (UnitKind::Display, 1, Temperature) => "PFD1 COOLING",
        (UnitKind::Display, 1, PowerSupply) => "PFD1 VOLTAGE",
        (UnitKind::Display, 2, ConfigurationError | ConfigurationMissing) => "MFD1 CONFIG",
        (UnitKind::Display, 2, Temperature) => "MFD1 COOLING",
        (UnitKind::Display, 2, PowerSupply) => "MFD1 VOLTAGE",
        (UnitKind::EngineInterface, 1, NotCalibrated) => "EAU #1 INOP - CAL",
        (UnitKind::EngineInterface, 1, ConfigurationError) => "EAU #1 INOP - CNFG",
        (UnitKind::EngineInterface, 1, ConfigurationMissing) => "EAU #1 CM INOP - COMM",
        (UnitKind::EngineInterface, 1, Hardware) => "EAU #1 INOP - INTRL",
        (UnitKind::EngineInterface, 1, Temperature) => "EAU #1 INOP - TEMP",
        (UnitKind::EngineInterface, 1, PowerSupply) => "EAU #1 INOP - VOLT",
        (UnitKind::Transponder, 1, ConfigurationError | ConfigurationMissing) => "XPDR1 CONFIG",
        (UnitKind::AudioPanel, 1, ConfigurationError | ConfigurationMissing) => "AUD1 CONFIG",
        (UnitKind::AudioPanel, 1, Hardware) => "AUD1 FAIL",
        (_, 1, _) => return of_a_radio(unit.kind, fault, true),
        (_, 2, _) => return of_a_radio(unit.kind, fault, false),
        _ => return None,
    })
}

/// The same for a radio, of which there are two of each kind.
const fn of_a_radio(kind: UnitKind, fault: FaultKind, is_first: bool) -> Option<&'static str> {
    use FaultKind::{
        ConfigurationError, ConfigurationMissing, Hardware, NotCalibrated, PowerSupply, Temperature,
    };
    let [first, second] = match (kind, fault) {
        (UnitKind::Com, NotCalibrated) => ["COM #1 INOP - CAL", "COM #2 INOP - CAL"],
        (UnitKind::Com, ConfigurationError | ConfigurationMissing) => {
            ["COM1 CONFIG", "COM2 CONFIG"]
        }
        (UnitKind::Com, Hardware) => ["COM #1 INOP - INTRL", "COM #2 INOP - INTRL"],
        (UnitKind::Com, PowerSupply) => ["COM #1 INOP - VOLT", "COM #2 INOP - VOLT"],
        (UnitKind::Com, Temperature) => ["COM1 TEMP", "COM2 TEMP"],
        (UnitKind::Nav, NotCalibrated) => ["NAV #1 INOP - CAL", "NAV #2 INOP - CAL"],
        (UnitKind::Nav, ConfigurationError | ConfigurationMissing) => {
            ["NAV #1 INOP - CONFIG", "NAV #2 INOP - CONFIG"]
        }
        (UnitKind::Nav, Hardware) => ["NAV #1 INOP - INTRL", "NAV #2 INOP - INTRL"],
        (UnitKind::SatelliteReceiver, NotCalibrated) => ["GPS #1 INOP - CAL", "GPS #2 INOP - CAL"],
        _ => return None,
    };
    Some(if is_first { first } else { second })
}

#[cfg(test)]
mod tests;
