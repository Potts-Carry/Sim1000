// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the timers and the statistics of the trip, and what is counted for it whether or not
//! anybody looks.

use core::time::Duration;

use avionics_base::readings::{Knots, Message, Readings, Unit, UnitKind, Utc};
use avionics_base::step::{Tick, Timer};
use avionics_base::time::Time;
pub use avionics_systems::timers::Counts;
use avionics_systems::timers::{Airborne, CrewTimer, FlightTime};

use crate::flight_log::Log;
use crate::messages::Messages;
use crate::unit::told;

mod fields;
mod plans;
mod scheduler;

pub(crate) use fields::turned;
pub use fields::{Button, Cursor, Entry, Field, direction, figures};
pub use plans::{Letters, Part, long_figures};
pub(crate) use plans::{SOME_DAY, other_day};
pub use scheduler::{Kind, LETTERS, MESSAGES, Scheduled, Scheduler, Words};

/// The seconds of a day.
const DAY_S: f64 = 86_400.0;

/// From when on a time is counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Begins {
    /// From when the displays get their power.
    #[default]
    PowerOn,
    /// From when the aircraft lifts off.
    InAir,
}

impl Begins {
    /// Its name on the page.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::PowerOn => "Pwr-On",
            Self::InAir => "In-Air",
        }
    }

    const fn of<T>(self, [power_on, in_air]: &[T; 2]) -> &T {
        match self {
            Self::PowerOn => power_on,
            Self::InAir => in_air,
        }
    }
}

/// The timer that the crew sets, as it is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GenericTimer {
    /// What it has counted.
    pub time: Duration,
    /// Which way it counts.
    pub counts: Counts,
    /// The button beside it.
    pub button: Button,
}

/// What the page shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UtilityPage {
    /// The timer that the crew sets.
    pub generic: GenericTimer,
    /// The time of the flight, and from when on it is counted.
    pub flight: (Begins, Duration),
    /// The seconds of the day in universal time at the departure, and what counts as that. None before it
    /// and while the time of day is not known.
    pub departure: (Begins, Option<f64>),
    /// Nautical miles since the last reset.
    pub odometer: f64,
    /// Nautical miles of the trip.
    pub trip: f64,
    /// Knots over the ground on the average of the trip. None before the trip has begun.
    pub average: Option<f64>,
    /// The most knots over the ground.
    pub maximum: f64,
    /// The messages for a later time.
    pub scheduled: [Scheduled; MESSAGES],
    /// Whether the data of the flight is written to a card. If not there is none.
    pub is_logging: bool,
    /// The cursor, while it is on.
    pub cursor: Option<Cursor>,
}

/// What the menu of the page sets back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reset {
    Flight,
    Departure,
    Trip,
    Odometer,
    Maximum,
    All,
}

impl Reset {
    /// That of the option with this label.
    pub(crate) fn of(label: &str) -> Option<Self> {
        Some(match label {
            "Reset Flight Timer" => Self::Flight,
            "Reset Departure Time" => Self::Departure,
            "Reset Trip ODOM/AVG GS" => Self::Trip,
            "Reset Odometer" => Self::Odometer,
            "Reset Maximum Speed" => Self::Maximum,
            "Reset All" => Self::All,
            _ => return None,
        })
    }
}

/// A departure.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Departure {
    /// There was none.
    #[default]
    None,
    /// It was at this instant, and nobody has known the time of day since.
    At(Time),
    /// It was so many seconds after midnight.
    Recorded(f64),
}

/// What is counted. The default has never had power.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Utility {
    has_power: bool,
    airborne: Airborne,
    generic: CrewTimer,
    counts: Counts,
    button: Button,
    /// The time since the power came, and that in the air.
    powered: Timer,
    flown: FlightTime,
    /// The departure when the power comes counts as that, and when the lift-off does.
    departures: [Departure; 2],
    /// From when on the crew wants the time of the flight and the departure.
    begins: [Begins; 2],
    odometer: f64,
    trip: f64,
    trip_time: Duration,
    maximum: f64,
    messages: Messages,
    time_of_day: Option<Duration>,
    /// When the data of the flight is written down.
    pub(crate) log: Log,
}

impl Utility {
    /// Goes on by a step, of displays of which one `has_power` or none.
    pub(crate) fn step(&mut self, tick: &Tick, readings: &Readings<'_>, has_power: bool) {
        let now = tick.now();
        if has_power && !self.has_power {
            self.powered = Timer::new();
            self.flown.reset();
            self.airborne = Airborne::new();
            self.departures = [Departure::At(now), Departure::None];
            self.messages.scheduler.begin();
        } else {
            self.powered.step(tick, has_power);
        }
        self.has_power = has_power;
        if !has_power {
            return;
        }
        if self.generic.step(tick) {
            self.messages.timer_expires();
        }
        // The way that is flown is counted by what is measured alone: with a reckoned speed it stands still.
        let track = told(readings.track, UnitKind::SatelliteReceiver, 1, now);
        let speed = track.ground_speed.valid();
        self.fly(tick, readings, speed);
        let utc = told(readings.utc, UnitKind::SatelliteReceiver, 1, now);
        self.record(&utc, now);
        self.time_of_day = time_of_day(readings.utc, now);
        let passed = tick.since_last().unwrap_or_default();
        self.messages.scheduler.step(passed, utc.unix_s());
        self.travel(speed, passed);
    }

