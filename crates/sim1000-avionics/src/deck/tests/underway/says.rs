// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the units of the aircraft that is flown say to the deck.

use avionics_base::readings::{Fact, Radio};

use super::*;

pub(super) fn is<T: Quantity>(value: Option<f64>, from: f64, to: f64) -> Reading<T> {
    value.map_or(Reading::no_data(), |value| {
        Reading::measured(value, Range::new(from, to).unwrap())
    })
}

fn told<T: Fact>(fact: Option<T>) -> Reading<T> {
    fact.map_or_else(Reading::no_data, Reading::told)
}

/// What the units of the aircraft say.
#[derive(Clone, Copy)]
pub(super) struct Says {
    /// Knots over the ground.
    pub(super) ground_kt: Option<f64>,
    pub(super) track_deg: Option<f64>,
    /// From magnetic north.
    pub(super) nose_deg: Option<f64>,
    pub(super) east_deg: Option<f64>,
    pub(super) mach: Option<f64>,
    pub(super) altitude_ft: Option<f64>,
    /// Feet a minute, upwards, and degrees a second, to the right.
    pub(super) climb_fpm: Option<f64>,
    pub(super) turn_deg_s: Option<f64>,
    /// Of the air outside.
    pub(super) celsius: Option<f64>,
    /// Above the sea by satellite, and whether that is corrected. None: the receiver does not tell it.
    pub(super) height_ft: Option<f64>,
    pub(super) is_corrected: Option<bool>,
    pub(super) is_vouched_for: Option<bool>,
    /// Nose up, with the wings level.
    pub(super) pitch_deg: Option<f64>,
    /// Gallons an hour.
    pub(super) fuel_flow: Option<f64>,
    /// Seconds since midnight, of a day in 2021.
    pub(super) utc_s: Option<f64>,
    /// None: nothing on board tells it.
    pub(super) on_ground: Option<bool>,
    /// The active and the standby frequency of each radio to navigate by, in kilohertz.
    pub(super) nav: [Option<[u32; 2]>; 2],
}

pub(super) const DAY: Date = Date {
    year: 2021,
    month: 6,
    day: 30,
};

pub(super) const FLIES: Says = Says {
    ground_kt: Some(120.0),
    track_deg: Some(0.0),
    nose_deg: None,
    east_deg: None,
    mach: None,
    altitude_ft: None,
    climb_fpm: None,
    turn_deg_s: None,
    celsius: Some(15.0),
    height_ft: None,
    is_corrected: None,
    is_vouched_for: None,
    pitch_deg: None,
    fuel_flow: None,
    utc_s: None,
    on_ground: None,
    nav: [None; 2],
};

impl Says {
    pub(super) fn air(&self) -> AirData {
        AirData {
            mach: is(self.mach, 0.0, 1.0),
            pressure_altitude: is(self.altitude_ft, -1_000.0, 50_000.0),
            vertical_speed: is(self.climb_fpm, -10_000.0, 10_000.0),
            outside_temperature: is(self.celsius, -80.0, 80.0),
            ..AirData::default()
        }
    }

    /// Hands `work` the readings of these units on an aircraft that is `at` this place.
    pub(super) fn hand<T>(
        &self,
        at: Option<LatLon>,
        now: Time,
        work: impl FnOnce(&Readings<'_>) -> T,
    ) -> T {
        const RECEIVER: UnitKind = UnitKind::SatelliteReceiver;
        let position = Position {
            latitude: is(at.map(|at| at.lat_deg), -90.0, 90.0),
            longitude: is(at.map(|at| at.lon_deg), -180.0, 180.0),
            height_above_sea: is(self.height_ft, -2_000.0, 60_000.0),
            is_corrected: told(self.is_corrected),
            is_vouched_for: told(self.is_vouched_for),
            ..Position::default()
        };
        let track = Track {
            true_track: is(self.track_deg, 0.0, 360.0),
            ground_speed: is(self.ground_kt, 0.0, 900.0),
        };
        let heading = Heading {
            magnetic: is(self.nose_deg, 0.0, 360.0),
            ..Heading::default()
        };
        let attitude = Attitude {
            pitch: is(self.pitch_deg, -90.0, 90.0),
            bank: is(self.pitch_deg.map(|_| 0.0), -180.0, 180.0),
            turn: is(self.turn_deg_s, -20.0, 20.0),
            ..Attitude::default()
        };
        let air = self.air();
        let field = FieldThere {
            east: is(self.east_deg, -180.0, 180.0),
        };
        let engine = self.fuel_flow.map(|gallons| {
            let engine = Engine {
                fuel_flow: is(Some(gallons * 6.0), 0.0, 1_000.0),
                ..Engine::of(NonZeroU8::MIN)
            };
            Message::measured(now, UnitKind::EngineInterface, 1, engine)
        });
        let airframe = self.on_ground.map(|on_ground| {
            let airframe = Airframe {
                on_ground: Reading::told(on_ground),
                ..Airframe::default()
            };
            Message::measured(now, UnitKind::Airframe, 1, airframe)
        });
        let khz = |khz: u32| is(Some(f64::from(khz)), 0.0, 200_000.0);
        let radio = |fields: Option<[u32; 2]>| {
            fields.map_or_else(Radio::default, |[active, standby]| Radio {
                active: khz(active),
                standby: khz(standby),
                ..Radio::default()
            })
        };
        let [first, second] = self.nav.map(radio);
        let radios = [(1, first), (2, second)]
            .map(|(number, radio)| Message::measured(now, UnitKind::Nav, number, radio));
        let utc = self.utc_s.zip(DAY.begins_s());
        let utc = utc.map(|(time, day)| Message::measured(now, RECEIVER, 1, Utc::of(day + time)));
        work(&Readings {
            engines: engine.as_slice(),
            airframe,
            utc: utc.as_slice(),
            position: &[Message::measured(now, RECEIVER, 1, position)],
            track: &[Message::measured(now, RECEIVER, 1, track)],
            heading: &[Message::measured(now, UnitKind::Attitude, 1, heading)],
            attitude: &[Message::measured(now, UnitKind::Attitude, 1, attitude)],
            air: &[Message::measured(now, UnitKind::AirData, 1, air)],
            variation: Some(Message::measured(now, RECEIVER, 1, field)),
            radios: &radios,
            ..Readings::NONE
        })
    }
}
