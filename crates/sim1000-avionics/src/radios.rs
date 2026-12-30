// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The radios as the bars at the top of both displays show them.

use avionics_base::memory::Ident;

/// One of the two radios of a kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Which {
    /// The upper one.
    #[default]
    First,
    /// The lower one.
    Second,
}

/// What a radio is tuned to, in kilohertz as the channel is named: 118.005 is 118005.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Frequencies {
    /// The one it works on. None when unknown.
    pub active: Option<u32>,
    /// The one that the transfer key puts in its place. None when unknown.
    pub standby: Option<u32>,
}

/// The radios of a kind. The default is two that have told nothing yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Radios<R> {
    /// The first radio.
    pub first: R,
    /// The second radio.
    pub second: R,
    /// The one that the knob tunes and the transfer key changes.
    pub tuned: Which,
    /// Whether the first and the second are in use: for talking, or as the source of the navigation. Both are when
    /// each pilot talks on one of them.
    pub selected: [bool; 2],
    /// The volume of the tuned one in percent, for as long as it is shown after a change.
    pub volume: Option<u8>,
}

impl<R> Radios<R> {
    /// Both radios from the top.
    pub fn each(&self) -> [(Which, &R); 2] {
        [(Which::First, &self.first), (Which::Second, &self.second)]
    }

    /// Whether this one is in use.
    #[must_use]
    pub const fn is_selected(&self, which: Which) -> bool {
        let [first, second] = self.selected;
        match which {
            Which::First => first,
            Which::Second => second,
        }
    }
}

/// What the display says of a radio for talking, where it says anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ComSign {
    /// The automatic squelch is off, so noise is heard all the time.
    SquelchOff,
    /// It receives.
    Receiving,
    /// It transmits.
    Transmitting,
}

/// A radio for talking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ComRadio {
    /// Nothing when they are not known, as after a failure.
    pub frequencies: Option<Frequencies>,
    /// What it does.
    pub sign: Option<ComSign>,
}

/// A radio for navigation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NavRadio {
    /// Nothing when they are not known, as after a failure.
    pub frequencies: Option<Frequencies>,
    /// The identifier that it receives from the station; empty without one.
    pub station: Ident,
    /// Whether the crew listens to the identifier.
    pub heard: bool,
}
