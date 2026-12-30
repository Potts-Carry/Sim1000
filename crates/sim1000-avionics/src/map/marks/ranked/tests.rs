// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo

extern crate std;

use std::vec::Vec;

use super::*;

const ALL: [(u8, f64, &str); 6] = [
    (0, 1.0, "a"),
    (0, 9.0, "b"),
    (1, 2.0, "c"),
    (1, 2.5, "d"),
    (2, 0.1, "e"),
    (2, 0.2, "f"),
];

fn ranked<const N: usize>(offered: &[(u8, f64, &'static str)]) -> (Vec<&'static str>, bool) {
    let mut its = Few::<_, N>::NONE;
    let mut ranked = Ranked::of(&mut its);
    for (class, far, name) in offered {
        let rank = Rank {
            class: *class,
            far: *far,
        };
        ranked.offer(rank, || Some(*name));
    }
    (its.iter().copied().collect(), its.is_cut)
}

/// The class comes first and then the way, in whatever order they are offered, and the last ones go.
#[test]
fn those_that_matter_most_stay() {
    for turn in 0..ALL.len() {
        let mut all = ALL;
        all.rotate_left(turn);
        for _ in 0..2 {
            all.reverse();
            assert_eq!(
                ranked::<6>(&all),
                (std::vec!["a", "b", "c", "d", "e", "f"], false)
            );
            assert_eq!(ranked::<3>(&all), (std::vec!["a", "b", "c"], true));
        }
    }
    assert_eq!(ranked::<3>(&[]), (Vec::new(), false));
}

/// One that is too far back is not even made, and one that cannot be made takes no place from another.
#[test]
fn only_what_has_room_is_made() {
    let mut its = Few::<_, 1>::NONE;
    let mut ranked = Ranked::of(&mut its);
    ranked.offer(Rank::of(1.0), || None);
    ranked.offer(Rank::of(2.0), || Some("there"));
    ranked.offer(Rank::of(1.0), || None);
    ranked.offer(Rank::of(3.0), || panic!("it has no room"));
    assert_eq!(its.iter().copied().collect::<Vec<_>>(), ["there"]);
}
