// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! An approach that is not flown straight in from the leg to its final fix.

use avionics_plan::Direct;

use super::super::held::hold;
use super::*;
use crate::flight_plan::Variation;
use crate::setup::North;

const LNAV: Phase = Phase::Approach(Approach::Lnav);
const LPV: Phase = Phase::Approach(Approach::Lpv);
/// The deviation at the second dot beside the threshold, with a width and without one.
const HALF: [f64; 2] = [HALF_WIDTH_FT / FEET_PER_NM, 350.0 / FEET_PER_NM];

/// The scale narrows by a mile for each mile, and then it is that of the place.
///
/// [2: PFD-290]
#[test]
fn an_approach_that_is_joined_late_narrows_as_it_is_flown() {
    for nm in [-1.5, -1.0, -0.3] {
        let mut flown = Approaching::new(ApproachGuidance::Lnav, 5.0);
        flown.flight.says.track_deg = Some(50.0);
        flown.assert_scale(nm, Phase::Terminal, 1.0);
        flown.flight.says.track_deg = Some(40.0);
        flown.assert_scale(nm, LNAV, 1.0);
        flown.assert_scale(nm + 0.1, LNAV, 0.9);
        flown.assert_scale(nm + 0.2, LNAV, 0.8);
        // The needle has come to its place, and stays there.
        for behind_it in [1.5, 2.0, 3.0] {
            flown.assert_scale(behind_it, LNAV, two_degrees(5.0 - behind_it));
        }
    }
}

/// What the crew chooses for the scale has no part in that of an approach, and does not make it jump.
///
/// [2: PFD-290] [2: PFD-128 limit]
#[test]
fn another_choice_of_the_crew_leaves_the_scale_on_its_way() {
    let mut flown = Approaching::new(ApproachGuidance::Lnav, 5.0);
    flown.flight.says.track_deg = Some(50.0);
    flown.assert_scale(-1.0, Phase::Terminal, 1.0);
    flown.flight.says.track_deg = Some(40.0);
    flown.assert_scale(-0.9, LNAV, 0.9);
    let mut setup = *flown.flight.deck.setup();
    setup.scale = ScaleChoice::ThreeTenths;
    flown.flight.deck.take_setup(setup);
    flown.assert_scale(-0.8, LNAV, 0.8);
}

/// A leg behind the final fix that is activated by hand lies on the final course, however far the aircraft is.
///
/// [2: PFD-290] [2: PFD-266 limit]
#[test]
fn a_leg_behind_the_final_fix_that_is_activated_has_the_scale_of_its_place() {
    let mut flown = Approaching::new(ApproachGuidance::Lnav, 5.0);
    flown.assert_scale(-6.0, Phase::Terminal, 1.0);
    flown.lead_to("MISSED");
    for nm in [-6.0, -4.0, -2.0] {
        flown.assert_scale(nm, LNAV, 1.0);
    }

    let mut flown = Approaching::new(ApproachGuidance::Lnav, 5.0);
    assert_eq!(flown.scale(3.0).0, Phase::Terminal);
    flown.assert_scale(3.0, LNAV, 1.0);
    flown.assert_scale(3.4, LNAV, 0.6);
    flown.assert_scale(4.0, LNAV, two_degrees(1.0));
}

/// [2: PFD-290]
#[test]
fn flown_direct_to_its_end_an_approach_begins_two_miles_before_that() {
    let mut flown = Approaching::new(ApproachGuidance::Lnav, 5.0);
    flown.assert_scale(-3.0, Phase::Terminal, 1.0);
    let direct = PlanCommand::DirectTo {
        leg: flown.id("MISSED"),
        direct: Direct::default(),
    };
    flown.command(&direct);
    flown.assert_scale(1.0, Phase::Terminal, 1.0);
    flown.assert_scale(2.9, Phase::Terminal, 1.0);
    flown.assert_scale(3.1, LNAV, 0.8);
    flown.assert_scale(3.5, LNAV, 0.4);
    flown.assert_scale(4.0, LNAV, two_degrees(1.0));
    flown.assert_scale(5.0, LNAV, two_degrees(0.0));
}

/// It begins on any track, as there is no fix towards which it could be flown.
///
/// [2: PFD-290]
#[test]
fn without_a_final_fix_an_approach_begins_before_its_end() {
    let points = [
        ("BEGIN", -9.0, FixRole::Initial),
        ("MISSED", 5.0, FixRole::MissedApproachPoint),
    ];
    for (guidance, on, half) in [
        (ApproachGuidance::Lnav, LNAV, HALF[1]),
        (ApproachGuidance::Lpv, LPV, HALF[0]),
    ] {
        let mut flown = Approaching::over(&points, to_36(guidance), 5.0);
        flown.flight.says.track_deg = Some(120.0);
        flown.assert_scale(2.9, Phase::Terminal, 1.0);
        flown.assert_scale(3.1, on, half + (1.0 - half) * 0.95);
        flown.assert_scale(4.0, on, f64::midpoint(1.0, half));
        flown.assert_scale(5.0, on, half);
    }
}