    fn fly(&mut self, tick: &Tick, readings: &Readings<'_>, speed: Option<Knots>) {
        let airframe = readings.airframe.map(|told| told.read_at(tick.now()));
        let on_ground = airframe.unwrap_or_default().on_ground.known();
        let flew = self.airborne.flies();
        let flies = self.airborne.step(tick, on_ground, speed);
        self.flown.step(tick, flies);
        if flies && !flew {
            let [_, lift_off] = &mut self.departures;
            *lift_off = Departure::At(tick.now());
        }
    }

    /// Writes the time of day of the departures down, as soon as it is known.
    fn record(&mut self, utc: &Utc, now: Time) {
        let Some(time) = utc.time.valid() else {
            return;
        };
        for departure in &mut self.departures {
            if let Departure::At(at) = departure {
                let since = now.since(*at).unwrap_or_default().as_secs_f64() % DAY_S;
                let then = time.0 - since;
                *departure = Departure::Recorded(if then < 0.0 { then + DAY_S } else { then });
            }
        }
    }

    /// Counts the way at this speed. While that is not known everything stands still.
    fn travel(&mut self, speed: Option<Knots>, passed: Duration) {
        let Some(Knots(knots)) = speed.filter(|speed| speed.0.is_finite() && speed.0 >= 0.0) else {
            return;
        };
        let miles = knots * passed.as_secs_f64() / 3_600.0;
        self.odometer += miles;
        self.trip += miles;
        self.trip_time = self.trip_time.saturating_add(passed);
        self.maximum = self.maximum.max(knots);
    }

    /// Whether the aircraft is in the air, as the last step found it.
    pub(crate) const fn flies(&self) -> bool {
        self.airborne.flies()
    }

    /// Sets something back at `now`.
    pub(crate) fn reset(&mut self, what: Reset, now: Time) {
        let is = |one| what == one || what == Reset::All;
        if is(Reset::Flight) {
            self.powered = Timer::new();
            self.flown.reset();
        }
        if is(Reset::Departure) {
            self.departures = [Departure::At(now); 2];
        }
        if is(Reset::Trip) {
            self.trip = 0.0;
            self.trip_time = Duration::ZERO;
        }
        if is(Reset::Odometer) {
            self.odometer = 0.0;
        }
        if is(Reset::Maximum) {
            self.maximum = 0.0;
        }
    }

    /// The time since midnight in universal time, while a satellite receiver tells it.
    #[must_use]
    pub const fn time_of_day(&self) -> Option<Duration> {
        self.time_of_day
    }

    /// The messages that have come, and those for a later time.
    pub(crate) const fn messages(&self) -> &Messages {
        &self.messages
    }

    /// The same, for the display on which they come.
    pub(crate) const fn messages_mut(&mut self) -> &mut Messages {
        &mut self.messages
    }

    /// The time of the flight, from when on the crew has it counted.
    pub(crate) fn flight_time(&self) -> Duration {
        let [flight, _] = self.begins;
        *flight.of(&[self.powered.elapsed(), self.flown.time()])
    }

    /// The timer that the crew sets.
    #[must_use]
    pub const fn timer(&self) -> GenericTimer {
        GenericTimer {
            time: self.generic.shown().time,
            counts: self.counts,
            button: self.button,
        }
    }

    /// What the page shows, with this cursor.
    #[must_use]
    pub fn page(&self, cursor: Option<Cursor>) -> UtilityPage {
        let [flight, departure] = self.begins;
        let hours = self.trip_time.as_secs_f64() / 3_600.0;
        let recorded = match departure.of(&self.departures) {
            Departure::Recorded(seconds) => Some(*seconds),
            Departure::None | Departure::At(_) => None,
        };
        UtilityPage {
            generic: self.timer(),
            flight: (flight, self.flight_time()),
            departure: (departure, recorded),
            odometer: self.odometer,
            trip: self.trip,
            average: (hours > 0.0).then_some(self.trip / hours),
            maximum: self.maximum,
            scheduled: self.messages.scheduler.shown(),
            is_logging: self.log.has_card(),
            cursor,
        }
    }
}

/// The time since midnight at `now`: what the first receiver has told, and how long ago that was.
fn time_of_day(messages: &[Message<Utc>], now: Time) -> Option<Duration> {
    let first = Unit {
        kind: UnitKind::SatelliteReceiver,
        number: 1,
    };
    let its = messages.iter().find(|told| told.from().unit() == first)?;
    let then = its.read_at(now).time.valid()?;
    // A message can be a little ahead of the step. One that is further ahead was refused above.
    let since = now.since(its.at()).unwrap_or_default().as_secs_f64();
    Duration::try_from_secs_f64((then.0 + since) % DAY_S).ok()
}

#[cfg(test)]
mod tests;
