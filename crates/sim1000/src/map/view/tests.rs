// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const DISC: Disc = Disc {
    middle: pt(100.0, 100.0),
    radius: 50.0,
};

fn is(chain: &[Point], wanted: &[[f32; 2]]) -> bool {
    let pairs = chain.iter().zip(wanted);
    chain.len() == wanted.len()
        && pairs
            .into_iter()
            .all(|(at, [x, y])| (at.x - x).hypot(at.y - y) < 0.01)
}

/// Asserts that of the chain through these places these parts are left.
fn assert_left(chain: &[[f32; 2]], wanted: &[&[[f32; 2]]]) {
    let points: Vec<_> = chain.iter().map(|[x, y]| pt(*x, *y)).collect();
    let left = DISC.cut(&points);
    let is_so = left.len() == wanted.len()
        && left
            .iter()
            .zip(wanted)
            .all(|(chain, wanted)| is(chain, wanted));
    assert!(is_so, "{chain:?}: {left:?}");
}

#[test]
fn a_line_ends_at_the_rim() {
    let (left, right) = ([50.0, 100.0], [150.0, 100.0]);
    assert_left(&[[0.0, 100.0], [300.0, 100.0]], &[&[left, right]]);
    assert_left(
        &[[100.0, 100.0], [300.0, 100.0]],
        &[&[[100.0, 100.0], right]],
    );
    assert_left(
        &[[300.0, 100.0], [100.0, 100.0]],
        &[&[right, [100.0, 100.0]]],
    );
    // What lies on it is not changed, and a corner beyond the rim parts a line.
    let on_it: &[[f32; 2]] = &[[90.0, 90.0], [110.0, 90.0], [110.0, 120.0]];
    assert_left(on_it, &[on_it]);
    assert_left(
        &[[100.0, 100.0], [300.0, 100.0], [100.0, 100.0]],
        &[&[[100.0, 100.0], right], &[right, [100.0, 100.0]]],
    );
    // So does one that lies right on it.
    assert_left(
        &[[100.0, 100.0], right, [300.0, 100.0], [100.0, 100.0]],
        &[&[[100.0, 100.0], right], &[right, [100.0, 100.0]]],
    );
}

#[test]
fn a_line_beside_it_is_not_there() {
    for chain in [
        &[[0.0, 40.0], [300.0, 40.0]][..],
        &[[160.0, 100.0], [300.0, 100.0]],
        &[[0.0, 100.0], [40.0, 100.0]],
        &[[100.0, 100.0], [100.0, 100.0]],
        &[[100.0, 100.0]],
        &[],
    ] {
        assert_left(chain, &[]);
    }
}

/// At the shortest range the next waypoint is millions of units away.
#[test]
fn a_line_from_far_away_is_cut_in_its_place() {
    let far = 40_000_000.0;
    let left = DISC.cut(&[pt(-far, 130.0), pt(far, 130.0)]);
    let [chain] = &left[..] else {
        panic!("{left:?}")
    };
    let [first, last] = chain[..] else {
        panic!("{chain:?}")
    };
    // The corners themselves are only known to a few units there.
    assert!((first.x - 60.0).abs() < 4.0 && (last.x - 140.0).abs() < 4.0);
    assert_eq!((first.y, last.y), (130.0, 130.0));
}
