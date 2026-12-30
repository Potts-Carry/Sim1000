// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The recorder: which block plays, and when none does.

use super::super::recorder::{Block, MOST_BLOCKS};
use super::*;

impl Cockpit {
    /// Receives something on this radio for so long, and a pause of a second. It says when that was.
    fn receive(&mut self, which: Which, time: Duration) -> Block {
        self.com(which).receiving = Reading::told(true);
        let from = self.now.after(STEP);
        self.wait(time);
        self.com(which).receiving = Reading::told(false);
        let to = self.now.after(STEP);
        self.wait(Duration::from_secs(1));
        Block { from, to }
    }

    /// The block that plays, with its lamp.
    fn playing(&self) -> Option<Block> {
        let playing = self.panel().recorder().playing(self.now);
        let light = playing.and(WHITE);
        assert_eq!(self.light(Lamp::Play), light);
        playing.map(|(block, _)| block)
    }

    fn blocks(&self) -> Vec<Block> {
        self.panel().recorder().blocks().collect()
    }
}

fn seconds(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}

/// [2: CNS-038] [2: CNS-181] [2: CNS-212]
#[test]
fn the_play_key_plays_the_last_block_and_then_the_one_before() {
    for mut cockpit in Cockpit::each() {
        cockpit.press(Key::Play);
        assert_eq!(cockpit.playing(), None, "there is nothing yet");
        let blocks = [4, 5, 6].map(|long| cockpit.receive(FIRST, seconds(long)));
        cockpit.press(Key::Play);
        assert_eq!(cockpit.playing(), Some(blocks[2]));
        cockpit.press(Key::Play);
        assert_eq!(cockpit.playing(), Some(blocks[1]));
        // It ends with the block: the press was a step ago.
        cockpit.wait(seconds(5) - STEP * 2);
        assert_eq!(cockpit.playing(), Some(blocks[1]));
        cockpit.go(&[]);
        assert_eq!(cockpit.playing(), None);
        // Then the last one is first again, and the oldest one begins anew.
        for block in [blocks[2], blocks[1], blocks[0], blocks[0]] {
            cockpit.press(Key::Play);
            assert_eq!(cockpit.playing(), Some(block));
        }
    }
}

/// [2: CNS-039]
#[test]
fn it_stops_when_something_is_received_or_somebody_talks() {
    for mut cockpit in Cockpit::each() {
        let block = cockpit.receive(FIRST, seconds(8));
        for seat in [Seat::Pilot, Seat::Copilot] {
            cockpit.press(Key::Play);
            assert_eq!(cockpit.playing(), Some(block));
            cockpit.go(&[Hand::Talk(seat)]);
            assert_eq!(cockpit.playing(), None, "{seat:?}");
            cockpit.go(&[Hand::Hush(seat)]);
        }
        // The other radio, which is not heard, does not disturb.
        cockpit.press(Key::Play);
        cockpit.receive(SECOND, seconds(1));
        assert_eq!(cockpit.playing(), Some(block));
        cockpit.press(Key::HearCom(SECOND));
        assert_eq!(cockpit.playing(), Some(block));
        cockpit.receive(SECOND, seconds(1));
        assert_eq!(cockpit.playing(), None);
        assert_eq!(cockpit.blocks(), [block], "nobody talks on that one");
        cockpit.press(Key::Play);
        cockpit.receive(FIRST, seconds(1));
        assert_eq!(cockpit.playing(), None);
    }
}

/// Some simulators have the key for talking and tell only of the radio.
///
/// [2: CNS-212]
#[test]
fn it_stops_too_when_only_a_radio_says_that_it_transmits() {
    for mut cockpit in Cockpit::each() {
        cockpit.receive(FIRST, seconds(8));
        for which in [FIRST, SECOND] {
            cockpit.press(Key::Play);
            assert!(cockpit.playing().is_some());
            cockpit.com(which).transmitting = Reading::told(true);
            cockpit.go(&[]);
            assert_eq!(cockpit.playing(), None);
            cockpit.com(which).transmitting = Reading::told(false);
            cockpit.go(&[]);
        }
    }
}

/// [2: CNS-180] [2: CNS-212]
#[test]
fn two_and_a_half_minutes_are_kept_and_the_oldest_goes() {
    for mut cockpit in Cockpit::each() {
        let blocks = [60, 60, 60].map(|long| cockpit.receive(FIRST, seconds(long)));
        let [first, second, third] = blocks;
        let left = Block {
            from: first.from.after(seconds(30)),
            ..first
        };
        assert_eq!(cockpit.blocks(), [third, second, left]);
        // One that is longer than all has its end left.
        let long = cockpit.receive(FIRST, seconds(200));
        let kept = cockpit.blocks();
        assert_eq!(kept.len(), 1);
        assert_eq!((kept[0].to, kept[0].length()), (long.to, seconds(150)));
        // Of short ones there is a limit to the number.
        for _ in 0..MOST_BLOCKS + 3 {
            cockpit.receive(FIRST, STEP);
        }
        let kept = cockpit.blocks();
        assert_eq!(kept.len(), MOST_BLOCKS);
        assert!(kept.iter().all(|block| block.length() == STEP));
    }
}

/// [2: CNS-212]
#[test]
fn what_is_recorded_is_the_radio_on_which_the_crew_talks() {
    for mut cockpit in Cockpit::each() {
        cockpit.receive(SECOND, seconds(2));
        assert_eq!(cockpit.blocks(), []);
        cockpit.press(Key::Talk(SECOND));
        let block = cockpit.receive(SECOND, seconds(2));
        cockpit.receive(FIRST, seconds(2));
        assert_eq!(cockpit.blocks(), [block]);
        cockpit.press(Key::Play);
        // An event stops it, and a clock that is set takes the recordings with it.
        let event = cockpit
            .events
            .happen(cockpit.now, Of::Deck, Happening::Rewind);
        cockpit.deck.hear(&event).unwrap();
        cockpit.go(&[]);
        assert_eq!(cockpit.playing(), None);
        assert_eq!(cockpit.blocks(), [block]);
        let event = cockpit
            .events
            .happen(cockpit.now, Of::Deck, Happening::ClockSet);
        cockpit.deck.hear(&event).unwrap();
        cockpit.go(&[]);
        assert_eq!(cockpit.blocks(), []);
    }
}
