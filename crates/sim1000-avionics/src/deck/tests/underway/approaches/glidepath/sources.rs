// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Where the path comes from: the path point of the database, the last leg, or the runway.

use super::*;

/// The legs of an approach whose missed approach point is `before_nm` before the threshold. The leg there has this
/// altitude and this angle.
fn legs_to(
    before_nm: f64,
    altitude: Option<AltitudeLimit>,
    angle_deg: Option<f64>,
) -> [ProcedureLeg; 3] {
    let legs = [
        ("BEGIN", -9.0, FixRole::Initial),
        ("FINAL", 0.0, FixRole::Final),
        (
            "MISSED",
            LENGTH_NM - before_nm,
            FixRole::MissedApproachPoint,
        ),
    ];
    legs.map(|(ident, nm, role)| {
        let mut leg = ProcedureLeg::to(fix(ident, behind(nm).lat_deg), role);
        if role == FixRole::MissedApproachPoint {
            (leg.leg.altitude, leg.leg.angle_deg) = (altitude, angle_deg);
        }
        leg
    })
}

/// That approach, of which the database has this path point.
fn to_the_leg(
    guidance: ApproachGuidance,
    before_nm: f64,
    altitude: Option<AltitudeLimit>,
    angle_deg: Option<f64>,
    point: Option<PathPoint>,
) -> Approaching {
    let legs = legs_to(before_nm, altitude, angle_deg);
    let mut flown = Approaching::along(&legs, to_36(guidance), LENGTH_NM);
    flown.database.0 = Ok(point);
    flown
}

/// The path leads through the altitude at the end of the leg, which lies at the threshold or before it.
///
/// [2: PFD-303]
#[test]
fn without_a_path_point_the_last_leg_tells_the_path() {
    use AltitudeLimit::{At, AtOrAbove, Between};
    for guidance in [ApproachGuidance::LnavVnav, ApproachGuidance::LnavPlusV] {
        for before_nm in [0.0, 0.8] {
            let end_ft = path_ft(LENGTH_NM - before_nm);
            for altitude in [
                At(end_ft),
                AtOrAbove(end_ft),
                Between(end_ft, end_ft + 500.0),
            ] {
                let mut flown = to_the_leg(guidance, before_nm, Some(altitude), Some(-3.0), None);
                for nm in [-4.0, -0.5] {
                    flown.assert_full(nm, opened_ft(nm).min(492.0));
                }
                flown.lead_to("MISSED");
                flown.assert_full(2.0, opened_ft(2.0));
            }
        }
    }
}

/// [2: PFD-303 invalid]
#[test]
fn a_last_leg_without_an_altitude_or_an_angle_tells_no_path() {
    use AltitudeLimit::{At, AtOrBelow};
    for (altitude, angle_deg) in [
        (None, Some(-3.0)),
        (Some(AtOrBelow(50.0)), Some(-3.0)),
        (Some(At(50.0)), None),
        (Some(At(50.0)), Some(3.0)),
    ] {
        let mut flown = to_the_leg(ApproachGuidance::LnavVnav, 0.0, altitude, angle_deg, None);
        let seen = flown.glidepath(-0.5, 1_800.0);
        assert_eq!(seen, Some(Glidepath::Missing), "{altitude:?} {angle_deg:?}");
        flown.led_from(-11.0, "BEGIN");
        assert_eq!(flown.glidepath(-10.5, 1_800.0), None);
    }
}

/// A path point whose height is wrong would lead into the ground.
///
/// [2: PFD-304] [2: PFD-304 limit] [2: PFD-304 failure]
#[test]
fn a_path_point_and_a_last_leg_that_contradict_each_other_are_no_path() {
    let altitude = Some(AltitudeLimit::At(50.0));
    for (elevation_ft, is_one) in [
        (0.0, true),
        (99.0, true),
        (-99.0, true),
        (101.0, false),
        (-101.0, false),
        (936.0, false),
    ] {
        let point = PathPoint {
            elevation_ft,
            ..path_to(LENGTH_NM)
        };
        let guidance = ApproachGuidance::Lpv;
        let mut flown = to_the_leg(guidance, 0.0, altitude, Some(-3.0), Some(point));
        if is_one {
            // That of the path point counts.
            let lies = flown.guides(-0.5, path_ft(-0.5));
            assert!((lies.above_ft - elevation_ft).abs() < 0.5, "{lies:?}");
        } else {
            let seen = flown.glidepath(-0.5, 1_800.0);
            assert_eq!(seen, Some(Glidepath::Missing), "{elevation_ft}");
        }
        // A leg without an angle contradicts nothing.
        let mut flown = to_the_leg(guidance, 0.0, altitude, None, Some(point));
        flown.guides(-0.5, 1_800.0);
    }
}

