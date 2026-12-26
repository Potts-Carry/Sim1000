// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;

use super::*;

const fn shown(number: u64, rgba: &[u8]) -> Shown<'_> {
    Shown::Picture {
        size: [1, 1],
        rgba,
        number,
        steps: 0,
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
    let pane = Pane::new(true);
    pane.show(Shown::Dark);
    assert_eq!(pane.news(), News::Same);
    pane.show(shown(1, &[1; 4]));
    pane.show(shown(2, &[2; 4]));
    assert_eq!(pane.news(), picture(&[2; 4]));
    pane.show(shown(2, &[2; 4]));
    assert_eq!(pane.news(), News::Same);
    pane.show(Shown::Dark);
    pane.show(Shown::Dark);
    assert_eq!(pane.news(), News::Dark);
    assert_eq!(pane.news(), News::Same);
    // The same picture again, after the dark.
    pane.show(shown(2, &[2; 4]));
    assert_eq!(pane.news(), picture(&[2; 4]));
}

#[test]
fn without_a_window_nothing_is_kept() {
    let pane = Pane::new(false);
    pane.show(shown(1, &[1; 4]));
    assert_eq!(pane.news(), News::Same);
}

#[test]
fn what_the_crew_does_is_fetched_once() {
    let pane = Pane::new(true);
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
