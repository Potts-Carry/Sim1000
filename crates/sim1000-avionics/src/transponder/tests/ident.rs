// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Reflecting transponder identification reported externally and timing out unconfirmed requests.

use super::*;

/// [2: CNS-016, CNS-138]
#[test]
fn identifying_follows_external_reports_and_clears_when_lost() {
    let mut flight = Flight::new();
    flight.press(&[]);
    assert!(!flight.status().identifies);

    // Ident triggered elsewhere (e.g. yoke button) shows immediately without a bezel press.
    flight.has.identifying = Reading::told(true);
    flight.press(&[]);
    assert!(flight.status().identifies);

    // Turning false clears immediately.
    flight.has.identifying = Reading::told(false);
    flight.press(&[]);
    assert!(!flight.status().identifies);

    // Losing the reading also clears immediately instead of holding for 18 s.
    flight.has.identifying = Reading::told(true);
    flight.press(&[]);
    assert!(flight.status().identifies);
    flight.has.identifying = Reading::no_data();
    flight.press(&[]);
    assert!(!flight.status().identifies);
}

/// [2: CNS-138]
#[test]
fn bezel_ident_waits_for_confirmation_then_drops_if_transponder_stays_false() {
    let mut flight = Flight::new();
    flight.has.identifying = Reading::told(false);
    flight.press(&[IDENTIFY]);
    assert!(flight.status().identifies);

    flight.wait(PATIENCE - STEP);
    assert!(flight.status().identifies);

    flight.press(&[]);
    assert!(!flight.status().identifies);
}

/// [2: CNS-138]
#[test]
fn bezel_ident_without_reporting_field_lasts_eighteen_seconds() {
    let mut flight = Flight::new();
    flight.has.identifying = Reading::no_data();
    flight.press(&[IDENTIFY]);
    assert!(flight.status().identifies);

    flight.wait(IDENTIFIES - STEP);
    assert!(flight.status().identifies);

    flight.press(&[]);
    assert!(!flight.status().identifies);
}

/// [2: CNS-016]
#[test]
fn external_ident_is_hidden_in_standby_and_shown_once_answering() {
    let mut flight = Flight::new();
    flight.has.mode = Reading::told(Mode::Standby);
    flight.has.identifying = Reading::told(true);
    flight.press(&[]);
    assert!(!flight.status().identifies);

    flight.has.mode = Reading::told(Mode::Altitude);
    flight.press(&[]);
    assert!(flight.status().identifies);
}

#[test]
fn event_clears_asked_ident() {
    let mut flight = Flight::new();
    flight.has.identifying = Reading::no_data();
    flight.press(&[IDENTIFY]);
    assert!(flight.status().identifies);

    let event = flight
        .events
        .happen(flight.now, Of::Deck, Happening::Rewind);
    flight.deck.hear(&event).unwrap();
    flight.press(&[]);
    assert!(!flight.status().identifies);
}