/// Whichever tells the path, it does not pass far below the altitude at the final fix. One that is higher is met from
/// below.
///
/// [2: PFD-304] [2: PFD-304 limit]
#[test]
fn a_path_far_below_the_altitude_at_the_final_fix_is_none() {
    use AltitudeLimit::{At, AtOrBelow};
    let at_fix = path_ft(0.0);
    let end = Some(At(50.0));
    for point in [Some(path_to(LENGTH_NM)), None] {
        for (altitude, is_one) in [
            (At(at_fix), true),
            (At(at_fix + 199.0), true),
            (At(at_fix + 201.0), false),
            (At(at_fix - 1_500.0), true),
            (AtOrBelow(at_fix + 5_000.0), true),
        ] {
            let guidance = ApproachGuidance::LnavVnav;
            let mut legs = legs_to(0.0, end, Some(-3.0));
            legs[1].leg.altitude = Some(altitude);
            let mut flown = Approaching::along(&legs, to_36(guidance), LENGTH_NM);
            flown.database.0 = Ok(point);
            let seen = flown.glidepath(-0.5, 1_800.0);
            let is = matches!(seen, Some(Glidepath::Guides(_)));
            assert_eq!(is, is_one, "{altitude:?} {seen:?}");
            assert!(seen.is_some());
        }
    }
}

/// Of two that contradict each other, that of the leg counts where the altitude at the final fix bears it out.
///
/// [2: PFD-304] [2: PFD-304 invalid]
#[test]
fn the_altitude_at_the_final_fix_bears_out_the_last_leg() {
    let wrong = PathPoint {
        elevation_ft: -936.0,
        ..path_to(LENGTH_NM)
    };
    for (off_ft, is_one) in [
        (0.0, true),
        (199.0, true),
        (-199.0, true),
        (201.0, false),
        (-201.0, false),
        (-936.0, false),
    ] {
        let mut legs = legs_to(0.0, Some(AltitudeLimit::At(50.0)), Some(-3.0));
        legs[1].leg.altitude = Some(AltitudeLimit::AtOrAbove(path_ft(0.0) + off_ft));
        let mut flown = Approaching::along(&legs, to_36(ApproachGuidance::Lpv), LENGTH_NM);
        flown.database.0 = Ok(Some(wrong));
        if is_one {
            flown.assert_full(-0.5, opened_ft(-0.5));
        } else {
            let seen = flown.glidepath(-0.5, 1_800.0);
            assert_eq!(seen, Some(Glidepath::Missing), "{off_ft}");
        }
    }
}

/// It leads down at three degrees over the runway, 50 feet above its threshold.
///
/// [2: PFD-301]
#[test]
fn to_a_runway_in_sight_there_is_a_path_of_three_degrees() {
    let mut flown = Approaching::new(ApproachGuidance::Visual, LENGTH_NM);
    flown.database.0 = Ok(None);
    flown.database.3 = 520.0;
    for (nm, full_ft) in [(-6.0, 492.0), (-0.5, opened_ft(-0.5))] {
        let lies = flown.guides(nm, path_ft(nm));
        assert!((lies.above_ft - 520.0).abs() < 0.5, "{lies:?}");
        assert!((lies.above - 520.0 / full_ft).abs() < 0.01, "{lies:?}");
    }
    flown.lead_to("MISSED");
    let lies = flown.guides(4.9, 0.0);
    assert!((lies.above_ft / lies.above - 148.0).abs() < 0.5, "{lies:?}");
    assert_eq!(lies.limits, None);
    flown.led_from(-11.0, "BEGIN");
    let seen = flown.glidepath(-10.0, 3_000.0);
    assert!(matches!(seen, Some(Glidepath::Preview(_))), "{seen:?}");
}

/// [2: PFD-301 failure] [2: PFD-303 failure]
#[test]
fn a_database_that_cannot_be_read_tells_no_path() {
    for guidance in [ApproachGuidance::Visual, ApproachGuidance::Lpv] {
        let mut flown = Approaching::new(guidance, LENGTH_NM);
        flown.database.0 = Err(NavDbError::Unreadable);
        flown.database.1 = Err(NavDbError::Unreadable);
        let seen = flown.glidepath(-0.5, 1_800.0);
        assert_eq!(seen, Some(Glidepath::Missing), "{guidance:?}");
    }
}