/// Behind an end that lies before the threshold the scale narrows on to that.
///
/// [2: PFD-290]
#[test]
fn without_a_final_fix_the_scale_narrows_on_behind_its_end() {
    let points = [
        ("BEGIN", -9.0, FixRole::Initial),
        ("MISSED", 4.0, FixRole::MissedApproachPoint),
    ];
    let mut flown = Approaching::over(&points, to_36(ApproachGuidance::Lnav), 5.0);
    flown.assert_scale(1.9, Phase::Terminal, 1.0);
    flown.assert_scale(3.0, LNAV, f64::midpoint(1.0, two_degrees(1.0)));
    for nm in [4.0, 4.5, 5.0] {
        flown.assert_scale(nm, LNAV, two_degrees(5.0 - nm));
    }
}

/// The scale is as narrow at the threshold as with a final fix. The approach begins later, and so it narrows by a
/// mile for each mile first.
///
/// [2: PFD-290 limit]
#[test]
fn without_a_final_fix_the_scale_is_narrow_at_the_threshold_before_its_end() {
    let toward = |before: f64| HALF[1] + (1.0 - HALF[1]) * before / 2.0;
    for end_nm in [5.0, 5.3, 6.0] {
        let points = [
            ("BEGIN", -9.0, FixRole::Initial),
            ("MISSED", end_nm, FixRole::MissedApproachPoint),
        ];
        for point in [Ok(Some(path_to(5.0))), Ok(None)] {
            let mut flown = Approaching::over(&points, to_36(ApproachGuidance::Lnav), 5.0);
            flown.database.0 = point;
            let begins = end_nm - 2.0;
            flown.assert_scale(begins - 0.01, Phase::Terminal, 1.0);
            flown.assert_scale(begins + 0.01, LNAV, toward(6.99 - end_nm).max(0.98));
            for before in [0.1, 0.05] {
                flown.assert_scale(5.0 - before, LNAV, toward(before));
            }
            for behind_it in [0.0, 0.1, 0.9] {
                flown.assert_scale(5.0 + behind_it, LNAV, HALF[1]);
            }
        }
    }
}

/// Where the aircraft goes is not known, and where it is tells how wide the scale is.
///
/// [2: PFD-290 invalid]
#[test]
fn without_a_track_the_scale_goes_on_with_the_place() {
    let mut flown = Approaching::new(ApproachGuidance::Lnav, 5.0);
    flown.lead_to("MISSED");
    flown.assert_scale(1.0, LNAV, two_degrees(4.0));
    flown.flight.says.track_deg = None;
    for nm in [2.0, 3.0, 4.0, 5.0] {
        flown.assert_scale(nm, LNAV, two_degrees(5.0 - nm));
    }
}

/// What it could tell stays, and what it could not is asked for once in a second.
///
/// [2: PFD-290 failure] [2: PFD-155 failure]
#[test]
fn a_database_that_cannot_tell_the_last_path_is_asked_again() {
    let points = [
        ("BEGIN", -9.0, FixRole::Initial),
        ("FINAL", 0.0, FixRole::Final),
        ("MISSED", 4.5, FixRole::MissedApproachPoint),
    ];
    let mut flown = Approaching::over(&points, to_36(ApproachGuidance::Lpv), 5.0);
    let point = flown.database.0;
    flown.database.0 = Err(NavDbError::Unreadable);
    flown.wait(-3.0);
    let asked = flown.database.2.get();
    assert!((9..=11).contains(&asked), "{asked}");
    // The threshold of the runway is known from before. The end of the approach lies elsewhere.
    flown.database.1 = Err(NavDbError::Unreadable);
    flown.wait(-3.0);
    flown.lead_to("MISSED");
    flown.assert_scale(3.0, LPV, two_degrees(2.0));
    flown.database.0 = point;
    flown.wait(3.0);
    flown.assert_scale(5.0, LPV, HALF[0]);
    let asked = flown.database.2.get();
    flown.wait(5.0);
    assert_eq!(flown.database.2.get(), asked);
}

