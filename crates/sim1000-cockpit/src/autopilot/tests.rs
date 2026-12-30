// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

/// [2: ESP-038 normal]
#[test]
fn the_aircraft_has_an_autopilot_whose_pushes_a_hand_overcomes() {
    let mut deck = Box::<Deck>::default();
    assert!(deck.servo_demand().is_none());
    assert_eq!(install_autopilot(&mut deck), Some(0.45));
    let asked = deck.servo_demand().unwrap();
    assert_eq!((asked.follow, asked.push), Default::default());
}

/// Neither one that cannot be read nor one that contradicts itself becomes a weaker autopilot.
#[test]
fn a_table_that_is_refused_installs_nothing() {
    let mut deck = Box::<Deck>::default();
    let bent = OF_172S.replacen("greatest pitch\tdeg\t20", "greatest pitch\tdeg\t-20", 1);
    assert_ne!(bent, OF_172S);
    for (table, is_read) in [("", false), (bent.as_str(), true)] {
        let why = install(&mut deck, table).unwrap_err();
        assert_eq!(matches!(why, NoAutopilot::Fault(_)), is_read, "{why}");
        assert!(deck.servo_demand().is_none());
    }
}
