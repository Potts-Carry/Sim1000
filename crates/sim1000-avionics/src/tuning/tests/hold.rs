// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Reading same-step releases before evaluating held-key timeouts, including across clock gaps.

use super::*;
use crate::pages::Group;
use avionics_base::navdata::EmptyNavDb;

/// [2: SYS-034]
#[test]
fn com_hold_reads_same_step_release_and_gone_before_timeout() {
    let transfer = [(UnitKind::Com, 1, [Some(121_800), Some(118_000)])];

    // Release across a HELD gap transfers instead of tuning 121.500.
    let mut gap_release = Flight::new();
    gap_release.work(LEFT, &[Hand::Press(Kind::Com)]);
    gap_release.now = gap_release.now.after(HELD);
    assert_eq!(
        gap_release.work(LEFT, &[Hand::Release(Kind::Com)]),
        transfer
    );

    // Gone across a HELD gap cancels without tuning 121.500 or transferring.
    let mut gap_gone = Flight::new();
    gap_gone.work(LEFT, &[Hand::Press(Kind::Com)]);
    gap_gone.now = gap_gone.now.after(HELD);
    assert_eq!(gap_gone.work(LEFT, &[Hand::Gone]), []);

    // Release in the exact step where HELD elapses transfers instead of tuning 121.500.
    let mut release = Flight::new();
    release.work(LEFT, &[Hand::Press(Kind::Com)]);
    assert_eq!(release.wait(HELD - STEP), []);
    assert_eq!(release.work(LEFT, &[Hand::Release(Kind::Com)]), transfer);

    // Without a release, HELD still tunes 121.500.
    let mut timeout = Flight::new();
    timeout.work(LEFT, &[Hand::Press(Kind::Com)]);
    assert_eq!(timeout.wait(HELD - STEP), []);
    assert_eq!(
        timeout.work(LEFT, &[]),
        [(UnitKind::Com, 1, [Some(121_500), None])]
    );
}

#[test]
fn mfd_clear_hold_reads_same_step_release_before_timeout() {
    let step_mfd = |deck: &mut Deck, now: Time, acts: &[Act]| {
        let hands: Vec<_> = acts
            .iter()
            .map(|act| deck::Hand {
                on: RIGHT,
                act: *act,
            })
            .collect();
        let handed = HandedOver::new(Events::new().last(), &Readings::NONE);
        deck.step(now, handed, &hands, &EmptyNavDb).unwrap();
        deck.multi_function_display().unwrap().unit.shown().group
    };
    let start_hold = || {
        let mut deck = Box::<Deck>::default();
        let mut now = Time::START.after(STEP);
        assert_eq!(step_mfd(&mut deck, now, &[]), Group::Map);
        now = now.after(STEP);
        assert_eq!(
            step_mfd(&mut deck, now, &[Act::LargeFms(3), Act::Clear]),
            Group::Auxiliary
        );
        (deck, now)
    };

    // ClearReleased across a HELD gap keeps Auxiliary.
    let (mut deck, mut now) = start_hold();
    now = now.after(HELD);
    assert_eq!(
        step_mfd(&mut deck, now, &[Act::ClearReleased]),
        Group::Auxiliary
    );

    // ClearReleased in the exact step where HELD elapses keeps Auxiliary.
    let (mut deck, mut now) = start_hold();
    for _ in 0..99 {
        now = now.after(STEP);
        assert_eq!(step_mfd(&mut deck, now, &[]), Group::Auxiliary);
    }
    now = now.after(STEP);
    assert_eq!(
        step_mfd(&mut deck, now, &[Act::ClearReleased]),
        Group::Auxiliary
    );

    // Without ClearReleased, HELD jumps to Map.
    let (mut deck, mut now) = start_hold();
    for _ in 0..99 {
        now = now.after(STEP);
        assert_eq!(step_mfd(&mut deck, now, &[]), Group::Auxiliary);
    }
    now = now.after(STEP);
    assert_eq!(step_mfd(&mut deck, now, &[]), Group::Map);
}
