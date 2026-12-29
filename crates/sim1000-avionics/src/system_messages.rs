// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The messages of the system that tell the crew what the units say, or no longer say.
//!
//! Not here yet: those of a supply that is too low and of a large magnetic variation, for which no source has
//! a limit, those of the airspaces and of a steep turn ahead, and all whose cause no reading tells.

pub(crate) mod causes;

use core::time::Duration;

use avionics_base::memory::Ident;
use avionics_base::readings::Degrees;

use crate::messages::Notice;
use crate::radios::Which;
use crate::setup::North;

/// What the message is about. Where there are two radios it is about one of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum About {
    /// The magnetometer has failed.
    Magnetometer,
    /// The aircraft is where the field of the earth gives no heading.
    TooFarNorthOrSouth,
    /// The attitude unit has no true airspeed.
    NoAirspeed,
    /// The attitude unit hears nothing of the satellites.
    NoSatellites,
    /// The receiver of the satellites has failed.
    ReceiverFailed,
    /// It works and finds no position.
    PoorCoverage,
    /// It finds one that is not sure enough.
    NotSure,
    /// The selected course is not that of the localizer.
    CheckCourse(Which),
    /// This receiver of the glideslope has failed.
    Glideslope(Which),
    /// This radio for navigation does not answer.
    RadioSilent(Which),
    /// The key for talking on this radio does not come back.
    KeyStuck(Which),
    /// The transponder has failed.
    Transponder,
    /// The transponder has no pressure altitude to send.
    NoAltitudeSent,
    /// The transponder has no position to send.
    NoPositionSent,
    /// The transponder tests itself.
    TransponderTests,
    /// A unit is no longer heard.
    PathFailed,
}

impl About {
    /// Each of them, in the order of the window. The guide says that they have an order by weight, and not
    /// which. Basis: assumed, requirement ANN-344.
    pub const ALL: [Self; 20] = [
        Self::Magnetometer,
        Self::TooFarNorthOrSouth,
        Self::NoAirspeed,
        Self::NoSatellites,
        Self::ReceiverFailed,
        Self::PoorCoverage,
        Self::NotSure,
        Self::CheckCourse(Which::First),
        Self::CheckCourse(Which::Second),
        Self::Glideslope(Which::First),
        Self::Glideslope(Which::Second),
        Self::RadioSilent(Which::First),
        Self::RadioSilent(Which::Second),
        Self::KeyStuck(Which::First),
        Self::KeyStuck(Which::Second),
        Self::Transponder,
        Self::NoAltitudeSent,
        Self::NoPositionSent,
        Self::TransponderTests,
        Self::PathFailed,
    ];

    /// It is there until the power goes or a new flight begins, also when it was read and its cause is gone:
    /// requirement ANN-330.
    const fn stays(self) -> bool {
        matches!(self, Self::PathFailed)
    }
}

/// How many there can be at a time.
pub(crate) const MOST: usize = About::ALL.len();

/// A localizer whose course is not the selected one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Localizer {
    /// Its letters.
    pub letters: Ident,
    /// Its published course in whole degrees from 1 to 360, from the north from which the displays count. None:
    /// nobody knows how far that is from magnetic north.
    pub course: Option<u16>,
}

/// A message of the system that has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemMessage {
    /// What it is about.
    pub about: About,
    /// The station that it names, if it names one.
    pub localizer: Option<Localizer>,
}

impl SystemMessage {
    /// The same with a course, which is one from magnetic north, as one from this `north`. Magnetic north lies
    /// `east` of true north.
    pub(crate) fn seen_from(self, north: North, east: Option<Degrees>) -> Self {
        let localizer = self.localizer.map(|localizer| Localizer {
            course: localizer
                .course
                .and_then(|course| north.whole(course, east)),
            ..localizer
        });
        Self { localizer, ..self }
    }
}

/// All of them, each in the order of [`About::ALL`]. The default has none, as when the power has just come.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct SystemMessages {
    /// For how long the cause of each has held, if it does.
    held: [Option<Duration>; MOST],
    /// How far the crew is with those that have come.
    pub(crate) notices: [Option<Notice>; MOST],
    /// Those of the first and of the second radio whose course was not the selected one the last time.
    localizers: [Option<Localizer>; 2],
    known: causes::Known,
}

impl SystemMessages {
    /// The window is closed over what was read. A message goes with that and not under the eyes of the crew,
    /// who may open the window when the cause is gone already.
    pub(crate) fn delete_read(&mut self) {
        let left = |notice| match notice {
            Notice::Read => Notice::Left,
            notice => notice,
        };
        self.notices = self.notices.map(|notice| notice.map(left));
    }

    /// Those that have come, in the order of the window.
    pub(crate) fn came(&self) -> impl Iterator<Item = SystemMessage> + use<> {
        let [first, second] = self.localizers;
        let all = About::ALL.into_iter().zip(self.notices);
        all.filter_map(move |(about, notice)| {
            let localizer = match about {
                About::CheckCourse(Which::First) => first,
                About::CheckCourse(Which::Second) => second,
                _ => None,
            };
            notice.map(|_| SystemMessage { about, localizer })
        })
    }
}

impl About {
    /// How the message stands after a step: `before`, while its cause `holds` or not, which `has_come` when it
    /// has just held for long enough.
    const fn after(self, before: Option<Notice>, [holds, has_come]: [bool; 2]) -> Option<Notice> {
        match before {
            _ if has_come => Some(Notice::Waits),
            Some(Notice::Left) if !holds && !self.stays() => None,
            before => before,
        }
    }
}

#[cfg(test)]
mod tests;
