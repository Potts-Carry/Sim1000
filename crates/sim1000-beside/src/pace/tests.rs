// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const LEAST: u64 = 33;

/// The milliseconds at which pictures are due, of turns `every` so many of them for a second. The crew does
/// something in the turns that `acts` names.
fn due(every: usize, acts: impl Fn(u64) -> bool) -> Vec<u64> {
    let mut pace = Pace::new(Duration::from_millis(LEAST));
    let begun = Instant::now();
    (0..1_000)
        .step_by(every)
        .filter(|at| pace.is_due(begun + Duration::from_millis(*at), acts(*at)))
        .collect()
}

#[test]
fn without_a_hand_the_pictures_keep_their_time() {
    let due = due(10, |_| false);
    assert_eq!(due.get(..4), Some(&[0, 40, 80, 120][..]));
}

/// A key is pressed 10 ms after a picture.
#[test]
fn what_a_key_has_changed_is_drawn_in_the_same_turn() {
    let due = due(10, |at| at == 50);
    assert_eq!(due.get(..5), Some(&[0, 40, 50, 90, 130][..]));
}

/// The second key is pressed too soon after the first. It is not forgotten, and does not wait for longer than
/// any picture does.
#[test]
fn a_second_key_waits_until_the_time_is_over() {
    let due = due(10, |at| at == 50 || at == 60);
    assert_eq!(due.get(..5), Some(&[0, 40, 50, 90, 130][..]));
}

/// However fast a knob is turned, it brings one picture more and not one for each click.
#[test]
fn a_knob_that_is_turned_fast_brings_one_picture_more() {
    for every in [1, 5, 10, 20, 31] {
        let still = due(every, |_| false);
        let turned = due(every, |at| at >= 500);
        assert!(turned.len() <= still.len() + 1, "{every}: {turned:?}");
        let answers: Vec<_> = turned.iter().filter(|at| **at >= 500).collect();
        assert!(
            answers.windows(2).all(|two| two[1] - two[0] >= LEAST),
            "{every}: {answers:?}"
        );
    }
}
