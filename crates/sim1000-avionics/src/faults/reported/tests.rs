// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use core::time::Duration;
use std::vec::Vec;

use avionics_base::readings::{Message, Reading, Report};

use super::*;
use crate::faults::all;

/// A misspelt head would leave a fault without its message.
#[test]
fn every_head_stands_once_in_the_list() {
    let kinds = [
        (UnitKind::Attitude, "AHRS"),
        (UnitKind::AirData, "ADC"),
        (UnitKind::SatelliteReceiver, "GPS"),
        (UnitKind::Standby, "-"),
        (UnitKind::Display, "D"),
        (UnitKind::Magnetometer, "MAG"),
        (UnitKind::EngineInterface, "EAU"),
        (UnitKind::Com, "COM"),
        (UnitKind::Nav, "NAV"),
        (UnitKind::Transponder, "XPDR"),
        (UnitKind::AudioPanel, "AUD"),
        (UnitKind::Bus, "-"),
    ];
    let mut found = 0;
    for (kind, name) in kinds {
        for number in 1..=3 {
            // The second display is the first of the other kind.
            let digit = if number == 2 && kind != UnitKind::Display {
                '2'
            } else {
                '1'
            };
            for fault in FaultKind::ALL {
                let Some(head) = head(Unit { kind, number }, fault) else {
                    continue;
                };
                assert_eq!(all().filter(|it| it.head == head).count(), 1, "{head}");
                let is_without_number = head == "CNFG MODULE";
                assert!(is_without_number || head.contains(digit), "{head}");
                assert!(is_without_number || head.contains(name), "{head}");
                found += 1;
            }
        }
    }
    assert_eq!(found, 45);
}

/// [2: ANN-353]
#[test]
fn the_reports_last_as_long_as_their_units_send_them() {
    let start = Time::START;
    let report = |number, fault| {
        let fault = Reading::told(fault);
        Message::measured(start, UnitKind::Com, number, Report { fault })
    };
    // That message is about two such units whose models differ.
    let attitude = |fault| {
        let fault = Reading::told(fault);
        Message::measured(start, UnitKind::Attitude, 1, Report { fault })
    };
    let faults = [
        report(2, FaultKind::Temperature),
        report(1, FaultKind::PowerSupply),
        // There are no words for it.
        report(1, FaultKind::AntennaOpen),
        attitude(FaultKind::FieldModelInvalid),
    ];
    let readings = Readings {
        faults: &faults,
        ..Readings::NONE
    };
    let heads = |now| -> Vec<_> { reported(&readings, now).iter().map(|it| it.head).collect() };
    assert_eq!(heads(start), ["COM #1 INOP - VOLT", "COM2 TEMP"]);
    let later = |seconds| start.after(Duration::from_secs(seconds));
    assert_eq!(heads(later(2)).len(), 2);
    assert_eq!(heads(later(3)).len(), 0);
    assert_eq!(reported(&Readings::NONE, start), Faults::NONE);
}
