// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What comes and goes while something else is gone, and what comes back before the crew has read of it.

use super::*;

/// The corrections are gone all the time, and in every other two seconds the receiver does not vouch for the place
/// either.
///
/// [2: PRC-122]
#[test]
fn what_is_gone_all_the_time_is_lost_whatever_else_comes_and_goes() {
    let mut flown = Approaching::slowly(ApproachGuidance::Lpv, Behind);
    flown.flight.says.is_corrected = Some(false);
    for (is_vouched_for, level) in [
        (true, Approach::Lpv),
        (false, Approach::Lnav),
        (true, Approach::Lnav),
    ] {
        flown.flight.says.is_vouched_for = Some(is_vouched_for);
        flown.lasts(Behind, 2.0);
        assert_eq!(flown.sees().level, level);
    }
    assert!(flown.sees().has_bar);
}

/// The corrections come back before the final fix, and the crew reads behind it that they were lost.
///
/// [2: PRC-124 limit]
#[test]
fn a_downgrade_that_is_read_behind_the_final_fix_brings_no_path() {
    let mut flown = Approaching::slowly(ApproachGuidance::Lpv, Near);
    flown.flight.says.is_corrected = Some(false);
    flown.lasts(Near, 4.0);
    assert_eq!(flown.sees().says, Some(Loss::Downgrade));
    flown.flight.says.is_corrected = Some(true);
    flown.lasts(Near, 2.0);
    flown.passes_the_fix();
    flown.reads();
    flown.lasts(Behind, 5.0);
    let wanted = Sees {
        path: Path::Missing,
        ..whole(Approach::Lnav)
    };
    assert_eq!(flown.sees(), wanted);
}

/// The same way with another name: nothing is known yet of how that one is served.
///
/// [2: PRC-122 limit]
#[test]
fn another_approach_that_is_loaded_begins_as_it_is_published() {
    let mut flown = Approaching::slowly(ApproachGuidance::Lpv, Near);
    flown.flight.says.is_corrected = Some(false);
    flown.lasts(Near, 4.0);
    let [before, _] = without_corrections(ApproachGuidance::Lpv, Near);
    assert_eq!(flown.sees(), before);
    let other = LoadedProcedure {
        key: avionics_base::memory::Name::new("MADE2").unwrap(),
        ..to_36(ApproachGuidance::Lpv)
    };
    let legs = [
        ("FINAL", 0.0, FixRole::Final),
        ("MISSED", LENGTH_NM, FixRole::MissedApproachPoint),
    ];
    let legs = legs.map(|(ident, nm, role)| ProcedureLeg::to(fix(ident, behind(nm).lat_deg), role));
    let load = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| plan.load(other, &legs, numbers);
    flown.flight.deck.counted.plan.change(&load).unwrap();
    flown.lasts(Near, 1.0);
    assert_eq!(flown.sees().level, Approach::Lpv);
    flown.lasts(Near, 3.0);
    assert_eq!(flown.sees(), before);
}
