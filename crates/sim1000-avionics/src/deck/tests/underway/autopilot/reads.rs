// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the autopilot reads of this deck where that is more than to hand on a reading.

use avionics_afcs::inputs::{Course, Displays, Inputs};
use avionics_base::cause::FaultKind;
use avionics_base::readings::{Deflection, Dme, Heard};

use super::*;
use crate::autopilot::AutopilotKey::{Altitude, Autopilot, Navigation};
use crate::deck::Given;
use crate::deck::tests::underway::procedure_loading::on_the_line;

const MILE_DEG: f64 = 1.0 / 60.0;

fn near(is: Option<f64>, want: f64, within: f64) {
    let is = is.unwrap();
    assert!((is - want).abs() < within, "{is} is not {want}");
}

impl Aboard {
    pub(super) fn reads(&mut self) -> Inputs {
        self.reads_with(&[])
    }

    /// What it reads now, while a unit that measures distances says this as well.
    pub(super) fn reads_with(&mut self, dmes: &[Message<Dme>]) -> Inputs {
        self.says(|crew, readings| {
            let deck = &crew.flight.deck;
            let readings = Readings { dmes, ..*readings };
            let given = Given {
                now: crew.flight.now,
                readings: &readings,
                database: &*crew.database,
            };
            let mut coupled = deck.coupled.clone();
            coupled.look(given, &deck.counted, &deck.tuning, Displays::Own)
        })
    }

    fn course(&mut self) -> Course {
        self.reads().course.unwrap()
    }
}

/// The altitude to keep is that of the altimeter, by the setting that the crew sees.
///
/// [2: AFC-104] [2: AFC-089]
#[test]
fn the_altitude_is_that_of_the_altimeter() {
    for (setting, shows_ft) in [(2_992, 4_000.0), (3_042, 4_460.0), (2_942, 3_540.0)] {
        let mut aboard = Aboard::new();
        let hundredths = setting;
        let setting = AltimeterSetting::InchesOfMercury { hundredths };
        aboard.works(&[Act::SelectAltimeter(setting)]);
        aboard.presses(Altitude);
        let reference = aboard.autopilot().director.unwrap().reference;
        let Some(Reference::Altitude(keeps_ft)) = reference else {
            panic!("{reference:?}");
        };
        assert!((keeps_ft - shows_ft).abs() < 11.0, "{keeps_ft}");
        let ten = keeps_ft / 10.0;
        assert!((ten - ten.round()).abs() < 1e-9, "{keeps_ft}");
    }
}

/// The law for the airspeed reads it.
#[test]
fn the_airspeed_becomes_faster_by_what_its_trend_says() {
    let mut aboard = Aboard::new();
    for _ in 0..500 {
        aboard.airspeed_kt += 0.02;
        aboard.works(&[]);
    }
    let now = aboard.crew.flight.now;
    let worked_out = aboard.reads().worked_out.unwrap().read_at(now);
    // Fifty steps a second.
    near(worked_out.acceleration.valid().map(|by| by.0), 1.0, 0.1);
}

/// Neither its values nor its silence are taken for something that was measured.
///
/// [2: AFC-204] [2: AFC-251] [2: AFC-322 invalid]
#[test]
fn a_unit_that_has_broken_is_not_read() {
    let mut aboard = Aboard::new();
    aboard.presses(Altitude);
    aboard.presses(Autopilot);
    let now = aboard.crew.flight.now;
    let fault = Report {
        fault: Reading::told(FaultKind::Hardware),
    };
    aboard.faults = std::vec![Message::measured(now, UnitKind::AirData, 1, fault)];
    aboard.works(&[]);
    let shown = aboard.autopilot();
    assert!(!shown.is_engaged && shown.disconnected.unwrap().by_itself);
    assert_eq!(aboard.modes().unwrap().1, Vertical::Pitch);
}

/// The place is worked out for a while from the air data and the heading, and the plan still leads.
///
/// [2: MAP-225]
#[test]
fn the_plan_leads_on_from_a_place_that_is_reckoned() {
    let mut aboard = Aboard::of(Crew::with(Display::Flight, &[&two_points]));
    let flight = &mut aboard.crew.flight;
    flight.at = Some(LatLon::new(1.2, 0.0));
    flight.says.mach = Some(0.2);
    flight.activate(2);
    aboard.goes_on(TESTED);
    aboard.presses(Navigation);
    aboard.presses(Autopilot);
    let flight = &mut aboard.crew.flight;
    flight.at = None;
    (flight.says.ground_kt, flight.says.track_deg) = (None, None);
    aboard.goes_on(Duration::from_secs(20));
    assert_eq!(aboard.modes().unwrap().0, Lateral::Gps);
    assert!(aboard.autopilot().is_engaged);
    let reads = aboard.reads();
    assert!(!reads.is_place_trusted);
    let now = aboard.crew.flight.now;
    let ground = reads.ground.unwrap().read_at(now);
    near(ground.ground_speed.valid().map(|kt| kt.0), 120.0, 15.0);
}

fn off(by: f64) -> Deflection {
    Deflection {
        by: is(Some(by), -2.0, 2.0),
        is_least: false,
    }
}

