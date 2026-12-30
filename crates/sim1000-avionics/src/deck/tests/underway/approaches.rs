// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The final course of an approach that satellites guide, with its name and its scale.

mod glidepath;
mod joined;
mod low;
mod service;

use std::cell::Cell;

use avionics_base::earth::FEET_PER_NM;
use avionics_base::navdata::{
    Airport, ApproachGuidance, FinalStation, NavDb, NavDbError, PathPoint, Runway, RunwayEnd,
    RunwayLights, RunwaySurface, Site, Usage,
};
use avionics_plan::{LegId, LoadedProcedure};

use super::direct_to::Crew;
use super::*;
use crate::flight_plan::{Approach, Phase};
use crate::navigation_source::Course;
use crate::setup::ScaleChoice;

pub(super) use glidepath::from_a_final_fix;

/// The final fix is so far north, and the line leads to the north.
const FIX_DEG: f64 = 3.8;
/// The way beside the line where the scale is read, nautical miles.
const BESIDE_NM: f64 = 0.1;
/// From the threshold to the far end of the line of a course with a width, nautical miles.
const LINE_NM: f64 = 1.5;
const HALF_WIDTH_FT: f64 = 320.0;

const WITHOUT_WIDTH: [(ApproachGuidance, Approach); 3] = [
    (ApproachGuidance::Lnav, Approach::Lnav),
    (ApproachGuidance::LnavPlusV, Approach::LnavPlusV),
    (ApproachGuidance::Visual, Approach::Visual),
];
const WITH_WIDTH: [(ApproachGuidance, Approach); 4] = [
    (ApproachGuidance::LnavVnav, Approach::LnavVnav),
    (ApproachGuidance::Lpv, Approach::Lpv),
    (ApproachGuidance::LpPlusV, Approach::LpPlusV),
    (ApproachGuidance::Lp, Approach::Lp),
];

/// The approaches of the airport.
const NAMES: [&str; 2] = ["MADE1", "MADE2"];

/// A database that has the path point of the approach and the threshold of its runway, or cannot be read. It counts
/// how often it is asked for the point.
struct Points(
    Result<Option<PathPoint>, NavDbError>,
    Result<LatLon, NavDbError>,
    Cell<usize>,
    /// How high above the sea the threshold is, feet.
    f64,
);

impl NavDb for Points {
    fn path_point(&self, ident: &str, key: &str) -> Result<Option<PathPoint>, NavDbError> {
        assert!(ident == "BBBB" && NAMES.contains(&key), "{key} at {ident}");
        self.2.set(self.2.get().wrapping_add(1));
        self.0
    }

    fn final_station(&self, ident: &str, key: &str) -> Result<Option<FinalStation>, NavDbError> {
        assert!(ident == "BBBB" && NAMES.contains(&key), "{key} at {ident}");
        Ok(None)
    }

