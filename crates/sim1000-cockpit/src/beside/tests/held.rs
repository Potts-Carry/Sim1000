// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;

use super::*;

fn work(beside: &mut Beside<Seen>, act: Act) {
    let on = Display::MultiFunction;
    beside.take(Hand { on, act });
}

/// What the display on the right shows after three seconds.
fn later(beside: &mut Beside<Seen>) -> MultiFunctionDisplay {
    for _ in 0..150 {
        miss(beside, Duration::from_millis(20));
    }
    *beside.right().unwrap().unit.shown()
}

/// Whether the navigation map came: the key that takes back was held on another page until `lets_go`.
fn map_comes(lets_go: impl FnOnce(&mut Beside<Seen>)) -> bool {
    let (mut beside, _) = flying();
    work(&mut beside, Act::LargeFms(3));
    let elsewhere = later(&mut beside).page;
    assert_ne!(elsewhere, "Navigation Map");
    work(&mut beside, Act::Clear);
    lets_go(&mut beside);
    let page = later(&mut beside).page;
    assert!(page == elsewhere || page == "Navigation Map");
    page != elsewhere
}

/// [2: SYS-040]
#[test]
fn a_cockpit_that_ends_lets_the_key_go_that_takes_back() {
    assert!(map_comes(|_| {}));
    assert!(!map_comes(|beside| beside.leave(Display::MultiFunction)));
    assert!(map_comes(|beside| beside.leave(Display::Flight)));
}

/// However much there was to do in one step.
#[test]
fn there_is_room_left_for_its_release() {
    assert!(!map_comes(|beside| {
        for _ in 0..64 {
            work(beside, Act::Enter);
        }
        work(beside, Act::ClearReleased);
    }));
}
