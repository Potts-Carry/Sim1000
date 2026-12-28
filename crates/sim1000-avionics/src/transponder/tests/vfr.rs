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

/// Refusing a newly entered code while the transponder reports 1200 (with or without a prior
/// code), or rewinding before confirmation, must not overwrite the remembered non-visual code.
///
/// [2: CNS-132]
#[test]
fn refused_or_rewound_code_on_visual_does_not_overwrite_former_code() {
    let mut fresh = Flight {
        deck: Deck::default(),
        events: Events::new(),
        now: Time::START,
        has: readings::Transponder {
            code: Reading::told(Code::VISUAL),
            mode: Reading::told(Mode::Altitude),
            ..readings::Transponder::default()
        },
        on_ground: Reading::told(false),
        obeys: false,
        volts: 28.0,
        asked: Vec::new(),
    };
    fresh.press(&[]);
    fresh.digits(&[5, 5, 5, 5]);
    fresh.wait(TAKES_EFFECT + PATIENCE + STEP);
    fresh.asked.clear();
    fresh.press(&[BACK, VFR]);
    assert_eq!(fresh.asked, []);

    let mut prior = Flight::new();
    prior.press(&[XPDR, VFR]);
    prior.obeys = false;
    prior.press(&[CODE, digit(5), digit(5), digit(5), digit(5)]);
    prior.wait(TAKES_EFFECT + PATIENCE + STEP);
    prior.asked.clear();
    prior.press(&[BACK, VFR]);
    assert_eq!(prior.codes(), [0o4521]);

    let mut rewound = Flight::new();
    rewound.press(&[XPDR, VFR]);
    rewound.obeys = false;
    rewound.press(&[CODE, digit(5), digit(5), digit(5), digit(5)]);
    rewound.wait(TAKES_EFFECT);
    let event = rewound
        .events
        .happen(rewound.now, Of::Deck, Happening::Rewind);
    rewound.deck.hear(&event).unwrap();
    rewound.asked.clear();
    rewound.press(&[BACK, VFR]);
    assert_eq!(rewound.codes(), [0o4521]);
}

/// The former code belongs to the flight in which it was set.
///
/// [2: CNS-132]
#[test]
fn a_new_flight_does_not_get_the_code_of_the_one_before() {
    for begins in [false, true] {
        let mut flight = Flight::new();
        flight.press(&[XPDR, VFR]);
        if begins {
            flight.deck.new_flight();
        }
        flight.press(&[]);
        flight.asked.clear();
        flight.press(&[VFR]);
        let former: &[u16] = if begins { &[] } else { &[0o4521] };
        assert_eq!(flight.codes(), former);
        // What the transponder has in the new flight is remembered as ever.
        flight.has.code = Reading::told(code(0o6666));
        flight.wait(PATIENCE);
        flight.asked.clear();
        flight.press(&[VFR, VFR]);
        assert_eq!(flight.codes().last(), Some(&0o6666));
    }
}
