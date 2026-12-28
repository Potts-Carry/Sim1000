// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

/// [2: PFD-143, PFD-144] [2: PFD-134, PFD-137]
#[test]
fn the_scale_goes_over_to_another_phase_along_a_mile() {
    let start = LatLon::new(0.0, 0.0);
    let at = |nm: f64| start.moved(0.0, nm);
    let first = CourseScale::next(None, start, Phase::Terminal.full_nm());
    assert!((first.full_nm - 1.0).abs() < 1e-9);
    for (phase, wanted) in [
        (Phase::Enroute, [1.25, 1.75, 2.0]),
        (Phase::Terminal, [1.75, 1.25, 1.0]),
    ] {
        let before = CourseScale {
            at: start,
            full_nm: 3.0 - phase.full_nm(),
        };
        let mut scale = before;
        for (flown, wanted) in [0.25, 0.75, 5.0].into_iter().zip(wanted) {
            scale = CourseScale::next(Some(scale), at(flown), phase.full_nm());
            assert!((scale.full_nm - wanted).abs() < 1e-3, "{phase:?} {flown}");
        }
        // One that stands stays as it is.
        assert_eq!(
            CourseScale::next(Some(before), start, phase.full_nm()),
            before
        );
    }
}

/// [2: PFD-130, PFD-156]
#[test]
fn the_narrow_scale_comes_and_goes_at_once() {
    let start = LatLon::new(0.0, 0.0);
    let after = |before: Phase, phase: Phase| {
        let before = CourseScale::next(None, start, before.full_nm());
        CourseScale::next(Some(before), start, phase.full_nm()).full_nm
    };
    for narrow in [Phase::Departure, Phase::MissedApproach] {
        for (wide, full_nm) in [(Phase::Terminal, 1.0), (Phase::Enroute, 2.0)] {
            assert!((after(wide, narrow) - 0.3).abs() < 1e-9);
            assert!((after(narrow, wide) - full_nm).abs() < 1e-9);
        }
    }
}
