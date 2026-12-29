// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;

use super::*;

const LEFT: Display = Display::Flight;

const fn shown(number: u64, rgba: &[u8]) -> Shown<'_> {
    shown_at(number, 0, rgba)
}

const fn shown_at(number: u64, steps: u64, rgba: &[u8]) -> Shown<'_> {
    Shown::Picture {
        size: [1, 1],
        rgba,
        number,
        steps,
    }
}

fn picture(rgba: &[u8]) -> News {
    News::Picture(Picture {
        size: [1, 1],
        rgba: rgba.to_vec(),
    })
}

#[test]
fn the_window_gets_the_newest_picture_once() {
    let pane = Pane::new(&[LEFT]);
    pane.show(LEFT, Shown::Dark, false, Duration::ZERO);
    assert_eq!(pane.news(LEFT), News::Same);
    pane.show(LEFT, shown(1, &[1; 4]), false, Duration::ZERO);
    pane.show(LEFT, shown(2, &[2; 4]), false, Duration::ZERO);
    assert_eq!(pane.news(LEFT), picture(&[2; 4]));
    pane.show(LEFT, shown(2, &[2; 4]), false, Duration::ZERO);
    assert_eq!(pane.news(LEFT), News::Same);
    pane.show(LEFT, Shown::Dark, false, Duration::ZERO);
    pane.show(LEFT, Shown::Dark, false, Duration::ZERO);
    assert_eq!(pane.news(LEFT), News::Dark);
    assert_eq!(pane.news(LEFT), News::Same);
    // The same picture again, after the dark.
    pane.show(LEFT, shown(2, &[2; 4]), false, Duration::ZERO);
    assert_eq!(pane.news(LEFT), picture(&[2; 4]));
}

#[test]
fn a_new_window_gets_the_picture_that_is_there() {
    let pane = Pane::new(&[LEFT]);
    let paused = |millis| {
        let now = Duration::from_millis(millis);
        pane.show(LEFT, shown(1, &[1; 4]), true, now);
        pane.news(LEFT)
    };
    assert_eq!(paused(0), picture(&[1; 4]));
    // The picture is an old one by then, and still what there is while the simulator stands.
    for tenth in 1..100 {
        assert_eq!(paused(tenth * 100), News::Same);
    }
    pane.show_again(LEFT);
    assert_eq!(paused(10_000), picture(&[1; 4]));
    assert_eq!(paused(10_100), News::Same);
    // A display that is dark stays so.
    pane.show(LEFT, Shown::Dark, false, Duration::from_secs(11));
    assert_eq!(pane.news(LEFT), News::Dark);
    pane.show_again(LEFT);
    pane.show(LEFT, Shown::Dark, false, Duration::from_secs(12));
    assert_eq!(pane.news(LEFT), News::Same);
}

#[test]
fn without_a_window_nothing_is_kept() {
    let pane = Pane::new(&[Display::MultiFunction]);
    pane.show(LEFT, shown(1, &[1; 4]), false, Duration::ZERO);
    assert_eq!(pane.news(LEFT), News::Same);
}

#[test]
fn what_the_crew_does_is_fetched_once() {
    let pane = Pane::new(&[LEFT]);
    let hand = Hand {
        on: Display::Flight,
        act: Act::Softkey(3),
    };
    pane.work(hand);
    assert_eq!(pane.hands(), [hand]);
    assert_eq!(pane.hands(), []);
    assert!(!pane.is_closed());
    pane.close();
    assert!(pane.is_closed());
}

#[test]
fn each_window_gets_its_own_picture() {
    let pane = Pane::new(&Display::ALL);
    pane.show(LEFT, shown(1, &[1; 4]), false, Duration::ZERO);
    pane.show(
        Display::MultiFunction,
        shown(1, &[2; 4]),
        false,
        Duration::ZERO,
    );
    assert_eq!(pane.news(Display::MultiFunction), picture(&[2; 4]));
    assert_eq!(pane.news(LEFT), picture(&[1; 4]));
}

#[test]
fn stale_picture_goes_dark_unless_paused_or_advancing() {
    let pane = Pane::new(&[LEFT]);
    pane.show(LEFT, shown_at(1, 10, &[1; 4]), false, Duration::ZERO);
    assert_eq!(pane.news(LEFT), picture(&[1; 4]));

    // Still live just before STALE.
    pane.show(
        LEFT,
        shown_at(1, 10, &[1; 4]),
        false,
        STALE - Duration::from_millis(1),
    );
    assert_eq!(pane.news(LEFT), News::Same);

    // At STALE with unchanged steps, it goes dark once and stays dark.
    pane.show(LEFT, shown_at(1, 10, &[1; 4]), false, STALE);
    assert_eq!(pane.news(LEFT), News::Dark);
    pane.show(
        LEFT,
        shown_at(1, 10, &[1; 4]),
        false,
        STALE + Duration::from_secs(1),
    );
    assert_eq!(pane.news(LEFT), News::Same);

    // Advancing steps re-lights the window.
    let later = STALE + Duration::from_secs(1);
    pane.show(LEFT, shown_at(2, 11, &[2; 4]), false, later);
    assert_eq!(pane.news(LEFT), picture(&[2; 4]));

    // While paused, unchanged steps stay lit past STALE, and unpausing measures from the pause.
    let paused_at = later + STALE;
    pane.show(LEFT, shown_at(2, 11, &[2; 4]), true, paused_at);
    assert_eq!(pane.news(LEFT), News::Same);
    pane.show(
        LEFT,
        shown_at(2, 11, &[2; 4]),
        false,
        paused_at + STALE - Duration::from_millis(1),
    );
    assert_eq!(pane.news(LEFT), News::Same);
    pane.show(LEFT, shown_at(2, 11, &[2; 4]), false, paused_at + STALE);
    assert_eq!(pane.news(LEFT), News::Dark);

    // Pausing after going dark does not resurrect the stale picture until steps advances.
    pane.show(
        LEFT,
        shown_at(2, 11, &[2; 4]),
        true,
        paused_at + STALE + Duration::from_secs(1),
    );
    assert_eq!(pane.news(LEFT), News::Same);
    pane.show(
        LEFT,
        shown_at(3, 12, &[3; 4]),
        true,
        paused_at + STALE + Duration::from_secs(2),
    );
    assert_eq!(pane.news(LEFT), picture(&[3; 4]));
}

/// Nobody knows it before the windows have their screens.
#[test]
fn the_flight_hears_which_display_is_on_the_only_unit() {
    let pane = Pane::new(&[Display::Flight, Display::MultiFunction]);
    assert_eq!(pane.lone(), None);
    pane.tell_lone(Some(Display::MultiFunction));
    assert_eq!(pane.lone(), Some(Display::MultiFunction));
    pane.tell_lone(None);
    assert_eq!(pane.lone(), None);
}
