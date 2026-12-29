// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

pub(in crate::window) const LAPTOP: Screen = Screen {
    at: [0, 0],
    size: [3024, 1964],
    is_main: true,
};

/// Which screens are filled when nothing but their places tells it.
fn filled(all: &[Screen], displays: &[Display]) -> Option<Vec<usize>> {
    places(all, displays, None)
}

pub(in crate::window) fn unit(x: i32) -> Screen {
    Screen {
        at: [x, 0],
        size: [1024, 768],
        is_main: false,
    }
}

pub(in crate::window) fn wide(x: i32) -> Screen {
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

#[test]
fn the_displays_get_others_when_the_screens_have_changed_and_settled() {
    let start = Instant::now();
    let mut watch = Watch::default();
    let both = [LAPTOP, unit(-1024), unit(3024)];
    let one = [LAPTOP, unit(-1024)];
    watch.given(both.to_vec());
    let looks = |watch: &mut Watch, millis: u64, all: &[Screen]| {
        let look = || at_home(all, true);
        watch.is_over(start + Duration::from_millis(millis), look)
    };
    for second in 0..5 {
        assert!(!looks(&mut watch, second * 1_000, &both));
    }
    // One is gone and comes back at once, as when a plug is moved.
    assert!(!looks(&mut watch, 5_000, &one));
    assert!(!looks(&mut watch, 6_000, &both) && !looks(&mut watch, 7_000, &both));
    assert!(!looks(&mut watch, 8_000, &one));
    // It looks once in a second, however often it is asked.
    assert!(!looks(&mut watch, 8_500, &one));
    assert!(looks(&mut watch, 9_000, &one));
    watch.given(one.to_vec());
    assert!(!looks(&mut watch, 10_000, &one) && !looks(&mut watch, 11_000, &one));
    assert!(!looks(&mut watch, 12_000, &both));
    assert!(looks(&mut watch, 13_000, &both));
}

/// What there is to see with these screens, and the windows on them or not.
fn at_home(all: &[Screen], are_at_home: bool) -> Look {
    Look {
        all: all.to_vec(),
        are_at_home,
    }
}

/// The screens were away between two looks, and the system has put the windows on others meanwhile.
#[test]
fn windows_that_were_moved_are_made_anew_too() {
    let start = Instant::now();
    let mut watch = Watch::default();
    let both = [LAPTOP, unit(-1024), unit(3024)];
    watch.given(both.to_vec());
    let mut looks = |second, are_at_home| {
        let now = start + Duration::from_secs(second);
        watch.is_over(now, || at_home(&both, are_at_home))
    };
    assert!(!looks(0, true) && !looks(1, true));
    // The window that is moved by hand and back is none that has to be made anew.
    assert!(!looks(2, false) && !looks(3, true));
    assert!(!looks(4, false));
    assert!(looks(5, false));
}

/// Such a system would make them anew for ever.
#[test]
fn windows_that_were_never_on_their_screens_stay_as_they_are() {
    let start = Instant::now();
    let mut watch = Watch::default();
    let both = [LAPTOP, unit(3024)];
    watch.given(both.to_vec());
    for second in 0..10 {
        let now = start + Duration::from_secs(second);
        assert!(!watch.is_over(now, || at_home(&both, false)), "{second}");
    }
}
