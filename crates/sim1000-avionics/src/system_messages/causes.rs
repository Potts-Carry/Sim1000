// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the units of the aircraft say, or no longer say, that causes a message of the system.

use core::time::Duration;

use avionics_base::earth::{LatLon, wrap_180};
use avionics_base::readings::{
    AirData, Attitude, Failure, Heading, NavSignal, Position, Reading, Readings, State,
    Transponder, UnitKind,
};
use avionics_base::time::Time;

use super::{About, Bar, Lacks, Localizer, Loss, SystemMessages};
use crate::arrival::Nearness;
use crate::engine_strip::is_silent as interface_is_silent;
use crate::integrity;
use crate::messages::Notice;
use crate::navigation_source::{heard, radio};
use crate::nearest::airspaces::AirspaceNews;
use crate::radios::Which;
use crate::reach;
use crate::setup::North;
use crate::unit::{attitude, nose, once_round, told, true_airspeed};

/// A cause that lasts no longer makes no message: a unit that falls silent has no value first and has failed
/// two seconds later. Basis: assumed, requirement ANN-343.
const SETTLED: Duration = Duration::from_secs(3);
/// A selected course may differ by so many degrees from that of the localizer: requirement ANN-083.
const OFF_DEG: f64 = 10.0;
/// A localizer that is named with whole degrees has another course once that is so many of them away. One that
/// lies between two would else be another one with each step. Basis: assumed, requirement ANN-343.
const SAME_DEG: f64 = 1.0;

/// Where there is no heading: beyond this latitude, north or south, between these longitudes.
/// Requirement ANN-342.
const NORTH: [(f64, [f64; 2]); 4] = [
    (72.0, [-180.0, 180.0]),
    (65.0, [-120.0, -75.0]),
    (70.0, [-128.0, -70.0]),
    (70.0, [85.0, 114.0]),
];
const SOUTH: [(f64, [f64; 2]); 2] = [(70.0, [-180.0, 180.0]), (55.0, [120.0, 165.0])];

fn is_too_far(at: LatLon) -> bool {
    let is_in = |latitude: f64, areas: &[(f64, [f64; 2])]| {
        let mut areas = areas.iter();
        areas
            .any(|(limit, [west, east])| latitude > *limit && (*west..=*east).contains(&at.lon_deg))
    };
    is_in(at.lat_deg, &NORTH) || is_in(-at.lat_deg, &SOUTH)
}

/// What has been known since the power came. What nobody ever told is not lost, so an aircraft without a
/// sensor has no message of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Known {
    position: bool,
    airspeed: bool,
    altitude: bool,
}

/// Whether a value is gone: its unit says that it has failed, or it `was` there.
const fn is_gone(state: State, was: bool) -> bool {
    match state {
        State::Failed(_) => true,
        State::NoData => was,
        State::Valid | State::Test => false,
    }
}

const fn is_silent(state: State) -> bool {
    matches!(state, State::Failed(Failure::Silent))
}

/// Whether the unit itself says that this part of it has failed. One that says nothing any more does not.
const fn is_told_failed(state: State) -> bool {
    matches!(state, State::Failed(_)) && !is_silent(state)
}

/// What the deck knows itself that causes messages.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Flown {
    /// The courses that are selected for both radios.
    pub(crate) courses: [u16; 2],
    /// Whether the place is reckoned, because no satellites tell it.
    pub(crate) is_reckoning: bool,
    /// How near the end of the flight is.
    pub(crate) arrival: Nearness,
    /// Whether a steep turn is seconds ahead.
    pub(crate) turns_steeply: bool,
    /// How the airspaces lie of which the crew wants to hear.
    pub(crate) airspaces: AirspaceNews,
    /// Whether the next altitude of the plan cannot be reached any more.
    pub(crate) is_out_of_reach: bool,
    /// What keeps the crew from being led down to it.
    pub(crate) bar: Option<Bar>,
    /// What the approach in the plan lacks.
    pub(crate) lacks: Option<Lacks>,
    /// What the crew has to do as satellites do not give what it needs any more.
    pub(crate) loss: Option<Loss>,
    /// From which north the directions count.
    pub(crate) north: North,
    /// Whether the key for talking on the first and on the second radio is stuck. The audio panel counts how long it is
    /// held, since it is that count which stops the radio: CNS-222.
    pub(crate) keys_stuck: [bool; 2],
    /// Whether the active holding pattern's EFC time has passed (`ANN-181`).
    pub(crate) hold_expired: bool,
}

/// What the units say at one moment.
struct Heard<'a> {
    now: Time,
    readings: &'a Readings<'a>,
    known: Known,
    attitude: Attitude,
    heading: Heading,
    air: AirData,
    position: Position,
    transponder: Transponder,
    flown: Flown,
    /// Whether the directions have counted from magnetic north since the power came.
    was_magnetic: bool,
}

