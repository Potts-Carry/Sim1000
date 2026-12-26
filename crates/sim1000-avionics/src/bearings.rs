// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The two bearing pointers of the compass: what the crew has chosen for each, and what it says.
//!
//! Not here yet: the distance to the source and the waypoint of a flight plan, for which the deck does not
//! know the places of stations and waypoints, and a receiver for beacons, which is an option.

use avionics_base::memory::Ident;
use avionics_base::readings::{Heard, Readings};
use avionics_base::time::Time;

use crate::navigation_source::{Source, heard, is_localizer, radio};
use crate::radios::Which;
use crate::tuning::whole;

/// The words on the softkey of each pointer.
pub(crate) const KEYS: [&str; 2] = ["Bearing 1", "Bearing 2"];

/// What stands for the source of a bearing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Name {
    /// The letters of the station.
    Letters(Ident),
    /// The frequency in kilohertz, until the letters are known.
    Frequency(u32),
}

/// What one pointer and its window show.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pointer {
    /// What it points to.
    pub source: Source,
    /// How that is called; nothing while there is none.
    pub name: Option<Name>,
    /// Where it lies, in degrees from magnetic north. Without that there is a window and no pointer.
    pub to: Option<f64>,
}

/// What the crew has chosen for each pointer. At first there is none. Basis: assumed.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Bearings {
    chosen: [Option<Source>; 2],
}

impl Bearings {
    /// Goes on to the next source of the pointer whose key this is; after the last one it is gone.
    pub(crate) fn press(&mut self, label: &str) {
        for (key, chosen) in KEYS.iter().zip(&mut self.chosen) {
            if *key == label {
                *chosen = match chosen {
                    None => Some(Source::Radio(Which::First)),
                    Some(Source::Radio(Which::First)) => Some(Source::Radio(Which::Second)),
                    Some(Source::Radio(Which::Second)) => Some(Source::Satellites),
                    Some(Source::Satellites) => None,
                };
            }
        }
    }

    /// What both show at `now`.
    pub(crate) fn shown(&self, now: Time, readings: &Readings<'_>) -> [Option<Pointer>; 2] {
        self.chosen.map(|source| match source? {
            source @ Source::Satellites => Some(Pointer {
                source,
                name: None,
                to: None,
            }),
            Source::Radio(which) => by_radio(which, now, readings),
        })
    }
}

/// What this radio says. On the frequency of a localizer there is neither a pointer nor a window.
fn by_radio(which: Which, now: Time, readings: &Readings<'_>) -> Option<Pointer> {
    let frequency = radio(readings, which, now).active.valid();
    if is_localizer(frequency) {
        return None;
    }
    let signal = heard(readings, which, now);
    let station = signal.filter(|signal| signal.heard.known() == Some(Heard::Vor));
    let letters = station.and_then(|signal| signal.letters.known());
    let radial = station.and_then(|signal| signal.radial.valid());
    Some(Pointer {
        source: Source::Radio(which),
        name: letters
            .map(Name::Letters)
            .or(frequency.map(|khz| Name::Frequency(whole(khz)))),
        to: radial.map(|radial| (radial.0 + 180.0) % 360.0),
    })
}

#[cfg(test)]
mod tests;
