// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The recorder of what the radio received on which the crew talks: 02177-03b#s4-5-clearance-recorder-and-player.
//!
//! It knows when each block was received and which one plays from when on. The sound itself whoever makes sounds
//! keeps by the same clock.

use core::time::Duration;

use avionics_base::time::{STEP, Time};

/// All blocks together are no longer than this: CNS-180.
const LONGEST: Duration = Duration::from_secs(150);
/// So many blocks there are at most. Basis: assumed, requirement CNS-212.
pub const MOST_BLOCKS: usize = 64;

/// A time in which something was received without a break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Block {
    /// When it began, or from when on it is left.
    pub from: Time,
    /// When it ended.
    pub to: Time,
}

impl Block {
    /// How long it is.
    #[must_use]
    pub fn length(&self) -> Duration {
        self.to.since(self.from).unwrap_or_default()
    }

    /// The end of it that is no longer than `left`. None: nothing of it is.
    fn last(self, left: Duration) -> Option<Self> {
        let is_left = left > Duration::ZERO;
        let over = self.length().saturating_sub(left);
        is_left.then(|| Self {
            from: self.from.after(over),
            ..self
        })
    }
}

/// A block that plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Plays {
    /// How many are newer.
    back: usize,
    since: Time,
}

/// The recorder.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Recorder {
    /// The newest first, without gaps.
    blocks: [Option<Block>; MOST_BLOCKS],
    /// The newest one goes on.
    is_recording: bool,
    plays: Option<Plays>,
}

impl Default for Recorder {
    fn default() -> Self {
        Self {
            blocks: [None; MOST_BLOCKS],
            is_recording: false,
            plays: None,
        }
    }
}

impl Recorder {
    /// Goes on to `now` with something that `is_received`, or not.
    pub(super) fn record(&mut self, is_received: bool, now: Time) {
        let goes_on = is_received && self.is_recording;
        self.is_recording = is_received;
        if !is_received {
            return;
        }
        if !goes_on {
            self.blocks.rotate_right(1);
        }
        let Some(newest) = self.blocks.first_mut() else {
            return;
        };
        let from = newest.filter(|_| goes_on).map_or(now, |block| block.from);
        // What the radio says holds until it can say something else.
        let to = now.after(STEP);
        *newest = Some(Block { from, to });
        let mut left = LONGEST;
        for place in &mut self.blocks {
            *place = place.and_then(|block| block.last(left));
            let length = place.map_or(Duration::ZERO, |block| block.length());
            left = left.saturating_sub(length);
        }
    }

    /// Plays the newest block, or that before the one that plays. The oldest one begins anew.
    pub(super) fn play(&mut self, now: Time) {
        let back = self.plays.map_or(0, |plays| plays.back.saturating_add(1));
        let last = self.blocks.iter().flatten().count().checked_sub(1);
        self.plays = last.map(|last| Plays {
            back: back.min(last),
            since: now,
        });
    }

    pub(super) const fn stop(&mut self) {
        self.plays = None;
    }

    /// Ends what has played to its end at `now`.
    pub(super) fn finish(&mut self, now: Time) {
        if self.playing(now).is_none() {
            self.stop();
        }
    }

    /// The block that plays at `now`, and how far it is. None: nothing plays.
    #[must_use]
    pub fn playing(&self, now: Time) -> Option<(Block, Duration)> {
        let Plays { back, since } = self.plays?;
        let block = (*self.blocks.get(back)?)?;
        let into = now.since(since)?;
        (into < block.length()).then_some((block, into))
    }

    /// Whether something plays.
    pub(super) const fn plays(&self) -> bool {
        self.plays.is_some()
    }

    /// What is recorded, the newest first.
    pub fn blocks(&self) -> impl Iterator<Item = Block> + '_ {
        self.blocks.iter().copied().flatten()
    }
}
