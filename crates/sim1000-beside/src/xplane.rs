// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! X-Plane as the simulator beside the deck.

use std::fmt::Display;
use std::net::SocketAddr;
use std::time::Instant;

use avionics_afcs::demand::ServoDemand;
use avionics_base::readings::{
    AirData, Airframe, Attitude, Bearing, Feet, Knots, Message, Range, Reading, Readings, Volts,
    Yoke,
};
use avionics_base::step::{Events, Pacer, Steps};
use avionics_base::time::Time;
use avionics_base::transponder::Squawk;
use avionics_base::tuning::{Listen, Tune};
use avionics_servos::{CheckedGains, Gains, Seen as ServoSeen};
use avionics_xplane::{
    Change, DmeTuning, EngineSensors, FlyError, Installation, Powerplant, Ranges, Sensed, Sensors,
    ServoSupply, Simulation, Supplies, Supply, XPlane,
};
use sim1000_avionics::unit::Act;
use sim1000_cockpit::{Observation, Turn};
use tracing::warn;

use crate::flight::FlightError;
use crate::simulator::Simulator;

/// The aircraft in X-Plane with its sensors.
#[derive(Debug)]
pub(crate) struct Aircraft {
    xplane: XPlane,
    sensors: Sensors,
    servos: ServoState,
}

/// The latest readings and step instant cached for X-Plane's autopilot servos.
#[derive(Debug, Default)]
struct ServoState {
    at: Option<Time>,
    input: Option<ServoInput>,
    pending: Option<ServoInput>,
    last_error: Option<FlyError>,
}

/// The sensor messages consumed by [`avionics_servos::Seen`] and [`XPlane::fly`].
#[derive(Debug, Clone, Copy)]
struct ServoInput {
    attitude: Option<Message<Attitude>>,
    air: Option<Message<AirData>>,
    airframe: Option<Message<Airframe>>,
    yoke: Yoke,
}

const NO_HANDS: Yoke = Yoke {
    disconnect: Reading::no_data(),
    steering: Reading::no_data(),
    go_around: Reading::no_data(),
    trim: Reading::no_data(),
};

impl ServoInput {
    fn from_readings(readings: &Readings<'_>) -> Self {
        let yoke = (readings.yokes.first())
            .map_or(NO_HANDS, |message| message.read_at(Message::at(message)));
        Self {
            attitude: readings.attitude.first().copied(),
            air: readings.air.first().copied(),
            airframe: readings.airframe,
            yoke,
        }
    }
}

impl ServoState {
    fn reset(&mut self) {
        self.at = None;
        self.input = None;
        self.pending = None;
    }

    fn note(&mut self, steps: &Steps, next: Option<ServoInput>) {
        if let Some(last) = steps.clone().last() {
            self.at = Some(last);
            if let Some(input) = next.or_else(|| self.pending.take()) {
                self.input = Some(input);
            }
        } else if next.is_some() {
            self.pending = next;
        }
    }

    fn seen_and_yoke(&self) -> (ServoSeen, Yoke) {
        let (attitude, air, airframe, yoke) =
            self.input.map_or((None, None, None, NO_HANDS), |input| {
                (input.attitude, input.air, input.airframe, input.yoke)
            });
        let seen = ServoSeen {
            now: self.at.unwrap_or(Time::START),
            attitude,
            air,
            airframe,
        };
        (seen, yoke)
    }

    fn record(&mut self, outcome: Result<(), FlyError>) {
        match outcome {
            Ok(()) | Err(FlyError::NoFlight) => self.last_error = None,
            Err(refused) if self.last_error != Some(refused) => {
                warn!(%refused, "the autopilot servos are not moved");
                self.last_error = Some(refused);
            }
            Err(_) => {}
        }
    }
}

impl Aircraft {
    /// Listens to the X-Plane that listens at `address`.
    pub(crate) fn open(address: SocketAddr) -> Result<Self, FlightError> {
        let fitted = fitted().ok_or(FlightError::Fitted)?;
        Ok(Self {
            xplane: XPlane::open(address, fitted)?,
            sensors: Sensors::new(fitted),
            servos: ServoState::default(),
        })
    }
}

