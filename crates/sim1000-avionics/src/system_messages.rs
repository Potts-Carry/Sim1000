// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The messages of the system that tell the crew what the units say, or no longer say.
//!
//! What a unit reports of itself, such as that it needs service, is in [`faults`](crate::faults).
//!
//! Not here yet: those of a supply that is too low and of a large magnetic variation, for which no source has
//! a limit.

pub(crate) mod causes;

use core::time::Duration;

use avionics_base::memory::Ident;
use avionics_base::readings::Degrees;

use crate::faults::{self, Faults};
use crate::messages::Notice;
use crate::nearest::airspaces::Proximity;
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
    /// The directions have counted from true north ever since the power came.
    NotMagnetic,
    /// A steep turn is seconds ahead.
    SteepTurn,
    /// An airspace lies so to the aircraft, of a kind of which the crew wants to hear.
    Airspace(Proximity),
    /// The next altitude of the plan cannot be reached any more.
    AltitudeOutOfReach,
    /// Something keeps the crew from being led down to the next altitude of the plan.
    NoWayDown(Bar),
    /// The approach that is loaded wants something of the crew.
    Approach(Lacks),
    /// The satellites do not give any more what the approach needs.
    Lost(Loss),
    /// The end of the flight is as near as the crew has set.
    Arrival,
    /// The expect-further-clearance time of an active holding pattern has passed (`ANN-181`).
    HoldExpired,
}

/// What keeps the crew from being led down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bar {
    /// The aircraft is too far beside its course.
    BesideCourse,
    /// It goes in another direction than its course.
    OffTrack,
    /// A leg of no known length lies before the altitude.
    Leg,
}

/// What the approach in the plan still lacks, near its final fix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lacks {
    /// None of its legs is flown.
    Activation,
    /// No radio is tuned to its localizer.
    Frequency,
    /// A radio is, and is not the source of the course.
    Source,
}

/// What the crew has to do where the satellites do not give what the approach needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loss {
    /// To give it up.
    Abort,
    /// To fly it on at a lower level.
    Downgrade,
    /// To let the altimeter lead down.
    Advisory,
}

impl About {
    /// Each of them, in the order of the window. The guide says that they have an order by weight, and not
    /// which. Basis: assumed, requirement ANN-344.
    pub const ALL: [Self; 38] = [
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
        Self::NotMagnetic,
        Self::SteepTurn,
        Self::Airspace(Proximity::Inside),
        Self::Airspace(Proximity::AheadNear),
        Self::Airspace(Proximity::Ahead),
        Self::Airspace(Proximity::Near),
        Self::AltitudeOutOfReach,
        Self::NoWayDown(Bar::BesideCourse),
        Self::NoWayDown(Bar::OffTrack),
        Self::NoWayDown(Bar::Leg),
        Self::Lost(Loss::Abort),
        Self::Lost(Loss::Downgrade),
        Self::Lost(Loss::Advisory),
        Self::Approach(Lacks::Activation),
        Self::Approach(Lacks::Frequency),
        Self::Approach(Lacks::Source),
        Self::Arrival,
        Self::HoldExpired,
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
    /// The waypoint that it names, if it names one.
    pub waypoint: Option<Ident>,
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
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SystemMessages {
    /// For how long the cause of each has held, if it does.
    held: [Option<Duration>; MOST],
    /// How far the crew is with those that have come.
    pub(crate) notices: [Option<Notice>; MOST],
    /// Those of the first and of the second radio whose course was not the selected one the last time.
    localizers: [Option<Localizer>; 2],
    /// The end of the flight that was reached last.
    arrived: Option<Ident>,
    /// Whether the directions have counted from magnetic north since the power came.
    was_magnetic: bool,
    known: causes::Known,
    /// Whether the first avionics unit, which makes the sounds, has failed.
    is_mute: bool,
    /// The faults that the units reported the last time.
    reported: Faults,
    /// How far the crew is with the messages of the faults, in the order of [`faults::all`].
    pub(crate) faults: FaultNotices,
}

impl Default for SystemMessages {
    fn default() -> Self {
        Self {
            held: [None; MOST],
            notices: [None; MOST],
            localizers: [None; 2],
            arrived: None,
            was_magnetic: false,
            known: causes::Known::default(),
            is_mute: false,
            reported: Faults::default(),
            faults: FaultNotices::default(),
        }
    }
}

/// How far the crew is with the message of each fault.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FaultNotices(pub(crate) [Option<Notice>; faults::COUNT]);

impl Default for FaultNotices {
    fn default() -> Self {
        Self([None; faults::COUNT])
    }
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
        self.faults.0 = self.faults.0.map(|notice| notice.map(left));
    }

    /// Goes on with what the units report. The message of a fault comes at once, and anew when the fault does.
    pub(crate) fn hear(&mut self, faults: &Faults) {
        let before = core::mem::replace(&mut self.reported, *faults).each();
        let each = before.into_iter().zip(faults.each());
        for (notice, (was, is)) in self.faults.0.iter_mut().zip(each) {
            *notice = after(*notice, [is, is && !was], false);
        }
    }

    /// Whether the crew has read what it has to do as this is lost.
    pub(crate) fn has_read(&self, loss: Option<Loss>) -> bool {
        let is_it = |about| loss.is_some_and(|loss| about == About::Lost(loss));
        let mut all = About::ALL.into_iter().zip(self.notices);
        all.any(|(about, notice)| {
            is_it(about) && matches!(notice, Some(Notice::Read | Notice::Left))
        })
    }

    /// For how long the end of the flight has been as near as the crew has set, while it is.
    pub(crate) fn arrived_for(&self) -> Option<Duration> {
        let mut held = About::ALL.into_iter().zip(self.held);
        held.find(|(about, _)| *about == About::Arrival)?.1
    }

    /// Whether the crew has been told that nobody flies the approach in the plan, for as long as that is so.
    pub(crate) fn tells_of_an_idle_approach(&self) -> bool {
        let mut all = About::ALL.into_iter().zip(self.notices);
        all.any(|(about, notice)| about == About::Approach(Lacks::Activation) && notice.is_some())
    }

    /// Whether nothing makes the sounds of the deck.
    pub(crate) const fn is_mute(&self) -> bool {
        self.is_mute
    }

    /// The faults whose messages have come.
    pub(crate) fn faults(&self) -> Faults {
        let mut notices = self.faults.0.iter();
        Faults::of(|_| notices.next().is_some_and(Option::is_some))
    }

    /// Those that have come, in the order of the window.
    pub(crate) fn came(&self) -> impl Iterator<Item = SystemMessage> + use<> {
        let [first, second] = self.localizers;
        let arrived = self.arrived;
        let all = About::ALL.into_iter().zip(self.notices);
        all.filter_map(move |(about, notice)| {
            let localizer = match about {
                About::CheckCourse(Which::First) => first,
                About::CheckCourse(Which::Second) => second,
                _ => None,
            };
            notice.map(|_| SystemMessage {
                about,
                localizer,
                waypoint: arrived.filter(|_| about == About::Arrival),
            })
        })
    }
}

/// How a message stands after a step: `before`, while its cause `holds` or not, which `has_come` when it has just
/// held for long enough. One that `stays` is not deleted with its cause.
const fn after(
    before: Option<Notice>,
    [holds, has_come]: [bool; 2],
    stays: bool,
) -> Option<Notice> {
    match before {
        _ if has_come => Some(Notice::Waits),
        Some(Notice::Left) if !holds && !stays => None,
        before => before,
    }
}

#[cfg(test)]
mod tests;
