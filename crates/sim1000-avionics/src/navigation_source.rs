// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the course pointer of the compass goes by, and the courses that the crew has selected.
//!
//! Without an active leg of the flight plan the satellites as the source give what the display has without a
//! plan, which is a course and nothing beside it.

use avionics_base::course::{self, Rule, Way};
use avionics_base::memory::Ident;
use avionics_base::readings::{
    Deflection, Degrees, Heard, Kilohertz, NavSignal, Radio, Readings, UnitKind,
};
use avionics_base::time::Time;

use crate::flight_plan::{Held, Phase};
use crate::radios::Which;
use crate::reach;
use crate::unit::once_round;

/// How the needle moves along a radial, as in an indicator with a needle: ten degrees are the end of the
/// scale. Basis: assumed.
const RADIAL: Rule = Rule {
    full: Degrees(10.0),
    across: Degrees(1.0),
};
/// Every course once both displays have got their power. Basis: assumed.
const FIRST_COURSE: u16 = 360;

/// What the navigation goes by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Source {
    /// The flight plan and the satellites.
    #[default]
    Satellites,
    /// What a radio for navigation hears.
    Radio(Which),
}

/// Where a course leads that goes through a station or a waypoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Leads {
    /// To it.
    To,
    /// Away from it.
    From,
}

/// Where the bar of the deviation stands, for one that looks along the pointer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Deviation {
    /// So far to the right of the pointer, and below zero to its left. One is the second dot.
    Right(f64),
    /// At its stop, because the receiver measures no further. Nothing says how far the course is.
    AtStop {
        /// To the right of the pointer, and not to its left.
        right: bool,
    },
}

impl Deviation {
    /// None while the deflection is not known, and for one at a stop that has no side: a bar in the middle
    /// would say that the aircraft is on the course.
    fn of(deflection: Deflection) -> Option<Self> {
        let right = deflection.by.valid()?.0;
        if !deflection.is_least {
            return Some(Self::Right(right));
        }
        (right != 0.0).then_some(Self::AtStop { right: right > 0.0 })
    }
}

/// The course as the compass shows it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Course {
    /// What it goes by.
    pub source: Source,
    /// Whether the radio that it goes by is tuned to a localizer.
    pub is_localizer: bool,
    /// The course in whole degrees from 1 to 360 from magnetic north. None while that of the active leg is not
    /// known.
    pub degrees: Option<u16>,
    /// Where the bar stands. There is none while that is not known.
    ///
    /// The course lies on that side of the aircraft, but for a localizer against whose course the
    /// pointer is set: the beam moves the bar whatever course is selected.
    pub deviation: Option<Deviation>,
    /// Where it leads: for a course through a station that is received, and for one to a waypoint.
    pub leads: Option<Leads>,
    /// How far the aircraft is to the right of the active leg, nautical miles. None for a radio.
    pub across_nm: Option<f64>,
    /// The phase of the flight along the plan. None for a radio.
    pub phase: Option<Phase>,
    /// The approach cannot be relied on at the level that the phase names.
    pub is_doubtful: bool,
    /// The deviation at the second dot that the crew has chosen, nautical miles, where that of the phase would be
    /// wider. The bar goes by it then.
    pub chosen_nm: Option<f64>,
    /// The active leg is flown on a heading and not along a line.
    pub is_heading: bool,
    /// Why the plan stays on the active leg. None for a radio, and while it goes on by itself.
    pub held: Option<Held>,
}

impl Course {
    /// That of a plan without an active leg, as in 02177-03b#fig-3-18.
    pub(crate) fn without_a_leg() -> Self {
        Self {
            phase: Some(Phase::Enroute),
            ..Self::default()
        }
    }

    /// Takes away what was heard on the frequency from which its radio goes away to `khz`.
    pub(crate) fn retune(&mut self, khz: u32) {
        self.is_localizer = is_localizer(Some(Kilohertz(f64::from(khz))));
        self.deviation = None;
        self.leads = None;
    }
}

impl Default for Course {
    fn default() -> Self {
        Self {
            source: Source::default(),
            is_localizer: false,
            degrees: Some(FIRST_COURSE),
            deviation: None,
            leads: None,
            across_nm: None,
            phase: None,
            is_doubtful: false,
            chosen_nm: None,
            is_heading: false,
            held: None,
        }
    }
}

/// The source that the crew has chosen, and the course for each radio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Courses {
    source: Source,
    first: u16,
    second: u16,
    /// Last known localizer classification per NAV radio, kept when the active frequency is lost.
    was_localizer: [bool; 2],
}

impl Default for Courses {
    fn default() -> Self {
        Self {
            source: Source::default(),
            first: FIRST_COURSE,
            second: FIRST_COURSE,
            was_localizer: [false; 2],
        }
    }
}

impl Courses {
    pub(crate) const fn source(&self) -> Source {
        self.source
    }

    /// The courses selected for the first and the second radio, in whole degrees from 1 to 360.
    pub(crate) const fn selected(&self) -> [u16; 2] {
        [self.first, self.second]
    }

    /// Goes on to the next source.
    pub(crate) const fn choose(&mut self) {
        self.source = match self.source {
            Source::Satellites => Source::Radio(Which::First),
            Source::Radio(Which::First) => Source::Radio(Which::Second),
            Source::Radio(Which::Second) => Source::Satellites,
        };
    }