    fn airport(&self, ident: &str, take: &mut dyn FnMut(&Airport<'_>)) -> Result<bool, NavDbError> {
        assert_eq!(ident, "BBBB");
        let there = self.1?;
        let ends = [("18", there.moved(0.0, 1.0)), ("36", there)].map(|(ident, threshold)| {
            let course_deg = if ident == "36" { 0.0 } else { 180.0 };
            RunwayEnd {
                ident,
                threshold,
                course_deg,
                elevation_ft: self.3,
                displaced_ft: 0.0,
                traffic: None,
            }
        });
        take(&Airport {
            point: fix("BBBB", there.lat_deg),
            city: "",
            usage: Usage::Public,
            site: Site::Land,
            fuel: None,
            fuels: &[],
            runways: &[Runway {
                length_ft: 6_000.0,
                width_ft: 100.0,
                surface: RunwaySurface::Unknown,
                lights: RunwayLights::Unknown,
                ends,
            }],
            frequencies: &[],
            time_zone: None,
        });
        Ok(true)
    }
}

/// So many nautical miles behind the final fix, on the line.
fn behind(nm: f64) -> LatLon {
    LatLon::new(FIX_DEG, 0.0).moved(0.0, nm)
}

struct Approaching {
    flight: Flight,
    database: Points,
}

/// The threshold is so far behind the final fix.
fn path_to(length_nm: f64) -> PathPoint {
    PathPoint {
        threshold: behind(length_nm),
        elevation_ft: 0.0,
        beyond: behind(length_nm + LINE_NM),
        crossing_ft: 50.0,
        angle_deg: Some(3.0),
        half_width_ft: HALF_WIDTH_FT,
    }
}

/// An approach to the runway of the database.
fn to_36(guidance: ApproachGuidance) -> LoadedProcedure {
    LoadedProcedure {
        guidance,
        runway: Some(Ident::new("36").unwrap()),
        ..made(ProcedureKind::Approach, "BBBB")
    }
}

impl Approaching {
    /// On the way to the final fix, from which it is so far to the threshold.
    fn new(guidance: ApproachGuidance, length_nm: f64) -> Self {
        let points = [
            ("BEGIN", -9.0, FixRole::Initial),
            ("FINAL", 0.0, FixRole::Final),
            ("MISSED", length_nm, FixRole::MissedApproachPoint),
        ];
        Self::over(&points, to_36(guidance), length_nm)
    }

    /// On the way to the second of these points, which lie so far behind the final fix.
    fn over(
        points: &[(&str, f64, FixRole)],
        procedure: LoadedProcedure,
        threshold_nm: f64,
    ) -> Self {
        let legs = points.iter();
        let legs: Vec<_> = legs
            .map(|(ident, nm, role)| ProcedureLeg::to(fix(ident, behind(*nm).lat_deg), *role))
            .collect();
        Self::along(&legs, procedure, threshold_nm)
    }

    /// On the way to the end of the second of these legs.
    fn along(legs: &[ProcedureLeg], procedure: LoadedProcedure, threshold_nm: f64) -> Self {
        let approach =
            |plan: &mut Plan<LEGS>, numbers: &mut Numbers| plan.load(procedure, legs, numbers);
        let threshold = behind(threshold_nm);
        let mut approaching = Self {
            flight: Flight::new(&[&two_points, &approach]),
            database: Points(
                Ok(Some(path_to(threshold_nm))),
                Ok(threshold),
                Cell::default(),
                0.0,
            ),
        };
        let second = legs[1].point.as_ref().unwrap();
        approaching.lead_to(&second.ident);
        approaching
    }

    fn id(&self, ident: &str) -> LegId {
        let mut legs = self.flight.deck.navigation().plan().legs().iter();
        let leg = legs.find(|leg| leg.point().is_some_and(|point| *point.ident == *ident));
        leg.unwrap().id()
    }

    fn command(&mut self, command: &PlanCommand) {
        let here = Here { at: self.flight.at };
        let plan = &mut self.flight.deck.counted.plan;
        plan.carry_out(command, here).unwrap();
    }

    fn lead_to(&mut self, ident: &str) {
        self.command(&PlanCommand::Activate(self.id(ident)));
    }

    fn step(&mut self, at: Option<LatLon>) -> Course {
        let flight = &mut self.flight;
        (flight.at, flight.now) = (at, flight.now.after(STEP));
        let (now, deck, last) = (flight.now, &mut flight.deck, flight.events.last());
        flight.says.hand(at, now, |readings| {
            let handed = HandedOver::new(last, readings);
            deck.step(now, handed, &[], &self.database).unwrap();
        });
        let course = flight.deck.flight_display().unwrap().unit.shown().course;
        course.either()
    }

    /// Ten seconds go by with the aircraft on the line, so far behind the final fix.
    fn wait(&mut self, nm: f64) {
        let end = self.flight.now.after(Duration::from_secs(10));
        while self.flight.now < end {
            self.step(Some(behind(nm)));
        }
    }

    /// The phase and the deviation at the second dot, beside the line so far behind the final fix.
    fn scale(&mut self, nm: f64) -> (Phase, f64) {
        let course = self.step(Some(behind(nm).moved(90.0, BESIDE_NM)));
        let deviation = -course.deviation.unwrap().right();
        (course.phase.unwrap(), course.across_nm.unwrap() / deviation)
    }

