// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! An aircraft whose units say everything that the log has room for, no two of them the same.

use avionics_base::readings::{
    Celsius, Deflection, Display as Supply, Heard, NavSignal, Pounds, Radio, Tank, Volts,
};

use super::super::says::DAY;
use super::*;

/// A value in the middle of its range.
fn like<Q: Quantity>(value: f64) -> Reading<Q> {
    Reading::measured(value, Range::new(value - 1.0, value + 1.0).unwrap())
}

/// What the units say, as far as the tests change it.
pub(super) struct Told {
    pub(super) at: Option<LatLon>,
    pub(super) is_corrected: bool,
    pub(super) utc: Utc,
    /// How far the beams of the localizer and of the glideslope lie to the right and above, and whether the receiver
    /// measures no further.
    pub(super) beams: ([f64; 2], bool),
    /// Whether the receiver hears a glideslope beside the localizer.
    pub(super) hears_slope: bool,
}

/// 1:02:03 in universal time, on the last day of June 2021.
pub(super) fn day() -> Utc {
    Utc::of(DAY.begins_s().unwrap() + 3_723.0)
}

impl Told {
    pub(super) fn new() -> Self {
        Self {
            at: Some(LatLon::new(0.25, -0.012_345)),
            is_corrected: true,
            utc: day(),
            beams: ([0.25, -0.5], false),
            hears_slope: true,
        }
    }

    fn position(&self) -> Position {
        Position {
            latitude: is(self.at.map(|at| at.lat_deg), -90.0, 90.0),
            longitude: is(self.at.map(|at| at.lon_deg), -180.0, 180.0),
            height_above_sea: like(4_512.34),
            vertical_speed: like(-312.0),
            is_corrected: Reading::told(self.is_corrected),
            ..Position::default()
        }
    }

    fn signal(&self) -> NavSignal {
        let ([right, above], is_least) = self.beams;
        let beam = |by| Deflection {
            by: like(by),
            is_least,
        };
        NavSignal {
            khz: like(110_300.0),
            heard: Reading::told(Heard::Localizer),
            inbound: like(270.0),
            beam: beam(right),
            hears_slope: Reading::told(self.hears_slope),
            slope: beam(above),
            ..NavSignal::default()
        }
    }

    /// Hands `work` all of it, of displays that get this power.
    pub(super) fn hand<T>(
        &self,
        now: Time,
        power: [f64; 2],
        work: impl FnOnce(&Readings<'_>) -> T,
    ) -> T {
        const RECEIVER: UnitKind = UnitKind::SatelliteReceiver;
        const SENSORS: UnitKind = UnitKind::EngineInterface;
        let [left, right] = power;
        let displays = [(1, left), (2, right)].map(|(number, volts)| {
            let supply = Reading::<Volts>::measured(volts, Range::new(0.0, 40.0).unwrap());
            let report = Supply {
                supply,
                ..Supply::default()
            };
            Message::measured(now, UnitKind::Display, number, report)
        });
        let radios = [
            (UnitKind::Com, 1, 121_500.0),
            (UnitKind::Com, 2, 133_305.0),
            (UnitKind::Nav, 1, 110_300.0),
            (UnitKind::Nav, 2, 113_950.0),
        ];
        let radios = radios.map(|(kind, number, khz)| {
            let radio = Radio {
                active: like(khz),
                standby: like(118_000.0),
                ..Radio::default()
            };
            Message::measured(now, kind, number, radio)
        });
        let tanks = [(1, 123.0), (2, 108.6)].map(|(number, pounds)| {
            let tank = Tank {
                fuel: like::<Pounds>(pounds),
                ..Tank::of(NonZeroU8::new(number).unwrap())
            };
            Message::measured(now, SENSORS, 1, tank)
        });
        let track = Track {
            true_track: like(280.0),
            ground_speed: like(110.0),
        };
        let field = FieldThere { east: like(4.5) };
        work(&Readings {
            displays: &displays,
            radios: &radios,
            tanks: &tanks,
            engines: &[Message::measured(now, SENSORS, 1, engine())],
            signals: &[Message::measured(now, UnitKind::Nav, 1, self.signal())],
            utc: &[Message::measured(now, RECEIVER, 1, self.utc)],
            position: &[Message::measured(now, RECEIVER, 1, self.position())],
            track: &[Message::measured(now, RECEIVER, 1, track)],
            heading: &[Message::measured(now, UnitKind::Attitude, 1, heading())],
            attitude: &[Message::measured(now, UnitKind::Attitude, 1, attitude())],
            air: &[Message::measured(now, UnitKind::AirData, 1, air())],
            variation: Some(Message::measured(now, RECEIVER, 1, field)),
            ..Readings::NONE
        })
    }
}

fn engine() -> Engine {
    Engine {
        fuel_flow: like(57.0),
        oil_pressure: like(61.25),
        oil_temperature: like::<Celsius>(90.0),
        ..Engine::of(NonZeroU8::MIN)
    }
}

fn heading() -> Heading {
    Heading {
        magnetic: like(271.4),
        ..Heading::default()
    }
}

fn attitude() -> Attitude {
    Attitude {
        pitch: like(2.25),
        bank: like(-3.5),
        side_force: like(0.02),
        load_factor: like(1.01),
        turn: Reading::no_data(),
    }
}

fn air() -> AirData {
    AirData {
        airspeed: like(104.2),
        mach: like(0.17),
        pressure_altitude: like(4_400.0),
        vertical_speed: like(-305.0),
        outside_temperature: like(12.5),
    }
}