    /// Goes over to the localizer that this radio is tuned to. The course that is selected for the radio stays.
    pub(crate) const fn go_over(&mut self, which: Which) {
        self.source = Source::Radio(which);
    }

    /// Turns the course of the radio that is the source. The course of a flight plan the crew cannot turn.
    pub(crate) fn turn(&mut self, clicks: i8) {
        if let Some((_, course)) = self.chosen() {
            *course = once_round(i32::from(*course).saturating_add(i32::from(clicks)));
        }
    }

    /// Selects this course for navigation radio `nav` (`1` or `2`), regardless of the active CDI source.
    pub(crate) const fn select(&mut self, nav: u8, degrees: u16) {
        if degrees > 360 {
            return;
        }
        let degrees = if degrees == 0 { 360 } else { degrees };
        match nav {
            1 => self.first = degrees,
            2 => self.second = degrees,
            _ => {}
        }
    }

    /// Selects the course straight to the station that is the source. Without a radial nothing changes.
    pub(crate) fn centre(&mut self, now: Time, readings: &Readings<'_>) {
        let Some((which, course)) = self.chosen() else {
            return;
        };
        let signal = heard(readings, which, now).unwrap_or_default();
        if signal.heard.known() != Some(Heard::Vor) {
            return;
        }
        if let Some(radial) = signal.radial.valid() {
            *course = once_round((radial.0 + 180.5) as i32);
        }
    }

    const fn chosen(&mut self) -> Option<(Which, &mut u16)> {
        match self.source {
            Source::Satellites => None,
            Source::Radio(which) => Some(match which {
                Which::First => (which, &mut self.first),
                Which::Second => (which, &mut self.second),
            }),
        }
    }

    /// What the radio that is the source hears.
    pub(crate) fn signal(&self, now: Time, readings: &Readings<'_>) -> Option<NavSignal> {
        match self.source {
            Source::Satellites => None,
            Source::Radio(which) => heard(readings, which, now),
        }
    }

    /// Goes on to the frequencies that both radios have at `now`.
    pub(crate) fn hear(&mut self, now: Time, readings: &Readings<'_>) {
        for (slot, which) in self
            .was_localizer
            .iter_mut()
            .zip([Which::First, Which::Second])
        {
            if let Some(frequency) = radio(readings, which, now).active.valid() {
                *slot = is_localizer(Some(frequency));
            }
        }
    }

    /// The course as it is shown at `now`.
    pub(crate) fn shown(&self, now: Time, readings: &Readings<'_>) -> Course {
        let source = self.source;
        let signal = self.signal(now, readings).unwrap_or_default();
        let ([first, second], [is_first, is_second]) = (self.selected(), self.was_localizer);
        let (degrees, was_localizer) = match source {
            Source::Satellites => return Course::default(),
            Source::Radio(Which::First) => (first, is_first),
            Source::Radio(Which::Second) => (second, is_second),
        };
        let along = course::along(&signal, Degrees(f64::from(degrees)), RADIAL);
        // As in a mechanical indicator the beam alone moves the bar, whatever course is selected. So the
        // front course is to be selected on the back course too: 02177-03b#s7-4-backcourse-mode-bc.
        let deflection = match signal.heard.known() {
            Some(Heard::Localizer) => signal.beam,
            _ => along.deflection,
        };
        Course {
            source,
            is_localizer: was_localizer,
            degrees: Some(degrees),
            deviation: Deviation::of(deflection),
            leads: match along.way {
                Some(Way::To) => Some(Leads::To),
                Some(Way::From) => Some(Leads::From),
                Some(Way::Inbound | Way::Against | Way::Neither) | None => None,
            },
            ..Course::default()
        }
    }
}

const fn number(which: Which) -> u8 {
    match which {
        Which::First => 1,
        Which::Second => 2,
    }
}

pub(crate) fn radio(readings: &Readings<'_>, which: Which, now: Time) -> Radio {
    reach::radio(readings, UnitKind::Nav, number(which), now)
}

/// What this radio hears on the frequency that it is tuned to. What it has heard on the one before says
/// nothing, and neither does a radio that is not reached.
pub(crate) fn heard(readings: &Readings<'_>, which: Which, now: Time) -> Option<NavSignal> {
    if !reach::works(readings, number(which), now) {
        return None;
    }
    let tuned = radio(readings, which, now).active;
    let its = readings.signals.iter().filter(|told| {
        let unit = told.from().unit();
        unit.kind == UnitKind::Nav && unit.number == number(which)
    });
    // One that listens on two frequencies says something of each.
    let mut its = its.map(|told| told.read_at(now));
    its.find(|signal| signal.is_of(tuned))
}

/// The letters of the station that this radio hears, once they are decoded, and its frequency.
pub(crate) fn station(
    readings: &Readings<'_>,
    which: Which,
    now: Time,
) -> Option<(Kilohertz, Ident)> {
    let signal = heard(readings, which, now)?;
    Some((signal.khz.valid()?, signal.letters.known()?))
}

/// Whether a frequency is that of a localizer: from 108.10 to 111.95 MHz those with an odd tenth.
pub(crate) fn is_localizer(frequency: Option<Kilohertz>) -> bool {
    let Some(Kilohertz(khz)) = frequency else {
        return false;
    };
    // A whole number in kilohertz, but for how the host has reckoned it.
    let tenths = (khz + 0.5) as u32 / 100;
    (1_081..1_120).contains(&tenths) && tenths & 1 == 1
}

#[cfg(test)]
mod tests;