/// The missed approach point lies before the threshold, or behind it.
///
/// [2: PFD-290] [2: PFD-290 failure]
#[test]
fn the_scale_narrows_to_the_threshold_and_not_to_the_missed_approach_point() {
    for end_nm in [3.0, 5.5] {
        let points = [
            ("BEGIN", -9.0, FixRole::Initial),
            ("FINAL", 0.0, FixRole::Final),
            ("MISSED", end_nm, FixRole::MissedApproachPoint),
        ];
        let to_36 = to_36(ApproachGuidance::Lnav);
        let new = |procedure| Approaching::over(&points, procedure, 5.0);
        // The path point says where it is, whatever the runway says.
        let mut flown = new(to_36);
        flown.database.1 = Ok(behind(4.0));
        flown.assert_scale(2.9, LNAV, two_degrees(2.1));
        flown.assert_scale(5.0, LNAV, two_degrees(0.0));
        // Without one the runway does, also where the database cannot tell the point.
        let unknown = [
            NavDbError::Missing,
            NavDbError::Unreadable,
            NavDbError::NotCovered,
        ];
        for point in [Ok(None)].into_iter().chain(unknown.map(Err)) {
            let mut flown = new(to_36);
            flown.database.0 = point;
            flown.assert_scale(2.9, LNAV, two_degrees(2.1));
            flown.assert_scale(5.0, LNAV, two_degrees(0.0));
        }
        // The threshold is there once the database can be read.
        let mut flown = new(to_36);
        (flown.database.0, flown.database.1) = (Ok(None), Err(NavDbError::Unreadable));
        flown.assert_scale(2.0, LNAV, two_degrees(end_nm - 2.0));
        flown.database.1 = Ok(behind(5.0));
        flown.wait(2.0);
        flown.assert_scale(2.9, LNAV, two_degrees(2.1));
        flown.assert_scale(5.0, LNAV, two_degrees(0.0));
        // Of a runway that is not there, or is not named, nobody knows the threshold.
        for runway in [None, Some(Ident::new("09").unwrap())] {
            let mut flown = new(LoadedProcedure { runway, ..to_36 });
            flown.database.0 = Ok(None);
            flown.assert_scale(end_nm - 1.0, LNAV, two_degrees(1.0));
            flown.assert_scale(end_nm, LNAV, two_degrees(0.0));
        }
    }
}

/// The crew selects the course to the final fix, and turns it when that is behind.
///
/// [2: PFD-266]
#[test]
fn a_course_of_the_crew_does_not_end_an_approach_that_has_begun() {
    let mut flown = Approaching::new(ApproachGuidance::Lnav, 5.0);
    flown.flight.deck.set_variation(Variation(|_| Some(0.0)));
    flown.flight.says.east_deg = Some(0.0);
    flown.assert_scale(-1.0, LNAV, f64::midpoint(1.0, two_degrees(5.0)));
    hold(&mut flown.flight);
    flown.assert_scale_on_the_leg(1.0, LNAV, two_degrees(4.0));
    for clicks in [1, -3] {
        flown.flight.work(&[Act::SelectedCourse(clicks)]);
        flown.assert_scale_on_the_leg(1.0, LNAV, two_degrees(4.0));
    }
    flown.assert_scale_on_the_leg(1.99, LNAV, two_degrees(3.01));
    // So far behind the fix it is over.
    flown.assert_scale_on_the_leg(2.01, Phase::Terminal, 1.0);
}

/// Another approach takes the place of the one that is flown, and the database was not asked for it yet.
///
/// [2: PFD-266 invalid]
#[test]
fn an_approach_does_not_take_the_width_of_the_one_before() {
    let mut flown = Approaching::new(ApproachGuidance::Lpv, 5.0);
    flown.assert_scale(5.0, LPV, HALF[0]);
    let other = LoadedProcedure {
        key: avionics_base::memory::Name::new("MADE2").unwrap(),
        ..to_36(ApproachGuidance::Lpv)
    };
    let legs = [
        ProcedureLeg::to(fix("OTHER", behind(0.0).lat_deg), FixRole::Final),
        ProcedureLeg::to(
            fix("MISSED", behind(5.0).lat_deg),
            FixRole::MissedApproachPoint,
        ),
    ];
    let load = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| plan.load(other, &legs, numbers);
    flown.flight.deck.counted.plan.change(&load).unwrap();
    flown.lead_to("MISSED");
    let plan = &flown.flight.deck.counted.plan;
    let course = plan.course(flown.flight.at, None, North::Magnetic).unwrap();
    let full_nm = course.across_nm.unwrap() / -course.deviation.unwrap().right();
    assert!((full_nm - HALF[1]).abs() < 1e-3, "{full_nm}");
}