impl<'a> Heard<'a> {
    fn new(
        now: Time,
        readings: &'a Readings<'a>,
        known: Known,
        (flown, was_magnetic): (Flown, bool),
    ) -> Self {
        Self {
            now,
            readings,
            known,
            attitude: attitude(readings, now),
            heading: nose(readings, now),
            air: told(readings.air, UnitKind::AirData, 1, now),
            position: told(readings.position, UnitKind::SatelliteReceiver, 1, now),
            transponder: told(readings.transponders, UnitKind::Transponder, 1, now),
            flown,
            was_magnetic,
        }
    }

    fn known(&self) -> Known {
        let Known {
            position,
            airspeed,
            altitude,
        } = self.known;
        Known {
            position: position || self.position.place().is_some(),
            airspeed: airspeed || true_airspeed(&self.air).valid().is_some(),
            altitude: altitude || self.air.pressure_altitude.valid().is_some(),
        }
    }

    fn has_no_position(&self) -> bool {
        is_gone(self.position.latitude.state(), self.known.position)
    }

    /// The receiver has failed, or is no longer there.
    fn receiver_failed(&self) -> bool {
        let mut receivers = self.readings.position.iter();
        let is_there = receivers.any(|told| {
            let unit = told.from().unit();
            unit.kind == UnitKind::SatelliteReceiver && unit.number == 1
        });
        let state = self.position.latitude.state();
        matches!(state, State::Failed(_)) || (!is_there && self.known.position)
    }

    /// Whether the message is that the satellites are lost, as it is while the place is reckoned whatever the
    /// receiver lacks: requirements MAP-226 and MAP-242.
    fn has_lost_satellites(&self) -> bool {
        self.flown.is_reckoning || self.receiver_failed()
    }

    fn signal(&self, which: Which) -> NavSignal {
        heard(self.readings, which, self.now).unwrap_or_default()
    }

    /// The localizer that this radio hears and whose course is not the selected one.
    fn localizer(&self, which: Which) -> Option<Localizer> {
        let [first, second] = self.flown.courses;
        let selected = match which {
            Which::First => first,
            Which::Second => second,
        };
        let signal = self.signal(which);
        let letters = signal.letters.known()?;
        let inbound = signal.inbound.valid()?.0;
        let is_off = wrap_180(inbound - f64::from(selected)).abs() > OFF_DEG;
        is_off.then(|| Localizer {
            letters,
            course: Some(once_round((inbound + 0.5) as i32)),
        })
    }

    fn radio_is_silent(&self, kind: UnitKind) -> [bool; 2] {
        [1, 2].map(|number| {
            let radio = reach::radio(self.readings, kind, number, self.now);
            is_silent(radio.active.state())
        })
    }

    /// Whether the first avionics unit has failed. The first radios of both kinds are in it: requirement ANN-354. It
    /// makes the sounds itself, so that it does not matter whether a display reaches it.
    fn has_lost_first_unit(&self) -> bool {
        [UnitKind::Com, UnitKind::Nav].into_iter().all(|kind| {
            let radio = told(self.readings.radios, kind, 1, self.now);
            matches!(radio.active.state(), State::Failed(_))
        })
    }

    /// Whether any unit has been heard and is no longer.
    fn has_silent_unit(&self) -> bool {
        let units = [
            self.attitude.pitch.state(),
            self.heading.magnetic.state(),
            self.air.pressure_altitude.state(),
            self.position.latitude.state(),
            self.transponder.code.state(),
        ];
        let radios = [UnitKind::Com, UnitKind::Nav].map(|kind| self.radio_is_silent(kind));
        units.into_iter().any(is_silent)
            || radios.as_flattened().contains(&true)
            || interface_is_silent(self.readings, self.now)
    }

