// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! On which legs of an approach its level can be lost.

use super::*;

/// Without a final fix all of the leg to the missed approach point is behind it.
///
/// [2: PRC-122 limit]
#[test]
fn an_approach_without_a_final_fix_is_on_its_last_leg() {
    let points = [
        ("FIRST", -14.0, FixRole::Initial),
        ("BEGIN", -9.0, FixRole::Enroute),
        ("MISSED", LENGTH_NM, FixRole::MissedApproachPoint),
    ];
    for (guidance, level, says) in [
        (ApproachGuidance::Lpv, Approach::Lnav, None),
        (ApproachGuidance::Lp, Approach::Lp, Some(Loss::Abort)),
    ] {
        let mut flown = Approaching::over(&points, to_36(guidance), LENGTH_NM);
        flown.flight.says.is_corrected = Some(false);
        flown.lead_to("BEGIN");
        flown.lasts_at(Some(behind(-10.0)), 4.0);
        let course = flown.step(Some(behind(-10.0)));
        let is_whole = !course.is_doubtful && course.deviation.is_some();
        assert!(is_whole && flown.told_loss().is_none(), "{course:?}");
        flown.lead_to("MISSED");
        flown.lasts_at(Some(behind(3.5)), 4.0);
        let sees = flown.sees();
        assert_eq!((sees.level, sees.says), (level, says));
    }
}

/// Neither before the leg to the final fix nor on the missed approach there is anything to say.
///
/// [2: PRC-122 invalid]
#[test]
fn only_the_final_segment_loses_its_level() {
    let points = [
        ("FIRST", -14.0, FixRole::Initial),
        ("BEGIN", -9.0, FixRole::Enroute),
        ("FINAL", 0.0, FixRole::Final),
        ("MISSED", LENGTH_NM, FixRole::MissedApproachPoint),
        ("AWAY", LENGTH_NM + 9.0, FixRole::Missed),
    ];
    for (leg, nm) in [("BEGIN", -10.0), ("AWAY", LENGTH_NM + 1.0)] {
        // This one would have to be given up behind the final fix.
        let mut flown = Approaching::over(&points, to_36(ApproachGuidance::Lp), LENGTH_NM);
        flown.lead_to(leg);
        flown.flight.says.is_corrected = Some(false);
        flown.lasts_at(Some(behind(nm)), 5.0);
        let course = flown.step(Some(behind(nm)));
        assert!(!course.is_doubtful && course.deviation.is_some(), "{leg}");
        assert_eq!(flown.told_loss(), None, "{leg}");
    }
}