impl Simulator for Aircraft {
    const NAME: &'static str = "X-Plane";
    const SILENT: Simulation = Simulation::Silent;
    type Simulation = Simulation;
    type Heard = avionics_xplane::Turn;
    type Seen = Seen;

    fn turn_blocking(&mut self, now: Instant) -> Result<Self::Heard, FlightError> {
        Ok(self.xplane.turn_blocking(now)?)
    }

    fn simulation(heard: &Self::Heard) -> Simulation {
        heard.simulation
    }

    fn is_paused(simulation: Simulation) -> bool {
        matches!(simulation, Simulation::Paused | Simulation::Replays)
    }

    fn turn(&mut self, heard: &Self::Heard, pacer: &mut Pacer, events: &mut Events) -> Turn<Seen> {
        let made = turn(heard, &mut self.sensors)(pacer, events);
        if made.clock_set.is_some() || made.is_new_flight {
            self.servos.reset();
        }
        let next = (made.seen.as_ref()).map(|seen| ServoInput::from_readings(&seen.readings()));
        self.servos.note(&made.steps, next);
        made
    }

    fn tune(&mut self, tune: &Tune, now: Instant) -> Result<(), impl Display> {
        self.xplane.tune(tune, now)
    }

    fn listen(&mut self, listen: &Listen, now: Instant) -> Result<(), impl Display> {
        self.xplane.listen(listen, now)
    }

    const HAS_SERVOS: bool = true;

    fn fly(&mut self, demand: &ServoDemand, now: Instant) {
        let (seen, yoke) = self.servos.seen_and_yoke();
        let outcome = self.xplane.fly(demand, &yoke, &seen, now);
        self.servos.record(outcome);
    }

    fn squawk(&mut self, squawk: &Squawk, now: Instant) -> Result<(), impl Display> {
        self.xplane.squawk(squawk, now)
    }
}

/// What the sensors in X-Plane say.
#[derive(Debug)]
pub(crate) struct Seen(Sensed);

impl Observation for Seen {
    fn readings(&self) -> Readings<'_> {
        self.0.readings()
    }
}

/// What is fitted in the light single with two displays. Requirement CNS-058 names what the radios to
/// talk with can be tuned to. The other ranges are wide enough for any flight of such an aircraft, and
/// keep out what no sensor can say. Basis: assumed.
fn fitted() -> Option<Installation> {
    let ranges = Ranges {
        pitch: Range::new(-90.0, 90.0)?,
        bank: Range::new(-180.0, 180.0)?,
        side_force: Range::new(-4.0, 4.0)?,
        load_factor: Range::new(-10.0, 10.0)?,
        turn: Range::new(-200.0, 200.0)?,
        bearing: Range::new(0.0, 360.0)?,
        airspeed: Range::new(0.0, 400.0)?,
        mach: Range::new(0.0, 1.0)?,
        outside_temperature: Some(Range::new(-90.0, 70.0)?),
        pressure_altitude: Range::new(-2_000.0, 50_000.0)?,
        vertical_speed: Range::new(-20_000.0, 20_000.0)?,
        ground_speed: Range::new(0.0, 1_000.0)?,
        latitude: Range::new(-90.0, 90.0)?,
        longitude: Range::new(-180.0, 180.0)?,
        height_above_sea: Range::new(-1_500.0, 60_000.0)?,
        variation: Range::new(-180.0, 180.0)?,
        com: Range::new(118_000.0, 136_990.0)?,
        nav: Range::new(108_000.0, 117_950.0)?,
        volts: Range::new(0.0, 60.0)?,
        load: Range::new(-500.0, 500.0)?,
    };
    Some(Installation {
        ranges,
        coms: 2,
        navs: 2,
        transponder: true,
        dme: Some(DISTANCES),
        markers: true,
        adf: true,
        letters: true,
        audio: true,
        buses: 2,
        powerplant: powerplant()?,
        supplies: SUPPLIES,
        pitch_trim: false,
        servos: Some(gains()?),
        least_speed_for_track: Knots(3.0),
    })
}

