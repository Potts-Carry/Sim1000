// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Tests transponder OFF and TEST states reported via `readings::Transponder`.

use super::*;

fn key_state(flight: &Flight, label: &str) -> Option<(Look, Option<bool>)> {
    let keys = flight.deck.flight_display().unwrap().unit.shown().softkeys;
    keys.into_iter()
        .flatten()
        .find(|key| key.label == label)
        .map(|key| (key.look, key.bar))
}

/// [2: CNS-199]
#[test]
fn off_and_test_states_are_shown_without_failing_and_keep_mode_keys_ready() {
    let mut flight = Flight::new();
    flight.has = readings::Transponder {
        code: Reading::told(code(0o4521)),
        mode: Reading::no_data(),
        is_on: Reading::told(false),
        ..readings::Transponder::default()
    };
    flight.press(&[XPDR]);
    let status = flight.status();
    assert_eq!(status.mode, ShownMode::Off);
    assert_eq!(status.code, [Some(4), Some(5), Some(2), Some(1)]);
    assert!(!status.identifies && !status.replies);
    assert_eq!(
        key_state(&flight, "Standby"),
        Some((Look::Plain, Some(false)))
    );
    assert_eq!(key_state(&flight, "ALT"), Some((Look::Plain, Some(false))));
    assert_eq!(key_state(&flight, "VFR"), Some((Look::Plain, Some(false))));
    assert_eq!(key_state(&flight, "Ident"), Some((Look::Subdued, None)));

    // VFR and ALT softkeys still ask the transponder while it reports off.
    flight.press(&[VFR]);
    assert_eq!(flight.status().code, [Some(1), Some(2), Some(0), Some(0)]);
    flight.press(&[ALTITUDE]);
    flight.has.is_on = Reading::told(true);
    flight.press(&[]);
    assert_eq!(flight.status().mode, ShownMode::Mode(Mode::Altitude));

    // Self-test overrides mode without failing, and wakes via Standby.
    flight.wait(ON_ITS_WAY);
    flight.has.testing = Reading::told(true);
    flight.has.mode = Reading::no_data();
    flight.press(&[]);
    assert_eq!(flight.status().mode, ShownMode::Test);
    assert_eq!(key_state(&flight, "Ident"), Some((Look::Subdued, None)));
    flight.press(&[STANDBY]);
    flight.has.testing = Reading::told(false);
    flight.press(&[]);
    assert_eq!(flight.status().mode, ShownMode::Mode(Mode::Standby));
}

/// [2: CNS-199]
#[test]
fn off_without_code_shows_blanks_and_real_failure_stays_failed() {
    let mut flight = Flight::new();
    flight.has = readings::Transponder {
        code: Reading::no_data(),
        mode: Reading::no_data(),
        is_on: Reading::told(false),
        ..readings::Transponder::default()
    };
    flight.press(&[XPDR]);
    let status = flight.status();
    assert_eq!(status.mode, ShownMode::Off);
    assert_eq!(status.code, [None; 4]);
    assert_eq!(key_state(&flight, "Code"), Some((Look::Plain, None)));

    flight.has.is_on = Reading::no_data();
    flight.press(&[]);
    assert_eq!(
        flight
            .deck
            .flight_display()
            .unwrap()
            .unit
            .shown()
            .transponder,
        None
    );
    assert_eq!(
        key_state(&flight, "ALT"),
        Some((Look::Subdued, Some(false)))
    );
    assert_eq!(
        key_state(&flight, "VFR"),
        Some((Look::Subdued, Some(false)))
    );
}
