// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Radios with one known frequency and one unknown frequency.

use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::Failure;

use super::*;

/// [2: CNS-200]
#[test]
fn unknown_standby_keeps_active_visible_and_allows_emergency_hold() {
    let mut deck = Deck::default();
    let mut now = Time::START.after(STEP);
    let events = Events::new();
    let step = |deck: &mut Deck, now: Time, hands: &[Hand]| {
        let range = Range::new(100_000.0, 140_000.0).unwrap();
        let com1 = Message::measured(
            now,
            UnitKind::Com,
            1,
            Radio {
                active: Reading::measured(121_900.0, range),
                standby: Reading::failed(Failure::Told),
                ..Radio::default()
            },
        );
        let readings = Readings {
            radios: &[com1],
            ..Readings::NONE
        };
        let hands: Vec<_> = hands
            .iter()
            .map(|hand| deck::Hand {
                on: LEFT,
                act: Act::Radios(*hand),
            })
            .collect();
        let handed = HandedOver::new(events.last(), &readings);
        deck.step(now, handed, &hands, &EmptyNavDb).unwrap();
    };
    step(&mut deck, now, &[]);
    let shown = deck.flight_display().unwrap().unit.shown().com_radios.first;
    assert_eq!(
        shown.frequencies,
        Some(Frequencies {
            active: Some(121_900),
            standby: None,
        })
    );
    // Knob turns and short transfer presses do nothing while standby is unknown.
    now = now.after(STEP);
    step(&mut deck, now, &[Hand::Large(Kind::Com, 1)]);
    assert_eq!(deck.asks().count(), 0);
    now = now.after(STEP);
    step(
        &mut deck,
        now,
        &[Hand::Press(Kind::Com), Hand::Release(Kind::Com)],
    );
    assert_eq!(deck.asks().count(), 0);
    // Holding COM transfer for two seconds still tunes 121.500 MHz.
    now = now.after(STEP);
    step(&mut deck, now, &[Hand::Press(Kind::Com)]);
    now = now.after(HELD);
    step(&mut deck, now, &[]);
    let asked: Vec<_> = deck.asks().collect();
    assert_eq!(asked.len(), 1, "121.5 hold failed with unknown standby");
    assert_eq!(asked[0].active, Some(Kilohertz(121_500.0)));
    assert_eq!(asked[0].standby, None);
}
