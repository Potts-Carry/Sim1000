// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Restoring the last non-visual transponder code regardless of how it was set.

use super::*;

/// [2: CNS-132]
#[test]
fn visual_restores_the_latest_non_visual_code_from_external_or_digit_changes() {
    // External change after toggling VFR back to 4521.
    let mut flight = Flight::new();
    flight.press(&[XPDR]);
    flight.press(&[VFR]);
    flight.press(&[VFR]);
    for number in [0o5555, 0o1200] {
        flight.has.code = Reading::told(code(number));
        flight.wait(PATIENCE);
    }
    flight.asked.clear();
    flight.press(&[VFR]);
    assert_eq!(flight.codes(), [0o5555]);

    // Digit entry to 5555, then to 1200 (still on the Code level).
    let mut flight = Flight::new();
    flight.digits(&[5, 5, 5, 5]);
    flight.wait(TAKES_EFFECT + PATIENCE);
    flight.press(&[digit(1), digit(2), digit(0), digit(0)]);
    flight.wait(TAKES_EFFECT + PATIENCE);
    flight.press(&[BACK]);
    flight.asked.clear();
    flight.press(&[VFR]);
    assert_eq!(flight.codes(), [0o5555]);
}

/// Even if VFR is pressed before the transponder echoes a newly entered code, VFR restores that
/// code while the request is in flight, and reverts to the transponder's code if refused.
///
/// [2: CNS-132]
#[test]
fn visual_tracks_pending_code_and_reverts_when_transponder_refuses() {
    let mut flight = Flight::new();
    flight.obeys = false;
    flight.digits(&[5, 5, 5, 5]);
    flight.wait(TAKES_EFFECT);
    flight.press(&[BACK, VFR]);
    assert_eq!(flight.codes(), [0o5555, 0o1200]);
    flight.press(&[VFR]);
    assert_eq!(flight.codes(), [0o5555, 0o1200, 0o5555]);

    flight.wait(PATIENCE + STEP);
    flight.asked.clear();
    flight.has.code = Reading::told(Code::VISUAL);
    flight.press(&[]);
    flight.press(&[VFR]);
    assert_eq!(flight.codes(), [0o4521]);
}
