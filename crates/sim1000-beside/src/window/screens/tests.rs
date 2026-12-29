// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const LAPTOP: Screen = Screen {
    at: [0, 0],
    size: [3024, 1964],
    is_main: true,
};

/// Which screens are filled when nothing but their places tells it.
fn filled(all: &[Screen], displays: &[Display]) -> Option<Vec<usize>> {
    places(all, displays, None)
}

fn unit(x: i32) -> Screen {
    Screen {
        at: [x, 0],
        size: [1024, 768],
        is_main: false,
    }
}

fn wide(x: i32) -> Screen {
    Screen {
        size: [3840, 2160],
        ..unit(x)
    }
}

#[test]
fn the_screens_of_the_units_are_filled_from_the_left() {
    // The order in which the system names them means nothing.
    for (all, [left, right]) in [
        (vec![LAPTOP, unit(-1024), unit(3024)], [1, 2]),
        (vec![unit(4048), wide(-3840), LAPTOP, unit(3024)], [3, 0]),
    ] {
        assert_eq!(filled(&all, &Display::ALL), Some(vec![left, right]));
        assert_eq!(filled(&all, &[Display::Flight]), Some(vec![left]));
        assert_eq!(filled(&all, &[Display::MultiFunction]), Some(vec![right]));
    }
    // One unit is there, and it has whichever display is wanted.
    for which in Display::ALL {
        assert_eq!(filled(&[LAPTOP, unit(3024)], &[which]), Some(vec![1]));
    }
}

#[test]
fn other_screens_do_where_there_is_no_unit_and_the_own_one_last() {
    let all = [LAPTOP, wide(-3840), wide(3024)];
    assert_eq!(filled(&all, &Display::ALL), Some(vec![1, 2]));
    assert_eq!(filled(&all[..2], &Display::ALL), Some(vec![1, 0]));
    assert_eq!(filled(&all[..2], &[Display::MultiFunction]), Some(vec![1]));
    assert_eq!(filled(&all[..1], &[Display::Flight]), Some(vec![0]));
    // The one unit there is comes first, and is still the one on the right.
    let one = [LAPTOP, unit(3024), wide(-3840)];
    assert_eq!(filled(&one, &Display::ALL), Some(vec![2, 1]));
}

/// Its keys work one display, and that one has to be on its screen, wherever that stands.
#[test]
fn a_lone_unit_has_the_display_that_its_keys_work() {
    for at in [-1024, 3024] {
        // A screen of another form comes before the own one.
        for all in [vec![LAPTOP, unit(at)], vec![wide(-3840), unit(at), LAPTOP]] {
            let its = |lone| places(&all, &Display::ALL, Some(lone)).unwrap();
            assert_eq!(its(Display::Flight), [1, 0], "{at}");
            assert_eq!(its(Display::MultiFunction), [0, 1], "{at}");
        }
    }
    // Two units stand as they stand.
    let both = [LAPTOP, unit(3024), unit(4048)];
    for lone in Display::ALL {
        let its = places(&both, &Display::ALL, Some(lone));
        assert_eq!(its, Some(vec![1, 2]));
    }
}

#[test]
fn there_have_to_be_enough_screens() {
    assert_eq!(filled(&[LAPTOP], &Display::ALL), None);
    assert_eq!(filled(&[], &[Display::Flight]), None);
    let none = Screen {
        size: [0, 0],
        ..LAPTOP
    };
    assert_eq!(filled(&[none, unit(0)], &[Display::Flight]), Some(vec![1]));
}

/// A screen that the user names counts, whatever else is there. The other display has what is left.
#[test]
fn a_named_screen_is_filled_with_its_display() {
    let all = [LAPTOP, unit(-1024), unit(3024), wide(4048)];
    let both = &Display::ALL[..];
    let filled = |named: [usize; 2], displays: &[Display]| {
        let named = named.map(NonZeroUsize::new);
        Wish { named, lone: None }.places(&all, displays)
    };
    for (named, displays, want) in [
        ([0, 0], both, vec![1, 2]),
        ([3, 2], both, vec![2, 1]),
        ([4, 0], both, vec![3, 2]),
        ([0, 1], both, vec![1, 0]),
        ([0, 2], both, vec![2, 1]),
        ([3, 0], &both[..1], vec![2]),
        // Nobody is left in the dark by a number that no screen has.
        ([5, 0], both, vec![1, 2]),
        ([5, 2], both, vec![2, 1]),
    ] {
        assert_eq!(filled(named, displays), Some(want), "{named:?}");
    }
    let lone = Wish {
        named: [NonZeroUsize::new(1), None],
        lone: None,
    };
    assert_eq!(lone.places(&all[..1], both), None);
}

/// The unit of the display on the right is the only one there: its keys work that display.
#[test]
fn the_wish_knows_the_display_of_a_lone_unit() {
    let all = [LAPTOP, unit(3024)];
    for (lone, its) in [(Display::Flight, [1, 0]), (Display::MultiFunction, [0, 1])] {
        let wish = Wish {
            lone: Some(lone),
            ..Wish::default()
        };
        assert_eq!(wish.places(&all, &Display::ALL), Some(its.to_vec()));
    }
}

#[test]
fn the_displays_get_others_when_the_screens_have_changed_and_settled() {
    let start = Instant::now();
    let mut watch = Watch::default();
    let both = vec![LAPTOP, unit(-1024), unit(3024)];
    let one = vec![LAPTOP, unit(-1024)];
    watch.given(both.clone());
    let mut looks = |millis: u64, all: &[Screen]| {
        watch.is_over(start + Duration::from_millis(millis), || all.to_vec())
    };
    for second in 0..5 {
        assert!(!looks(second * 1_000, &both));
    }
    // One is gone and comes back at once, as when a plug is moved.
    assert!(!looks(5_000, &one) && !looks(6_000, &both) && !looks(7_000, &both));
    assert!(!looks(8_000, &one));
    // It looks once in a second, however often it is asked.
    assert!(!looks(8_500, &one));
    assert!(looks(9_000, &one));
    watch.given(one.clone());
    let later = |millis| start + Duration::from_millis(millis);
    assert!(!watch.is_over(later(10_000), || one.clone()));
    assert!(!watch.is_over(later(11_000), || one.clone()));
    assert!(!watch.is_over(later(12_000), || both.clone()));
    assert!(watch.is_over(later(13_000), || both.clone()));
}
