// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the flight display takes over from the sensors in each step.

use avionics_base::readings::{Readings, UnitKind};
use avionics_base::time::Time;

use super::FlightUnit;
use super::readout::{attitude, first, marker, nose, true_airspeed};
use crate::bearings::Stations;
use crate::dead_reckoning::Placed;
use crate::engine_strip::{Counted, is_dark};
use crate::flight_display::Heard;
use crate::flight_display::svt::{SvtInputs, SvtView};
use crate::glideslope;
use crate::navigation_source::Source;
use crate::temperatures::Temperatures;
use crate::wind_box::Flown;

impl FlightUnit {
    /// Reads them, and shows them as the crew has set it up, with what the deck has made of them.
    pub(super) fn read(&mut self, now: Time, readings: &Readings<'_>, counted: &Counted) {
        let instruments = &counted.instruments;
        self.show_told(now, instruments);
        let shown = &mut self.shown;
        shown.attitude = attitude(readings, now);
        shown.is_unusual = instruments.is_unusual;
        shown.autopilot = instruments.autopilot;
        let air = first(readings.air, UnitKind::AirData, now);
        shown.airspeed = air.airspeed;
        shown.airspeed_trend = instruments.airspeed_trend;
        shown.vertical_speed = air.vertical_speed;
        shown.altitude = instruments.altitude;
        shown.height_unit = counted.height_unit;
        shown.altimeter = instruments.setting_shown();
        let settings = &mut shown.settings;
        settings.has_other_unit = instruments.has_other_unit;
        settings.qfe = counted.setup.qfe.mode(instruments.altimeter.setting());
        settings.is_altimeter_dark = instruments.setting_flashes() && is_dark(now);
        settings.speeds = instruments.speeds;
        settings.flight_id = self.references.flight_id(instruments.flight_id);
        shown.outside.true_airspeed = true_airspeed(&air);
        shown.outside.temperatures = Temperatures::of(&air);
        shown.heard = Heard {
            facility: instruments.facility.named(),
            marker: marker(readings, now),
        };
        shown.transponder = self.transponder.shown(&counted.transponder);
        self.read_directions(now, readings, counted);
    }

    fn read_directions(&mut self, now: Time, readings: &Readings<'_>, counted: &Counted) {
        let (instruments, plan) = (&counted.instruments, &counted.plan);
        let north = counted.setup.units.north;
        let shown = &mut self.shown;
        let ground = plan.whereabouts(now, readings);
        let east = ground.either().east;
        let ground = ground.map(|ground| ground.seen_from(north));
        // The compass, the selected heading and the courses of the radios go by magnetic north themselves.
        let nose = nose(readings, now).magnetic;
        shown.heading = north.measured(nose, east);
        shown.selected_heading = north.whole(instruments.heading.degrees(), east.valid());
        shown.over_ground.track = ground.map(|ground| ground.track_shown());
        shown.over_ground.speed = ground.map(|ground| ground.ground_speed);
        let flown = ground.map(|ground| Flown {
            heading: shown.heading,
            true_airspeed: shown.outside.true_airspeed,
            track: ground.track_shown(),
            ground_speed: ground.ground_speed,
        });
        let wind = instruments.wind;
        shown.outside.wind = wind.shown(plan.tells_wind().then_some(flown));
        shown.stations = Stations {
            pointers: instruments.bearings.shown(now, readings, plan, north),
            dme: instruments.dme.shown(counted.setup.dme),
        };
        let mut course = instruments.courses.shown(now, readings);
        let signal = instruments.courses.signal(now, readings);
        shown.glideslope = glideslope::beside(&course, signal, nose);
        let degrees = course.degrees;
        course.degrees = degrees.and_then(|degrees| north.whole(degrees, east.valid()));
        shown.course = Placed::Measured(course);
        let selected_alt = shown.selected_altitude.feet.map(f64::from);
        let at = ground.either().at;
        let heading_true_deg = nose
            .valid()
            .zip(east.valid())
            .map(|(mag, var)| avionics_base::earth::wrap_360(mag.0 + var.0));
        let gps = crate::unit::told(readings.position, UnitKind::SatelliteReceiver, 1, now);
        let geo_alt_ft = gps.height_above_sea.valid().map(|alt| alt.0);
        shown.over_ground.svt = SvtView::from_inputs(SvtInputs {
            prefs: counted.setup.map.svt,
            has_pitch: shown.attitude.pitch.valid().is_some(),
            has_bank: shown.attitude.bank.valid().is_some(),
            heading_deg: shown.heading.valid().map(|h| h.0),
            lat_deg: at.map(|pos| pos.lat_deg),
            lon_deg: at.map(|pos| pos.lon_deg),
            heading_true_deg,
            track_deg: shown.over_ground.track.either().valid().map(|t| t.0),
            ground_speed_kt: shown.over_ground.speed.either().valid().map(|s| s.0),
            vertical_speed_fpm: shown.vertical_speed.valid().map(|v| v.0),
            alt_ft: shown.altitude.valid().map(|a| a.0),
            geo_alt_ft,
            is_reversion: shown.engine.is_some(),
            active_leg_magenta: course.source == Source::Satellites,
            has_active_course: course.deviation.is_some(),
            pathway_target_alt_ft: selected_alt,
            cross_track_nm: None,
            airport_cue: None,
        });
    }
}