/// The place of the one that belongs to an approach in the plan is known, as is the way to its runway. Another one
/// counts as five miles away.
///
/// [2: AFC-399] [2: AFC-400]
#[test]
fn a_localizer_leads_beside_its_line_by_its_angle() {
    let beam = NavSignal {
        khz: is(Some(110_300.0), 0.0, 200_000.0),
        heard: Reading::told(Heard::Localizer),
        inbound: is(Some(0.0), 0.0, 360.0),
        beam: off(0.5),
        hears_slope: Reading::told(true),
        slope: off(0.25),
        ..NavSignal::default()
    };
    let course = |mut aboard: Aboard| {
        aboard.goes_on(STEP);
        aboard.works(&[Act::Softkey(6)]);
        aboard.signals = [Some(beam); 2];
        aboard.goes_on(STEP);
        let course = aboard.course();
        near(course.needle, 0.5, 1e-9);
        // The beam lies to the right, and the aircraft to the left of it.
        let away_nm = course.station_nm.unwrap_or(5.0);
        near(
            course.beside_nm,
            -0.5 * 2.5_f64.to_radians() * away_nm,
            1e-6,
        );
        let slope = course.glide_slope.unwrap();
        assert!((slope.up - 0.25).abs() < 1e-9, "{slope:?}");
        (course.station_nm, slope.runway_nm, slope.angle_deg)
    };
    let approaching = Aboard::of(on_the_line("ILS 36"));
    let here = approaching.crew.flight.at.unwrap();
    let (station_nm, runway_nm, angle_deg) = course(approaching);
    near(station_nm, (4.02 - here.lat_deg) / MILE_DEG, 0.2);
    // Without a published vertical angle on the runway leg, runway_nm measures directly to the threshold.
    assert_eq!(angle_deg, None);
    near(runway_nm, (3.98 - here.lat_deg) / MILE_DEG, 0.02);
    let mut aboard = Aboard::new();
    aboard.crew.flight.says.nav = [Some([110_300, 108_000]); 2];
    let (station_nm, runway_nm, _) = course(aboard);
    assert_eq!((station_nm, runway_nm), (None, None));
}

/// How far the station of a radial is away is told by the database, and else by a unit that measures it.
///
/// [2: AFC-399 limit]
#[test]
fn a_radial_leads_beside_its_course_by_the_way_to_its_station() {
    let mut aboard = Aboard::new();
    aboard.crew.flight.says.nav = [Some([113_400, 108_000]); 2];
    let khz = |khz| is(Some(khz), 0.0, 200_000.0);
    let signal = NavSignal {
        khz: khz(113_400.0),
        heard: Reading::told(Heard::Vor),
        radial: is(Some(175.0), 0.0, 360.0),
        ..NavSignal::default()
    };
    aboard.signals = [Some(signal); 2];
    aboard.works(&[Act::Softkey(6)]);
    aboard.goes_on(STEP);
    let sine = 5.0_f64.to_radians().sin();
    let course = aboard.course();
    assert_eq!((course.station_nm, course.course_deg), (None, 360.0));
    // South of the station and a little to the east, on the way north: to the right of the course.
    near(course.beside_nm, sine * 10.0, 1e-6);
    let now = aboard.crew.flight.now;
    let dme = |its, nm, is_on| {
        let body = Dme {
            khz: khz(its),
            is_on: Reading::told(is_on),
            is_heard: Reading::told(true),
            distance: is(Some(nm), 0.0, 300.0),
            ..Dme::default()
        };
        Message::measured(now, UnitKind::Dme, 1, body)
    };
    // Another station, or a unit that is switched off, says nothing of this one.
    for (told, want) in [
        (dme(115_000.0, 25.0, true), None),
        (dme(113_400.0, 25.0, false), None),
        (dme(113_400.0, 25.0, true), Some(25.0)),
    ] {
        let course = aboard.reads_with(&[told]).course.unwrap();
        assert_eq!(course.station_nm.is_some(), want.is_some());
        let away_nm = course.station_nm.unwrap_or(10.0);
        // The unit measures along the slope from 4,000 feet, which makes little at 25 miles.
        near(Some(away_nm), want.unwrap_or(10.0), 0.05);
        near(course.beside_nm, sine * away_nm, 1e-6);
    }
}

/// The station of an approach in the plan is known from the database.
#[test]
fn the_station_of_the_approach_is_as_far_as_its_place() {
    let mut aboard = Aboard::of(on_the_line("VOR 18"));
    aboard.crew.flight.says.nav = [Some([113_400, 108_000]); 2];
    let signal = NavSignal {
        khz: is(Some(113_400.0), 0.0, 200_000.0),
        heard: Reading::told(Heard::Vor),
        radial: is(Some(180.0), 0.0, 360.0),
        ..NavSignal::default()
    };
    aboard.signals = [Some(signal); 2];
    aboard.works(&[Act::Softkey(6)]);
    aboard.goes_on(STEP);
    let here = aboard.crew.flight.at.unwrap();
    let want = (4.02 - here.lat_deg) / MILE_DEG;
    near(aboard.course().station_nm, want, 0.1);
}
