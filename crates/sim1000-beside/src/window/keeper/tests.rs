// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::super::screens::tests::{LAPTOP, unit, wide};
use super::*;

const BOTH: &[Display] = &Display::ALL;

fn keeper(named: [usize; 2], lone: Option<Display>) -> Keeper<char> {
    let named = named.map(NonZeroUsize::new);
    Keeper::new(Wish { named, lone })
}

/// The names of the screens that the displays get.
fn given(
    keeper: &mut Keeper<char>,
    all: &[Known<char>],
    displays: &[Display],
) -> Option<Vec<char>> {
    let places = keeper.give(all, displays)?;
    Some(places.into_iter().map(|place| all[place].0).collect())
}

/// A screen that the user names counts, whatever else is there. The other display has what is left.
#[test]
fn a_named_screen_is_filled_with_its_display() {
    let all = [
        ('m', LAPTOP),
        ('a', unit(-1024)),
        ('b', unit(3024)),
        ('w', wide(4048)),
    ];
    for (named, displays, want) in [
        ([0, 0], BOTH, vec!['a', 'b']),
        ([3, 2], BOTH, vec!['b', 'a']),
        ([4, 0], BOTH, vec!['w', 'b']),
        ([0, 1], BOTH, vec!['a', 'm']),
        ([0, 2], BOTH, vec!['b', 'a']),
        ([3, 0], &BOTH[..1], vec!['b']),
        // Nobody is left in the dark by a number that no screen has.
        ([5, 0], BOTH, vec!['a', 'b']),
        ([5, 2], BOTH, vec!['b', 'a']),
        // Nor by one that both have.
        ([3, 3], BOTH, vec!['b', 'a']),
    ] {
        let mut keeper = keeper(named, None);
        assert_eq!(given(&mut keeper, &all, displays), Some(want), "{named:?}");
        let is_missing = named[0] == 5 || named == [3, 3];
        assert_eq!(
            keeper.not_found().count(),
            usize::from(is_missing),
            "{named:?}"
        );
    }
    let mut alone = keeper([1, 0], None);
    assert_eq!(given(&mut alone, &all[..1], BOTH), None);
}

/// The unit of the display on the right is the only one there: its keys work that display.
#[test]
fn the_wish_knows_the_display_of_a_lone_unit() {
    let all = [('m', LAPTOP), ('a', unit(3024))];
    for (lone, its) in [
        (Display::Flight, ['a', 'm']),
        (Display::MultiFunction, ['m', 'a']),
    ] {
        let mut keeper = keeper([0, 0], Some(lone));
        assert_eq!(given(&mut keeper, &all, BOTH), Some(its.to_vec()));
    }
}

/// The system names the screens in another order after each change, and the numbers of the user were those at first.
#[test]
fn a_named_screen_stays_the_one_that_was_named() {
    let (main, a, b) = (('m', LAPTOP), ('a', unit(-1024)), ('b', unit(3024)));
    let mut keeper = keeper([3, 2], None);
    assert_eq!(
        given(&mut keeper, &[main, a, b], BOTH),
        Some(vec!['b', 'a'])
    );
    assert_eq!(given(&mut keeper, &[main, a], BOTH), Some(vec!['m', 'a']));
    for all in [[main, b, a], [b, a, main], [a, b, main]] {
        assert_eq!(given(&mut keeper, &all, BOTH), Some(vec!['b', 'a']));
    }
    assert_eq!(given(&mut keeper, &[main], BOTH), None);
    assert_eq!(
        given(&mut keeper, &[b, main, a], BOTH),
        Some(vec!['b', 'a'])
    );
}

/// A number of a screen that is not there yet is looked up until it is.
#[test]
fn a_named_screen_may_come_later() {
    let (main, a, b) = (('m', LAPTOP), ('a', unit(-1024)), ('b', unit(3024)));
    let mut keeper = keeper([3, 0], None);
    assert_eq!(given(&mut keeper, &[main, a], BOTH), Some(vec!['a', 'm']));
    assert_eq!(
        keeper
            .not_found()
            .map(NonZeroUsize::get)
            .collect::<Vec<_>>(),
        [3]
    );
    assert_eq!(
        given(&mut keeper, &[main, a, b], BOTH),
        Some(vec!['b', 'a'])
    );
    assert_eq!(keeper.not_found().count(), 0);
}