    /// Whether the cause of this message holds.
    fn holds(&self, about: About) -> bool {
        let is_on = |reading: Reading<bool>| reading.known() == Some(true);
        let has_attitude = self.attitude.pitch.valid().is_some();
        match about {
            About::Magnetometer => is_told_failed(self.heading.magnetometer),
            About::TooFarNorthOrSouth => self.position.place().is_some_and(is_too_far),
            About::NoAirspeed => {
                let state = true_airspeed(&self.air).state();
                has_attitude && is_gone(state, self.known.airspeed)
            }
            About::NoSatellites => has_attitude && self.has_no_position(),
            About::ReceiverFailed => self.has_lost_satellites(),
            About::PoorCoverage => self.has_no_position() && !self.has_lost_satellites(),
            About::NotSure => {
                self.position.place().is_some() && !integrity::is_sure(&self.position)
            }
            About::CheckCourse(which) => self.localizer(which).is_some(),
            // Of a radio that is silent nothing is heard, so that this is what it says itself.
            About::Glideslope(which) => {
                matches!(self.signal(which).hears_slope.state(), State::Failed(_))
            }
            About::RadioSilent(which) => {
                is_silent(radio(self.readings, which, self.now).active.state())
            }
            About::KeyStuck(which) => {
                let [first, second] = self.flown.keys_stuck;
                match which {
                    Which::First => first,
                    Which::Second => second,
                }
            }
            About::Transponder => matches!(self.transponder.is_on.state(), State::Failed(_)),
            About::NoAltitudeSent => {
                let state = self.air.pressure_altitude.state();
                is_on(self.transponder.is_on) && is_gone(state, self.known.altitude)
            }
            About::NoPositionSent => is_on(self.transponder.is_on) && self.has_no_position(),
            About::TransponderTests => is_on(self.transponder.testing),
            About::PathFailed => self.has_silent_unit(),
            About::NotMagnetic => !self.was_magnetic,
            About::SteepTurn => self.flown.turns_steeply,
            About::Airspace(proximity) => self.flown.airspaces.holds(proximity),
            About::AltitudeOutOfReach => self.flown.is_out_of_reach,
            About::NoWayDown(bar) => self.flown.bar == Some(bar),
            About::Approach(lacks) => self.flown.lacks == Some(lacks),
            About::Lost(loss) => self.flown.loss == Some(loss),
            About::Arrival => matches!(self.flown.arrival, Nearness::Reached(_)),
            About::HoldExpired => self.flown.hold_expired,
        }
    }
}

impl Localizer {
    /// Whether it is the one that is `heard` now.
    fn is_still(self, heard: Self) -> bool {
        let courses = self.course.zip(heard.course);
        let away = courses.map(|(is, now)| wrap_180(f64::from(is) - f64::from(now)).abs());
        self.letters == heard.letters && away.is_some_and(|away| away <= SAME_DEG)
    }
}

impl SystemMessages {
    /// Forgets what was known: after an event the aircraft may be another one, with other units.
    pub(crate) fn forget(&mut self) {
        self.known = Known::default();
    }

    /// Goes on from the instant `last` to `now`, with what the deck knows itself.
    pub(crate) fn follow(&mut self, [last, now]: [Time; 2], readings: &Readings<'_>, flown: Flown) {
        let passed = now.since(last).unwrap_or_default();
        // What the crew chooses itself needs no message.
        self.was_magnetic |= flown.north == North::Magnetic;
        let heard = Heard::new(now, readings, self.known, (flown, self.was_magnetic));
        self.is_mute = heard.has_lost_first_unit();
        let arrives = match flown.arrival {
            Nearness::Reached(ident) => Some(ident),
            Nearness::Far | Nearness::Unknown => None,
        };
        // The end of another flight is reached anew.
        let is_another = arrives.is_some() && self.arrived != arrives;
        self.arrived = arrives.or(self.arrived);
        let [first, second] = &mut self.localizers;
        let entries = self.held.iter_mut().zip(&mut self.notices);
        for (about, (held, notice)) in About::ALL.into_iter().zip(entries) {
            let after = match about {
                // What was lost has been so for a while already.
                About::KeyStuck(_)
                | About::SteepTurn
                | About::Arrival
                | About::HoldExpired
                | About::Lost(_) => Duration::ZERO,
                _ => SETTLED,
            };
            // A position that is lost for a while is no reason to say again that the end is reached.
            let is_open = about == About::Arrival && flown.arrival == Nearness::Unknown;
            let holds = heard.holds(about) || (is_open && held.is_some());
            let has_held = |held: Option<Duration>| held.is_some_and(|held| held >= after);
            let is_anew = match about {
                About::Arrival => is_another,
                About::Airspace(proximity) => flown.airspaces.comes(proximity),
                _ => false,
            };
            *held = held.filter(|_| !is_anew);
            let had_come = has_held(*held);
            *held = holds.then(|| held.map_or(Duration::ZERO, |held| held.saturating_add(passed)));
            let has_come = !had_come && has_held(*held);
            // It says that the altimeter leads down, and nobody is to read that where it does not. Basis: assumed,
            // PRC-124.
            let is_void = about == About::Lost(Loss::Advisory) && !holds;
            *notice = notice.filter(|notice| !is_void || *notice != Notice::Waits);
            *notice = super::after(*notice, [holds, has_come], about.stays());
            let (which, named) = match about {
                About::CheckCourse(Which::First) => (Which::First, &mut *first),
                About::CheckCourse(Which::Second) => (Which::Second, &mut *second),
                _ => continue,
            };
            let Some(localizer) = heard.localizer(which) else {
                continue;
            };
            // Of another station than before the crew has not read.
            if !named.is_some_and(|named| named.is_still(localizer)) {
                *named = Some(localizer);
                *notice = notice.map(|_| Notice::Waits);
            }
        }
        self.known = heard.known();
    }
}
