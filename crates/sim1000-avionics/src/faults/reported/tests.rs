// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use core::time::Duration;
use std::format;
use std::vec::Vec;

use avionics_base::readings::{Message, Reading, Report};

use super::*;
use crate::faults::all;

/// Whether this message tells of that fault. That the settings are missing is told of the module that keeps them, for a
/// unit that has one.
fn tells(message: &crate::faults::Fault, fault: FaultKind, has_module: bool) -> bool {
    let text = format!("{} {}", message.head, message.words).to_lowercase();
    let has = |words: &[&str]| words.iter().any(|word| text.contains(word));
    let is_of_module = has(&["module"]);
    match fault {
        FaultKind::NotCalibrated => has(&[" cal"]),
        FaultKind::ConfigurationError => !is_of_module && has(&["config"]),
        FaultKind::ConfigurationMissing => is_of_module == has_module && has(&["config"]),
        FaultKind::FieldModelOutOfDate => has(&["field model needs update"]),
        FaultKind::Hardware => has(&["internal fault", "is inoperative"]),
        FaultKind::PowerSupply => has(&["volt"]),
        FaultKind::Temperature => !is_of_module && has(&["temp", "cooling"]),
        _ => false,
    }
}

/// A misspelt head would leave a fault without its message, and the head of another one would tell of what is not so.
///
/// [2: ANN-353 normal]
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
                let messages: Vec<_> = all().filter(|it| it.head == head).collect();
                let [message] = messages[..] else {
                    panic!("{head}: {messages:?}");
                };
                let has_module =
                    number == 1 && matches!(kind, UnitKind::Display | UnitKind::EngineInterface);
                assert!(tells(&message, fault, has_module), "{fault:?}: {message:?}");
                let is_without_number = head == "CNFG MODULE";
                assert!(is_without_number || head.contains(digit), "{head}");
                assert!(is_without_number || head.contains(name), "{head}");
                // The module with the settings of a unit is another part.
                let says_so = head.contains("FAIL") || head.contains(&format!("{digit} INOP"));
                let unit = Unit { kind, number };
                assert_eq!(stops(unit, fault), says_so, "{head}");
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