/// What the user has said goes before what a display has kept by itself.
#[test]
fn a_named_screen_goes_to_its_display_also_from_the_other_one() {
    let (main, a, b) = (('m', LAPTOP), ('a', unit(-1024)), ('b', unit(3024)));
    let mut keeper = keeper([0, 3], None);
    assert_eq!(given(&mut keeper, &[main, a], BOTH), Some(vec!['a', 'm']));
    let both = given(&mut keeper, &[main, b, a], BOTH);
    assert_eq!(both, Some(vec!['b', 'a']));
}

/// Its keys go on to work the display that it has, whichever of the two units is gone.
#[test]
fn the_unit_that_is_left_keeps_its_display() {
    let (main, a, b) = (('m', LAPTOP), ('a', unit(-1024)), ('b', unit(3024)));
    for lone in [None, Some(Display::Flight), Some(Display::MultiFunction)] {
        let mut keeper = keeper([0, 0], lone);
        for (all, want) in [
            (vec![main, a, b], Some(vec!['a', 'b'])),
            (vec![main, b], Some(vec!['m', 'b'])),
            (vec![b, main, a], Some(vec!['a', 'b'])),
            (vec![a, main], Some(vec!['a', 'm'])),
            (vec![main], None),
            (vec![b, main], Some(vec!['m', 'b'])),
            (vec![b, a, main], Some(vec!['a', 'b'])),
        ] {
            assert_eq!(given(&mut keeper, &all, BOTH), want, "{lone:?}");
        }
    }
}

/// The second unit comes later, and stands to the left of the first one.
#[test]
fn the_first_unit_keeps_its_display_when_the_second_one_comes() {
    let (main, a, b) = (('m', LAPTOP), ('a', unit(3024)), ('b', unit(-1024)));
    let mut keeper = keeper([0, 0], Some(Display::Flight));
    assert_eq!(given(&mut keeper, &[main, a], BOTH), Some(vec!['a', 'm']));
    assert_eq!(
        given(&mut keeper, &[main, b, a], BOTH),
        Some(vec!['a', 'b'])
    );
}

/// A system that has another name for a screen after it was away is told by its place and size which it is.
#[test]
fn a_screen_is_known_by_its_place_when_its_name_is_another() {
    let (main, a, b) = (('m', LAPTOP), ('a', unit(-1024)), ('b', unit(3024)));
    let mut keeper = keeper([3, 2], None);
    assert_eq!(
        given(&mut keeper, &[main, a, b], BOTH),
        Some(vec!['b', 'a'])
    );
    let anew = [('c', unit(3024)), ('d', unit(-1024)), main];
    assert_eq!(given(&mut keeper, &anew, BOTH), Some(vec!['c', 'd']));
}

/// Two units of the same make may have the same name.
#[test]
fn two_displays_never_have_the_same_screen() {
    let (main, a, b) = (('m', LAPTOP), ('u', unit(-1024)), ('u', unit(3024)));
    for named in [[0, 0], [2, 3]] {
        let mut keeper = keeper(named, None);
        for _ in 0..3 {
            assert_eq!(keeper.give(&[main, a, b], BOTH), Some(vec![1, 2]));
        }
    }
}

#[test]
fn a_lone_unit_is_known_by_what_its_screen_shows() {
    let (left, right) = (Display::Flight, Display::MultiFunction);
    assert_eq!(lone([(left, unit(0)), (right, LAPTOP)]), Some(left));
    assert_eq!(lone([(left, wide(0)), (right, unit(1))]), Some(right));
    assert_eq!(lone([(left, unit(0)), (right, unit(1024))]), None);
    assert_eq!(lone([(left, LAPTOP)]), None);
}
