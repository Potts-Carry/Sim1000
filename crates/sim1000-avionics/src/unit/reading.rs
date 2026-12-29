// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the flight display takes over from the sensors in each step.

use avionics_base::readings::{Readings, UnitKind};
use avionics_base::time::Time;

use super::FlightUnit;
use super::readout::{altitude, first, marker, true_airspeed};
use crate::dead_reckoning::Placed;
use crate::engine_strip::is_dark;
use crate::flight_plan::FlightPlan;
use crate::glideslope;
use crate::setup::{North, Setup};
use crate::temperatures::Temperatures;
use crate::transition_alert::{By, Height};
use crate::unusual_attitude;
use crate::wind_box::Flown;

impl FlightUnit {
    /// Reads them, and shows them as the crew has set it up.
    pub(super) fn read(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        plan: &FlightPlan,
        setup: &Setup,
    ) {
        let shown = &mut self.shown;
        shown.attitude = first(readings.attitude, UnitKind::Attitude, now);
        shown.is_unusual = unusual_attitude::is_unusual(&shown.attitude, shown.is_unusual);
        let air = first(readings.air, UnitKind::AirData, now);
        shown.airspeed = air.airspeed;
        shown.vertical_speed = air.vertical_speed;
        // By the setting as it was made: the one that is shown is rounded to the unit that is chosen.
        shown.altitude = altitude(air.pressure_altitude, self.altimeter.setting());
        let height = shown.altitude.valid().zip(air.pressure_altitude.valid());
        let setting = self.altimeter.setting();
        shown.settings.qfe = setup.qfe.mode(setting);
        let zero_ft = setup.qfe.zero_ft(setting);
        let height = height.map(|(altitude, pressure)| Height {
            altitude_ft: altitude.0 + f64::from(zero_ft),
            pressure_ft: pressure.0,
        });
        let by = By { setting, zero_ft };
        self.transition.step(height, by, setup.transition);
        shown.settings.is_altimeter_dark = self.transition.flashes() && is_dark(now);
        shown.outside.true_airspeed = true_airspeed(&air);
        shown.outside.temperatures = Temperatures::of(&air);
        self.selected.step(now, shown.altitude.valid());
        shown.selected_altitude = self.selected.shown(now);
        let airframe = readings.airframe.map(|told| told.read_at(now));
        let on_ground = airframe.unwrap_or_default().on_ground.known();
        let altitude = shown.altitude.valid().map(|altitude| altitude.0);
        let minimum = &mut self.references.minimum;
        let air = plan.destination_air().map(|air| (air, zero_ft));
        minimum.step(altitude, on_ground == Some(true), air);
        shown.settings.minimum = minimum.shown();
        shown.marker = marker(readings, now);
        shown.transponder = self.transponder.shown();
        self.read_directions(now, readings, plan, setup.units.north);
    }

    fn read_directions(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        plan: &FlightPlan,
        north: North,
    ) {
        let shown = &mut self.shown;
        let ground = plan.whereabouts(now, readings);
        let east = ground.either().east;
        let ground = ground.map(|ground| ground.seen_from(north));
        // The compass, the selected heading and the courses of the radios go by magnetic north themselves.
        let nose = first(readings.heading, UnitKind::Attitude, now).magnetic;
        shown.heading = north.measured(nose, east);
        shown.selected_heading = north.whole(self.heading.degrees(), east.valid());
        shown.track = ground.map(|ground| ground.track_shown());
        shown.ground_speed = ground.map(|ground| ground.ground_speed);
        let flown = ground.map(|ground| Flown {
            heading: shown.heading,
            true_airspeed: shown.outside.true_airspeed,
            track: ground.track_shown(),
            ground_speed: ground.ground_speed,
        });
        shown.outside.wind = self.wind.shown(plan.tells_wind().then_some(flown));
        shown.bearings = self.bearings.shown(now, readings, plan, north);
        let mut course = self.courses.shown(now, readings);
        let signal = self.courses.signal(now, readings);
        shown.glideslope = glideslope::beside(&course, signal, nose);
        let degrees = course.degrees;
        course.degrees = degrees.and_then(|degrees| north.whole(degrees, east.valid()));
        shown.course = Placed::Measured(course);
    }
}
