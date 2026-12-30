// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the autopilot reads in one step, of all that this deck knows.
//!
//! Not here yet: the height above the ground and the stall warning, which nothing tells the deck, and that the unit
//! of the autopilot itself is without power.

use avionics_afcs::inputs::{
    Descent, Displays, Inputs, KnotsPerSecond, Selected, Servos, Units, WorkedOut,
};
use avionics_base::readings::{
    AirData, Axis, Message, Part, Range, Reading, Readings, Told, Track, UnitKind, Variation,
};
use avionics_base::time::Time;

use crate::deck::Given;
use crate::engine_strip::Counted;
use crate::flight_plan::reckoned::Whereabouts;
use crate::integrity::is_sure;
use crate::tuning::Tuning;
use crate::unit::{altitude, has_broken, told, true_airspeed};
use stations::Stations;

mod course;
mod plan;
pub(super) mod stations;

/// How fast the airspeed can change, knots a second. It is no limit of the aircraft. Basis: assumed.
const CHANGES: Option<Range<KnotsPerSecond>> = Range::new(-50.0, 50.0);

/// What the inputs are made of.
#[derive(Clone, Copy)]
pub(super) struct Flying<'a> {
    pub(super) given: Given<'a>,
    pub(super) counted: &'a Counted,
    pub(super) tuning: &'a Tuning,
    pub(super) stations: &'a Stations,
    pub(super) kept: Kept,
}

/// What is kept for them from step to step.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Kept {
    pub(super) displays: Displays,
    /// The turn that is left to the selected heading.
    pub(super) heading_turn_deg: f64,
    /// The number of the arc that is the active leg.
    pub(super) arc: Option<u32>,
    /// The number of the place to which the plan leads down.
    pub(super) end: u32,
    /// The source has changed to the localizer by itself, and the crew has not chosen one since.
    pub(super) has_gone_over: bool,
}

/// All messages of the first unit of this kind, unless it has reported that it has broken.
pub(super) fn all_of<'a, T: Told>(
    messages: &'a [Message<T>],
    kind: UnitKind,
    readings: &Readings<'_>,
    now: Time,
) -> impl Iterator<Item = Message<T>> + use<'a, T> {
    let works = !has_broken(readings, kind, 1, now);
    let its = messages.iter().filter(move |told| {
        let unit = told.from().unit();
        works && unit.kind == kind && unit.number == 1
    });
    its.copied()
}

/// The last of them.
fn of<T: Told>(
    messages: &[Message<T>],
    kind: UnitKind,
    readings: &Readings<'_>,
    now: Time,
) -> Option<Message<T>> {
    all_of(messages, kind, readings, now).last()
}

impl Flying<'_> {
    pub(super) fn read(&self) -> Inputs {
        let Given { now, readings, .. } = self.given;
        let instruments = &self.counted.instruments;
        let air = of(readings.air, UnitKind::AirData, readings, now);
        let servo = |axis| of(readings.servos, UnitKind::Servo(axis), readings, now);
        let position = told(readings.position, UnitKind::SatelliteReceiver, 1, now);
        let (ground, variation) = self.over_ground(air);
        Inputs {
            attitude: of(readings.attitude, UnitKind::Attitude, readings, now),
            heading: of(readings.heading, UnitKind::Attitude, readings, now),
            air,
            worked_out: air.map(|air| self.worked_out(&air)),
            ground,
            airframe: readings.airframe,
            servos: Servos {
                roll: servo(Axis::Roll),
                pitch: servo(Axis::Pitch),
                yaw: servo(Axis::Yaw),
                pitch_trim: servo(Axis::PitchTrim),
            },
            yoke: of(readings.yokes, UnitKind::Yoke, readings, now),
            above_ground: None,
            variation,
            stall: None,
            is_place_trusted: is_sure(&position),
            units: Units {
                displays: self.kept.displays,
                ..Units::default()
            },
            course: self.course(),
            plan: self.plan(),
            descent: self.descent(air),
            selected: Selected {
                altitude_ft: instruments.selected.shown(now).feet.map(f64::from),
                heading_deg: f64::from(instruments.heading.degrees()),
                heading_turn_deg: self.kept.heading_turn_deg,
            },
        }
    }

    /// The way down of the plan. The autopilot reads its end as the altimeter will show it.
    fn descent(&self, air: Option<Message<AirData>>) -> Option<Descent> {
        let said = air.map(|air| air.read_at(self.given.now));
        let pressure = said.and_then(|said| said.pressure_altitude.valid());
        let shown_ft = self.counted.shown_above_sea_ft(pressure);
        self.counted.vertical.followed(self.kept.end, shown_ft)
    }

    /// The altitude as the crew reads it, and what else is worked out of the air data. It is worked out here, and not
    /// taken from the picture, because the autopilot goes on while both displays are dark.
    fn worked_out(&self, air: &Message<AirData>) -> Message<WorkedOut> {
        let said = air.read_at(self.given.now);
        let setting = self.counted.instruments.altimeter.setting();
        // The trend is what becomes of the airspeed in six seconds.
        let trend = self.counted.instruments.airspeed_trend;
        let change = trend.map(|trend| trend.0 / 6.0).zip(CHANGES);
        let body = WorkedOut {
            altitude: altitude(said.pressure_altitude, setting),
            true_airspeed: true_airspeed(&said),
            acceleration: change.map_or_else(Reading::no_data, |(change, range)| {
                Reading::measured(change, range)
            }),
        };
        Message::worked_out(Part::AirData, air.from().unit(), air.at(), [], body)
    }

    /// The way over the ground and the magnetic variation. Where the place is only reckoned, both are worked out from
    /// the air data and that place: 02177-03b#s5-8-dead-reckoning.
    fn over_ground(
        &self,
        air: Option<Message<AirData>>,
    ) -> (Option<Message<Track>>, Option<Message<Variation>>) {
        let Given { now, readings, .. } = self.given;
        let ground = self.counted.plan.whereabouts(now, readings);
        if !ground.is_reckoned() {
            let track = of(readings.track, UnitKind::SatelliteReceiver, readings, now);
            return (track, readings.variation);
        }
        let Whereabouts {
            east,
            track: true_track,
            ground_speed,
            ..
        } = ground.either();
        let Some(air) = air else {
            return (None, None);
        };
        let (unit, at) = (air.from().unit(), air.at());
        let track = Track {
            true_track,
            ground_speed,
        };
        (
            Some(Message::worked_out(Part::AirData, unit, at, [], track)),
            Some(Message::worked_out(
                Part::FieldModel,
                unit,
                at,
                [],
                Variation { east },
            )),
        )
    }
}
