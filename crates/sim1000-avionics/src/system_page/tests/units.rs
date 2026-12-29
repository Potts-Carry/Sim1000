// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
mod said;

use avionics_base::cause::FaultKind;

use super::*;
use crate::faults::Faults;

impl Aircraft {
    /// Whether each unit in sight works, by its name.
    fn works(&self) -> Vec<(&'static str, bool)> {
        let units = self.page().units.into_iter().flatten();
        units.map(|unit| (unit.name, unit.works)).collect()
    }

    fn working(&self) -> Vec<&'static str> {
        let all = self.works().into_iter();
        all.filter(|(_, works)| *works)
            .map(|(name, _)| name)
            .collect()
    }
}

/// [2: SYS-454]
#[test]
fn the_units_stand_by_the_alphabet_and_the_list_goes_on_below() {
    let mut aircraft = Aircraft::new();
    let names = |aircraft: &Aircraft| -> Vec<_> {
        aircraft.works().into_iter().map(|(name, _)| name).collect()
    };
    let first = names(&aircraft);
    assert_eq!((first.len(), first[0], first[15]), (LINES, "ADC1", "PFD1"));
    assert_eq!(aircraft.page().units_of, [0, 17]);
    aircraft.step(&[UNITS, Act::SmallFms(20)]);
    let rest = names(&aircraft);
    assert_eq!((rest[0], rest[15]), ("AHRS1", "XPDR1"));
    assert_eq!(aircraft.page().units_of, [1, 17]);
    let mut all = first;
    all.extend(rest.last());
    assert!(all.is_sorted());
}

/// A unit works that says something and has not failed. Of the second avionics unit the navigation radio is heard, so
/// the unit is reached, and its other radio has failed.
///
/// [2: SYS-094 normal] [2: DBM-027 normal] [2: SYS-454 normal]
#[test]
fn a_unit_that_is_heard_has_the_check_mark() {
    let aircraft = Aircraft::new();
    let there = [
        "AHRS1", "COM1", "GS2", "IAU1", "IAU2", "MFD1", "NAV2", "PFD1",
    ];
    assert_eq!(aircraft.working(), there);
}

/// [2: SYS-094 failure] [2: DBM-027 failure] [2: SYS-454 failure]
#[test]
fn a_unit_that_has_broken_or_is_not_reached_has_the_cross() {
    let mut aircraft = Aircraft::new();
    aircraft.faults = [(UnitKind::Attitude, 1, FaultKind::Hardware)].to_vec();
    aircraft.step(&[]);
    assert!(!aircraft.working().contains(&"AHRS1"));
    // A fault that leaves the unit at work is none.
    aircraft.faults = [(UnitKind::Attitude, 1, FaultKind::NotCalibrated)].to_vec();
    aircraft.step(&[]);
    assert!(aircraft.working().contains(&"AHRS1"));
    aircraft.lies = false;
    aircraft.step(&[]);
    assert!(!aircraft.working().contains(&"AHRS1"));
    // The two radios of one unit are gone, and with them the unit and what hears the glideslope.
    aircraft.radios.clear();
    aircraft.step(&[]);
    assert_eq!(aircraft.working(), ["MFD1", "PFD1"]);
    aircraft.faults = [(UnitKind::Display, 1, FaultKind::Hardware)].to_vec();
    aircraft.step(&[]);
    assert_eq!(aircraft.working(), ["MFD1"]);
}

/// The list of the messages and this page say the same of a unit, also when only the host knows what it lacks.
///
/// [2: SYS-454 failure]
#[test]
fn a_fault_that_the_host_tells_crosses_its_unit() {
    let mut aircraft = Aircraft::new();
    aircraft.step(&[]);
    assert!(aircraft.working().contains(&"COM1"));
    let head = "COM #1 INOP - VOLT";
    aircraft
        .deck
        .take_faults(Faults::of(|fault| fault.head == head));
    aircraft.step(&[]);
    assert!(!aircraft.working().contains(&"COM1"));
    aircraft.deck.take_faults(Faults::NONE);
    aircraft.step(&[]);
    assert!(aircraft.working().contains(&"COM1"));
}
