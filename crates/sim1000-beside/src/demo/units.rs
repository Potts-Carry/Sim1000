// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the units of the aircraft of the demonstration say. All of them work.

mod radios;
mod satellites;

use std::num::NonZeroU8;
use std::time::Duration;

use avionics_base::readings::{
    AirData, Airframe, Attitude, Axis, Battery, Bus, Cylinder, Display, Dme, Engine, Heading,
    Message, NavSignal, Picture, Position, Quantity, Radio, Range, Reading, Readings, Satellite,
    Servo, State, Tank, Track, Transponder, UnitKind, Utc, Variation,
};
use avionics_base::time::Time;
use avionics_base::transponder::Squawk;
use avionics_base::tuning::{Listen, Tune};
use sim1000_cockpit::{NOMINAL_V, variation};

use self::radios::Radios;
pub(super) use self::radios::{LETTERS, STATION, STATION_KHZ};
use super::flight::Flight;

/// The air there: how far the pressure altitude is below the altitude, feet, and how warm it is outside.
const BELOW_FT: f64 = 120.0;
const OUTSIDE_C: f64 = 9.0;
const MACH: f64 = 0.18;
/// The engine at cruise: revolutions a minute, pounds per square inch and degrees of the oil, and pounds of fuel an
/// hour.
const ENGINE: [f64; 4] = [2_390.0, 62.0, 88.0, 58.0];
/// The exhaust and the head of each cylinder, degrees.
const CYLINDERS: [[f64; 2]; 4] = [
    [708.0, 176.0],
    [716.0, 182.0],
    [722.0, 188.0],
    [711.0, 179.0],
];
/// In each tank at the beginning, pounds, and as much as is always left: nobody fills them while it flies on.
const FUEL_LB: f64 = 140.0;
const LEAST_LB: f64 = 90.0;
/// Of the main and of the standby battery, volts and amperes.
const BATTERIES: [[f64; 2]; 2] = [[NOMINAL_V, 1.0], [27.4, 0.2]];

/// The units of the aircraft.
#[derive(Debug)]
pub(super) struct Units {
    /// The time since the beginning of 1970 at which the flight began.
    begun: Duration,
    radios: Radios,
}

/// What they said at one moment.
#[derive(Debug)]
pub(crate) struct Said {
    attitude: [Message<Attitude>; 1],
    heading: [Message<Heading>; 1],
    air: [Message<AirData>; 1],
    position: [Message<Position>; 1],
    track: [Message<Track>; 1],
    variation: Option<Message<Variation>>,
    utc: [Message<Utc>; 1],
    satellites: Vec<Message<Satellite>>,
    airframe: Message<Airframe>,
    servos: [Message<Servo>; 3],
    displays: [Message<Display>; 2],
    radios: [Message<Radio>; 4],
    signals: [Message<NavSignal>; 2],
    dmes: [Message<Dme>; 1],
    transponders: [Message<Transponder>; 1],
    buses: [Message<Bus>; 2],
    engines: [Message<Engine>; 1],
    cylinders: Vec<Message<Cylinder>>,
    tanks: Vec<Message<Tank>>,
    batteries: Vec<Message<Battery>>,
}

/// A value that was measured without doubt.
fn is<Q: Quantity>(value: f64) -> Reading<Q> {
    let range = Range::new(value - 1.0, value + 1.0);
    range.map_or(Reading::no_data(), |range| Reading::measured(value, range))
}

/// The things behind these values, numbered from one.
fn numbered<T>(values: impl IntoIterator<Item = T>) -> impl Iterator<Item = (NonZeroU8, T)> {
    let numbers = (1..=u8::MAX).filter_map(NonZeroU8::new);
    numbers.zip(values)
}

impl Units {
    pub(super) fn new(begun: Duration) -> Self {
        Self {
            begun,
            radios: Radios::new(),
        }
    }

    pub(super) fn tune(&mut self, tune: &Tune) {
        self.radios.tune(tune);
    }

    pub(super) fn listen(&mut self, listen: &Listen) {
        self.radios.listen(listen);
    }

    /// The transponder does what is asked, `now` that the flight has lasted so long.
    pub(super) fn squawk(&mut self, squawk: &Squawk, now: Duration) {
        self.radios.squawk(squawk, now);
    }