    /// Behind the final fix the leg from there is flown.
    fn assert_scale(&mut self, nm: f64, phase: Phase, full_nm: f64) {
        if nm > 0.0 && self.flight.goal() == "FINAL" {
            self.lead_to("MISSED");
        }
        self.assert_scale_on_the_leg(nm, phase, full_nm);
    }

    fn assert_scale_on_the_leg(&mut self, nm: f64, phase: Phase, full_nm: f64) {
        let (is_in, is) = self.scale(nm);
        assert_eq!(is_in, phase, "{nm}");
        assert!((is - full_nm).abs() < 1e-3, "{nm}: {is}, not {full_nm}");
    }
}

/// So wide in feet beside the threshold, and wider by two degrees before it.
fn two_degrees(before_nm: f64) -> f64 {
    350.0 / FEET_PER_NM + before_nm * 2.0_f64.to_radians().tan()
}

/// The approach begins two miles before the final fix. Five miles out the angle is the narrower one, and eight
/// miles out three tenths of a mile are.
///
/// [2: PFD-139] [2: PFD-146] [2: PFD-147] [2: PFD-148] [2: PFD-154] [2: PFD-266]
#[test]
fn an_approach_without_a_width_narrows_to_350_feet() {
    for (guidance, level) in WITHOUT_WIDTH {
        for (length_nm, at_fix) in [(5.0, two_degrees(5.0)), (8.0, 0.3)] {
            let mut flown = Approaching::new(guidance, length_nm);
            let on = Phase::Approach(level);
            flown.assert_scale(-2.5, Phase::Terminal, 1.0);
            flown.assert_scale(-1.99, on, at_fix + (1.0 - at_fix) * 0.995);
            flown.assert_scale(-1.0, on, f64::midpoint(1.0, at_fix));
            flown.assert_scale(-0.001, on, at_fix);
            flown.assert_scale(0.5, on, at_fix.min(two_degrees(length_nm - 0.5)));
            flown.assert_scale(length_nm - 3.0, on, two_degrees(3.0));
            for behind_it in [0.0, 1.0] {
                flown.assert_scale(length_nm + behind_it, on, two_degrees(0.0));
            }
        }
    }
}

/// The angle opens from a thousand feet behind the line, and is not cut off at three tenths of a mile. Behind the
/// line the scale is that of a missed approach.
///
/// [2: PFD-139] [2: PFD-149] [2: PFD-150] [2: PFD-151] [2: PFD-152] [2: PFD-155] [2: PFD-266]
#[test]
fn an_approach_with_a_width_narrows_to_that() {
    let half = HALF_WIDTH_FT / FEET_PER_NM;
    let apex = LINE_NM + 1_000.0 / FEET_PER_NM;
    let opened = |before: f64| half * (before + apex) / apex;
    for (guidance, level) in WITH_WIDTH {
        for length_nm in [5.0, 9.0] {
            let mut flown = Approaching::new(guidance, length_nm);
            let on = Phase::Approach(level);
            let at_fix = opened(length_nm);
            assert_eq!(at_fix > 0.3, length_nm > 5.0);
            flown.assert_scale(-2.5, Phase::Terminal, 1.0);
            flown.assert_scale(-1.0, on, f64::midpoint(1.0, at_fix));
            flown.assert_scale(-0.001, on, at_fix);
            flown.assert_scale(length_nm - 3.0, on, opened(3.0));
            flown.assert_scale(length_nm, on, half);
            flown.assert_scale(length_nm + LINE_NM - 0.01, on, half);
            flown.assert_scale(length_nm + LINE_NM + 0.01, on, 0.3);
        }
    }
}

/// The angle of a short line would be wider than the scale near an airport.
///
/// [2: PFD-266 limit]
#[test]
fn the_angle_opens_to_one_mile_at_most() {
    let mut flown = Approaching::new(ApproachGuidance::Lpv, 9.0);
    let short = |point: PathPoint| PathPoint {
        beyond: point.threshold,
        ..point
    };
    flown.database.0 = flown.database.0.map(|point| point.map(short));
    let on = Phase::Approach(Approach::Lpv);
    for nm in [-1.0, -0.001, 5.0] {
        flown.assert_scale(nm, on, 1.0);
    }
}

/// The name is that of the approach. Once the database can be read its width counts.
///
/// [2: PFD-155 failure] [2: PFD-155 invalid] [2: PFD-266 failure]
#[test]
fn without_its_path_point_an_approach_has_the_scale_of_one_without_a_width() {
    let on = Phase::Approach(Approach::Lpv);
    let mut flown = Approaching::new(ApproachGuidance::Lpv, 5.0);
    let known = flown.database.0;
    flown.database.0 = Err(NavDbError::Unreadable);
    flown.assert_scale(-1.0, on, f64::midpoint(1.0, two_degrees(5.0).min(0.3)));
    flown.assert_scale(4.0, on, two_degrees(1.0));
    flown.database.0 = known;
    flown.wait(4.0);
    flown.assert_scale(5.0, on, HALF_WIDTH_FT / FEET_PER_NM);
    // It has been read, and is not asked for again.
    flown.database.0 = Err(NavDbError::Unreadable);
    flown.assert_scale(5.0, on, HALF_WIDTH_FT / FEET_PER_NM);

    let without_width = known.unwrap().map(|point| PathPoint {
        half_width_ft: 0.0,
        ..point
    });
    for point in [None, without_width] {
        let mut flown = Approaching::new(ApproachGuidance::Lpv, 5.0);
        flown.database.0 = Ok(point);
        flown.assert_scale(4.0, on, two_degrees(1.0));
    }
}

/// [2: PFD-128 limit]
#[test]
fn a_scale_that_the_crew_has_chosen_has_no_part_in_an_approach() {
    let mut flown = Approaching::new(ApproachGuidance::Lnav, 5.0);
    let mut setup = *flown.flight.deck.setup();
    setup.scale = ScaleChoice::ThreeTenths;
    flown.flight.deck.take_setup(setup);
    flown.assert_scale(-2.5, Phase::Terminal, 0.3);
    let on = Phase::Approach(Approach::Lnav);
    let at_fix = two_degrees(5.0);
    flown.assert_scale(-1.0, on, f64::midpoint(1.0, at_fix));
    assert_eq!(flown.step(flown.flight.at).chosen_nm, None);
}

/// [2: PFD-266 invalid]
#[test]
fn an_approach_by_radio_has_the_phase_around_it() {
    for guidance in [
        ApproachGuidance::Ils,
        ApproachGuidance::Localizer,
        ApproachGuidance::Vor,
        ApproachGuidance::Ndb,
    ] {
        let mut flown = Approaching::new(guidance, 5.0);
        for nm in [-1.0, 1.0, 5.0] {
            flown.assert_scale(nm, Phase::Terminal, 1.0);
        }
    }
}

/// The phase on the leg to the final fix, so far from that on this bearing to it, on this track.
fn begins(flown: &mut Approaching, bearing_deg: f64, track_deg: Option<f64>, nm: f64) -> Phase {
    flown.flight.says.track_deg = track_deg;
    let at = behind(0.0).moved(bearing_deg + 180.0, nm);
    flown.step(Some(at)).phase.unwrap()
}

/// [2: PFD-140] [2: PFD-140 limit] [2: PFD-140 invalid] [2: PFD-139 limit] [2: PFD-266]
#[test]
fn an_approach_begins_towards_the_final_fix() {
    let on = Phase::Approach(Approach::Lnav);
    let new = || Approaching::new(ApproachGuidance::Lnav, 5.0);
    for (bearing_deg, track_deg, nm, wanted) in [
        (0.0, 0.0, 1.99, on),
        (0.0, 0.0, 2.01, Phase::Terminal),
        (44.5, 0.0, 1.5, on),
        (45.5, 0.0, 1.5, Phase::Terminal),
        (-44.5, 0.0, 1.5, on),
        (-45.5, 0.0, 1.5, Phase::Terminal),
        (0.0, 44.5, 1.5, on),
        (0.0, 45.5, 1.5, Phase::Terminal),
        (0.0, 315.5, 1.5, on),
        (0.0, 314.5, 1.5, Phase::Terminal),
    ] {
        let phase = begins(&mut new(), bearing_deg, Some(track_deg), nm);
        assert_eq!(phase, wanted, "{bearing_deg} {track_deg} {nm}");
    }
    // Where it goes is not known.
    assert_eq!(begins(&mut new(), 0.0, None, 1.0), Phase::Terminal);

    // Once begun it goes on: close beside the fix the bearing turns away, and the track can be lost.
    let mut begun = new();
    assert_eq!(begins(&mut begun, 0.0, Some(0.0), 1.0), on);
    assert_eq!(begins(&mut begun, 80.0, Some(60.0), 0.1), on);
    assert_eq!(begins(&mut begun, 0.0, None, 0.5), on);
    assert_eq!(begun.step(None).phase, Some(on));
    // A change elsewhere in the plan does not end it.
    begun.command(&PlanCommand::Remove(begun.id("ONE")));
    assert_eq!(begins(&mut begun, 80.0, Some(60.0), 0.1), on);
    // More than two miles away it is over, and has to begin again.
    let mut left = new();
    assert_eq!(begins(&mut left, 0.0, Some(0.0), 1.0), on);
    assert_eq!(begins(&mut left, 0.0, Some(180.0), 2.01), Phase::Terminal);
    assert_eq!(begins(&mut left, 80.0, Some(60.0), 0.1), Phase::Terminal);
    // On the leg to the same fix that is activated anew it has to begin again too.
    begun.lead_to("FINAL");
    let again = begins(&mut begun, 80.0, Some(60.0), 0.1);
    assert_eq!(again, Phase::Terminal);

    // Nor does it end while the database cannot be read.
    let mut begun = new();
    begun.database.0 = Err(NavDbError::Unreadable);
    assert_eq!(begins(&mut begun, 0.0, Some(0.0), 1.0), on);
    assert_eq!(begins(&mut begun, 80.0, Some(60.0), 0.1), on);
}

/// The first leg behind the point goes straight on, and the turn to the second begins before its end.
///
/// [2: PFD-141]
#[test]
fn a_missed_approach_leaves_the_narrow_scale_where_its_turn_begins() {
    let to = |ident, at: LatLon, role| {
        let mut point = fix(ident, at.lat_deg);
        point.at = at;
        ProcedureLeg::to(point, role)
    };
    let corner = behind(12.0);
    let legs = [
        to("FINAL", behind(0.0), FixRole::Final),
        to("MISSED", behind(5.0), FixRole::MissedApproachPoint),
        to("AHEAD", corner, FixRole::Missed),
        to("ASIDE", corner.moved(90.0, 6.0), FixRole::Missed),
    ];
    let approach = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.load(made(ProcedureKind::Approach, "BBBB"), &legs, numbers)
    };
    let mut flight = Flight::new(&[&two_points, &approach]);
    flight.at = Some(behind(10.0));
    let place = flight.deck.navigation().plan().legs().len() - 2;
    flight.activate(place);
    let mut went = Vec::new();
    for _ in 0..200 {
        flight.fly(STEP_NM);
        let course = flight.deck.flight_display().unwrap().unit.shown().course;
        let phase = course.measured().unwrap().phase.unwrap();
        let now = (flight.goal().to_owned(), phase);
        if went.last() != Some(&now) {
            went.push(now);
        }
    }
    let ahead = |phase| ("AHEAD".to_owned(), phase);
    let wanted = [
        ahead(Phase::MissedApproach),
        ahead(Phase::Terminal),
        ("ASIDE".to_owned(), Phase::Terminal),
    ];
    assert_eq!(went, wanted);
}
