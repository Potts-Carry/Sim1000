// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Restarting held keys across clock gaps and checking timeouts after same-step releases.

use super::*;
use crate::pages::Group;

/// [2: SYS-034]
#[test]
fn com_hold_restarts_across_gap_and_honors_same_step_release() {
    // A gap restarts the 2 s hold instead of firing immediately or dropping it permanently.
    let mut held = Flight::new();
    held.work(LEFT, &[Hand::Press(Kind::Com)]);
    held.now = held.now.after(HELD);
    assert_eq!(held.work(LEFT, &[]), []);
    assert_eq!(held.wait(HELD - STEP), []);
    let asks = held.work(LEFT, &[]);
    assert_eq!(asks, [(UnitKind::Com, 1, [Some(121_500), None])]);

    // A release in the same step as a gap transfers instead of tuning 121.500.
    let mut gap_release = Flight::new();
    gap_release.work(LEFT, &[Hand::Press(Kind::Com)]);
    gap_release.now = gap_release.now.after(HELD);
    let asks = gap_release.work(LEFT, &[Hand::Release(Kind::Com)]);
    assert_eq!(asks, [(UnitKind::Com, 1, [Some(121_800), Some(118_000)])]);

    // A release in the exact step where HELD elapses transfers instead of tuning 121.500.
    let mut release = Flight::new();
    release.work(LEFT, &[Hand::Press(Kind::Com)]);
    assert_eq!(release.wait(HELD - STEP), []);
    let asks = release.work(LEFT, &[Hand::Release(Kind::Com)]);
    assert_eq!(asks, [(UnitKind::Com, 1, [Some(121_800), Some(118_000)])]);
}

#[test]
fn mfd_clear_hold_restarts_across_gap_and_honors_same_step_release() {
    let step_mfd = |deck: &mut Deck, now: Time, acts: &[Act]| {
        let hands: Vec<_> = acts
            .iter()
            .map(|act| deck::Hand {
                on: RIGHT,
                act: *act,
            })
            .collect();
        let handed = HandedOver::new(Events::new().last(), &Readings::NONE);
        deck.step(now, handed, &hands).unwrap();
        deck.multi_function_display().unwrap().unit.shown().group
    };

    // Gap restarts clear_held instead of jumping immediately or dropping it permanently.
    let mut deck = Deck::default();
    let mut now = Time::START.after(STEP);
    assert_eq!(step_mfd(&mut deck, now, &[]), Group::Map);
    now = now.after(STEP);
    assert_eq!(
        step_mfd(&mut deck, now, &[Act::LargeFms(3), Act::Clear]),
        Group::Auxiliary
    );
    now = now.after(HELD);
    assert_eq!(step_mfd(&mut deck, now, &[]), Group::Auxiliary);
    for _ in 0..99 {
        now = now.after(STEP);
        assert_eq!(step_mfd(&mut deck, now, &[]), Group::Auxiliary);
    }
    now = now.after(STEP);
    assert_eq!(step_mfd(&mut deck, now, &[]), Group::Map);

    // Same-step ClearReleased cancels the 2 s jump to Map.
    let mut deck = Deck::default();
    let mut now = Time::START.after(STEP);
    assert_eq!(step_mfd(&mut deck, now, &[]), Group::Map);
    now = now.after(STEP);
    assert_eq!(
        step_mfd(&mut deck, now, &[Act::LargeFms(3), Act::Clear]),
        Group::Auxiliary
    );
    for _ in 0..99 {
        now = now.after(STEP);
        assert_eq!(step_mfd(&mut deck, now, &[]), Group::Auxiliary);
    }
    now = now.after(STEP);
    assert_eq!(
        step_mfd(&mut deck, now, &[Act::ClearReleased]),
        Group::Auxiliary
    );
}