    /// What they say of the `flight`, measured at this moment.
    pub(super) fn say(&self, flight: &Flight, at: Time) -> Said {
        let gps = UnitKind::SatelliteReceiver;
        let north = variation().0(flight.place);
        let east = north.unwrap_or_default();
        let utc = self.begun.saturating_add(flight.clock());
        let supply = |number| {
            let display = Display {
                picture: Reading::told(Picture::Shown),
                supply: is(NOMINAL_V),
            };
            Message::measured(at, UnitKind::Display, number, display)
        };
        let bus = |number| {
            let bus = Bus {
                volts: is(NOMINAL_V),
                load: is(12.0),
            };
            Message::measured(at, UnitKind::Bus, number, bus)
        };
        let magnetic = |deg: f64| (deg - east).rem_euclid(360.0);
        Said {
            attitude: [Message::measured(
                at,
                UnitKind::Attitude,
                1,
                attitude(flight),
            )],
            heading: [Message::measured(
                at,
                UnitKind::Attitude,
                1,
                Heading {
                    magnetic: is(magnetic(flight.heading_deg)),
                    magnetometer: State::Valid,
                },
            )],
            air: [Message::measured(at, UnitKind::AirData, 1, air(flight))],
            position: [Message::measured(at, gps, 1, position(flight))],
            track: [Message::measured(
                at,
                gps,
                1,
                Track {
                    true_track: is(flight.track_deg),
                    ground_speed: is(flight.ground_speed_kt),
                },
            )],
            variation: north.map(|east| {
                let variation = Variation { east: is(east) };
                Message::measured(at, gps, 1, variation)
            }),
            utc: [Message::measured(at, gps, 1, Utc::of(utc.as_secs_f64()))],
            satellites: satellites::say(at),
            airframe: Message::measured(at, UnitKind::Airframe, 1, airframe()),
            servos: [Axis::Roll, Axis::Pitch, Axis::PitchTrim].map(|axis| servo(axis, at)),
            displays: [supply(1), supply(2)],
            radios: self.radios.say(at),
            signals: self.radios.signals(flight.place, at),
            dmes: [self.radios.distance(flight.place, at)],
            transponders: [self.radios.answers(flight.clock(), at)],
            buses: [bus(1), bus(2)],
            engines: [Message::measured(
                at,
                UnitKind::EngineInterface,
                1,
                engine(),
            )],
            cylinders: cylinders(at),
            tanks: tanks(flight, at),
            batteries: batteries(at),
        }
    }
}

fn attitude(flight: &Flight) -> Attitude {
    Attitude {
        pitch: is(flight.pitch_deg()),
        bank: is(flight.bank_deg()),
        side_force: is(0.0),
        load_factor: is(1.0 / flight.bank_deg().to_radians().cos()),
        turn: is(flight.turn),
    }
}

fn air(flight: &Flight) -> AirData {
    AirData {
        airspeed: is(flight.airspeed_kt()),
        mach: is(MACH),
        pressure_altitude: is(flight.altitude_ft - BELOW_FT),
        vertical_speed: is(flight.climb_ft_min),
        outside_temperature: is(OUTSIDE_C),
    }
}

fn position(flight: &Flight) -> Position {
    Position {
        latitude: is(flight.place.lat_deg),
        longitude: is(flight.place.lon_deg),
        height_above_sea: is(flight.altitude_ft),
        vertical_speed: is(flight.climb_ft_min),
        accuracy: is(12.0),
        height_accuracy: is(20.0),
        is_corrected: Reading::told(true),
        is_vouched_for: Reading::told(true),
    }
}

fn airframe() -> Airframe {
    Airframe {
        on_ground: Reading::told(false),
        gear_down: Reading::told(true),
        flaps: is(0.0),
        ..Airframe::default()
    }
}

/// Each has power and holds hardly anything: the aircraft is always in trim.
fn servo(axis: Axis, at: Time) -> Message<Servo> {
    let servo = Servo {
        is_ready: Reading::told(true),
        effort: is(0.05),
    };
    Message::measured(at, UnitKind::Servo(axis), 1, servo)
}

fn engine() -> Engine {
    let [speed, pressure, temperature, flow] = ENGINE;
    Engine {
        speed: is(speed),
        oil_pressure: is(pressure),
        oil_temperature: is(temperature),
        fuel_flow: is(flow),
        ..Engine::of(NonZeroU8::MIN)
    }
}

fn cylinders(at: Time) -> Vec<Message<Cylinder>> {
    let all = numbered(CYLINDERS).map(|(number, [exhaust, head])| {
        let cylinder = Cylinder {
            exhaust: is(exhaust),
            head: is(head),
            ..Cylinder::of(NonZeroU8::MIN, number)
        };
        Message::measured(at, UnitKind::EngineInterface, 1, cylinder)
    });
    all.collect()
}

/// Both tanks feed the engine.
fn tanks(flight: &Flight, at: Time) -> Vec<Message<Tank>> {
    let [.., flow] = ENGINE;
    let used = flow * flight.clock().as_secs_f64() / 3_600.0;
    let left = (FUEL_LB - used / 2.0).max(LEAST_LB);
    let all = numbered([left; 2]).map(|(number, pounds)| {
        let tank = Tank {
            fuel: is(pounds),
            ..Tank::of(number)
        };
        Message::measured(at, UnitKind::EngineInterface, 1, tank)
    });
    all.collect()
}

fn batteries(at: Time) -> Vec<Message<Battery>> {
    let all = numbered(BATTERIES).map(|(number, [volts, current])| {
        let battery = Battery {
            volts: is(volts),
            current: is(current),
            ..Battery::of(number)
        };
        Message::measured(at, UnitKind::EngineInterface, 1, battery)
    });
    all.collect()
}

impl Said {
    pub(super) fn readings(&self) -> Readings<'_> {
        Readings {
            attitude: &self.attitude,
            heading: &self.heading,
            air: &self.air,
            position: &self.position,
            track: &self.track,
            variation: self.variation,
            utc: &self.utc,
            satellites: &self.satellites,
            airframe: Some(self.airframe),
            servos: &self.servos,
            displays: &self.displays,
            radios: &self.radios,
            signals: &self.signals,
            dmes: &self.dmes,
            transponders: &self.transponders,
            buses: &self.buses,
            engines: &self.engines,
            cylinders: &self.cylinders,
            tanks: &self.tanks,
            batteries: &self.batteries,
            ..Readings::NONE
        }
    }
}