/// Servo gains for a light single-engine aircraft around 100 knots. Basis: assumed; no flight has tuned them yet.
fn gains() -> Option<CheckedGains> {
    Gains {
        at_kt: 100.0,
        by_speed: [0.4, 2.5],
        roll_rate: [1.2, 12.0],
        pitch_rate: [0.8, 4.0],
        roll: [0.02, 0.012],
        pitch: [0.03, 0.04],
        most: 0.6,
        greatest_push: 0.45,
        push_limit: 1.0,
        steady_over_s: 1.5,
        trim_between: [0.06, 0.015],
        trim_per_s: 0.03,
        switch_per_s: 0.06,
    }
    .checked()
    .ok()
}

/// The unit for distances goes by the first radio to navigate by. X-Plane has one with a frequency of its own
/// too, but this deck cannot tune that. Basis: assumed.
const DISTANCES: DmeTuning = DmeTuning::Radio(1);

/// What feeds the units: either bus, but the second radio, the transponder, the unit for distances and the
/// receiver for markers hang on the first bus alone. A unit gives up below ten volts, which tells a dead bus
/// from a weak battery. Basis: assumed, from the electrical system that X-Plane gives this aircraft. No
/// flight has shown it yet.
const SUPPLIES: Supplies = Supplies {
    attitude: EITHER,
    air_data: EITHER,
    receiver: EITHER,
    engine_interface: EITHER,
    coms: [EITHER, FIRST],
    navs: [EITHER, FIRST],
    transponder: FIRST,
    dme: FIRST,
    markers: FIRST,
    adf: FIRST,
    servos: Some(ServoSupply::Autopilot),
};
const LEAST: Volts = Volts(10.0);
const EITHER: Option<Supply> = Some(Supply {
    buses: &[1, 2],
    least: LEAST,
});
const FIRST: Option<Supply> = Some(Supply {
    buses: &[1],
    least: LEAST,
});

/// The engine with its four cylinders, the two tanks and the two batteries, and the sensors that the
/// engine strip shows. The ranges are wider than the gauges. Basis: assumed.
fn powerplant() -> Option<Powerplant> {
    let hot = Range::new(-60.0, 1_200.0);
    Some(Powerplant {
        engines: 1,
        each: EngineSensors {
            speed: Range::new(0.0, 5_000.0),
            oil_pressure: Range::new(0.0, 200.0),
            oil_temperature: hot,
            fuel_flow: Range::new(0.0, 400.0),
            cylinders: 4,
            exhaust: hot,
            head: hot,
            ..EngineSensors::NONE
        },
        tanks: 2,
        fuel: Range::new(0.0, 400.0),
        batteries: 2,
        ..Powerplant::NONE
    })
}

/// Turns what X-Plane brought into a turn of the deck.
fn turn(
    heard: &avionics_xplane::Turn,
    sensors: &mut Sensors,
) -> impl FnOnce(&mut Pacer, &mut Events) -> Turn<Seen> {
    |pacer, events| {
        let (steps, clock_set) = heard.go_on(pacer, events);
        let record = heard.record.as_ref();
        let seen = record.and_then(|record| sensors.sense(record, pacer));
        let changes = heard
            .changes
            .iter()
            .copied()
            .filter_map(change_to_act)
            .collect();
        Turn {
            steps,
            clock_set,
            is_new_flight: heard.is_new_flight,
            seen: seen.map(Seen),
            changes,
        }
    }
}

fn change_to_act(change: Change) -> Option<Act> {
    match change {
        Change::Altimeter(setting) => Some(Act::SelectAltimeter(setting)),
        Change::Heading(Bearing(deg)) => (deg.is_finite() && (0.0..=360.0).contains(&deg))
            .then_some(Act::SelectHeading(deg.round() as u16)),
        Change::Altitude(Feet(ft)) => {
            let rounded = ft.round();
            (rounded.is_finite()
                && rounded >= f64::from(i32::MIN)
                && rounded <= f64::from(i32::MAX))
            .then_some(Act::SelectAltitude(rounded as i32))
        }
        Change::Course {
            nav,
            course: Bearing(deg),
        } => (deg.is_finite() && (0.0..=360.0).contains(&deg)).then_some(Act::SelectCourse {
            nav,
            degrees: deg.round() as u16,
        }),
    }
}

#[cfg(test)]
mod tests;
