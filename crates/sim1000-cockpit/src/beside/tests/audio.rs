// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The keys of the audio panel, of which some do another thing when they are held.

use sim1000_avionics::audio_panel::lamps::Lamp;
use sim1000_avionics::audio_panel::{Hand as Does, Key, Seat};
use sim1000_avionics::radios::Which;

use super::*;

fn work(beside: &mut Beside<Seen>, does: Does) {
    beside.take(Hand {
        on: Display::Flight,
        act: Act::Audio(does),
    });
}

/// Whether the speaker is on, and whether the crew talks to the passengers, three seconds later.
fn later(beside: &mut Beside<Seen>) -> [bool; 2] {
    for _ in 0..150 {
        miss(beside, Duration::from_millis(20));
    }
    let panel = beside.audio_panel();
    [Lamp::Speaker, Lamp::Address].map(|lamp| panel.light(lamp).is_some())
}

/// What the key of the speaker does that is held until `lets_go`.
fn speaker(lets_go: impl FnOnce(&mut Beside<Seen>)) -> [bool; 2] {
    let (mut beside, _) = flying();
    assert_eq!(later(&mut beside), [true, false]);
    work(&mut beside, Does::Press(Key::Speaker));
    lets_go(&mut beside);
    later(&mut beside)
}

/// An audio panel is no display, and one of these that ends leaves its keys alone.
#[test]
fn an_audio_panel_that_ends_lets_its_keys_go() {
    assert_eq!(speaker(|_| {}), [true, true], "it is held");
    assert_eq!(speaker(Beside::leave_audio), [true, false]);
    for display in Display::ALL {
        assert_eq!(speaker(|beside| beside.leave(display)), [true, true]);
    }
}

/// However much there was to do in one step.
#[test]
fn there_is_room_left_for_the_release_of_its_keys() {
    let fill = |beside: &mut Beside<Seen>| {
        for _ in 0..64 {
            work(beside, Does::Press(Key::Speaker));
        }
    };
    let let_go = speaker(|beside| {
        fill(beside);
        work(beside, Does::Release(Key::Speaker));
    });
    assert_eq!(let_go, [false, false]);
    let gone = speaker(|beside| {
        fill(beside);
        beside.leave_audio();
    });
    assert_eq!(gone, [true, false]);
    let (mut beside, _) = flying();
    work(&mut beside, Does::Talk(Seat::Pilot));
    fill(&mut beside);
    work(&mut beside, Does::Hush(Seat::Pilot));
    later(&mut beside);
    assert!(!beside.audio_panel().transmits(Which::First));
}
