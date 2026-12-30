// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The path of an approach whose legs behind the final fix turn before they lead to the runway.

use core::f64::consts::FRAC_PI_2;

use avionics_base::legs::{Code, Given, Leg, Side};

use super::*;

/// The radius of the turn, the straight leg before it and the one behind it, nautical miles.
const RADIUS_NM: f64 = 2.0;
const BEFORE_NM: f64 = 1.0;
const AFTER_NM: f64 = 2.0;

/// From the final fix one mile to the west or to the east, a quarter of a circle to the north, and two miles to the
/// threshold.
struct Bent {
    turn: Side,
    centre: LatLon,
}

impl Bent {
    fn to(turn: Side) -> Self {
        // To the right of an aircraft that comes out of its turn to the north is the east.
        let centre = behind(LENGTH_NM - AFTER_NM).moved(90.0 * turn.sign(), RADIUS_NM);
        Self { turn, centre }
    }

    /// So many nautical miles before the threshold along the legs.
    fn before(&self, nm: f64) -> LatLon {
        let round_nm = RADIUS_NM * FRAC_PI_2;
        if nm <= AFTER_NM {
            return behind(LENGTH_NM - nm);
        }
        let left_nm = nm - AFTER_NM;
        if left_nm <= round_nm {
            let back_deg = (left_nm / RADIUS_NM).to_degrees();
            let out_deg = -self.turn.sign() * (90.0 + back_deg);
            return self.centre.moved(out_deg, RADIUS_NM);
        }
        let begins = self.centre.moved(180.0, RADIUS_NM);
        begins.moved(90.0 * self.turn.sign(), left_nm - round_nm)
    }

    /// The approach, with this altitude at its final fix, which lies so far before the threshold.
    fn flown(&self, guidance: ApproachGuidance, at_fix_ft: f64) -> (Approaching, f64) {
        let round_nm = RADIUS_NM * FRAC_PI_2;
        let length_nm = BEFORE_NM + round_nm + AFTER_NM;
        let legs = [
            ("BEGIN", length_nm + 9.0, FixRole::Initial),
            ("FINAL", length_nm, FixRole::Final),
            ("TURN", AFTER_NM + round_nm, FixRole::Enroute),
            ("BEND", AFTER_NM, FixRole::Enroute),
            ("MISSED", 0.0, FixRole::MissedApproachPoint),
        ];
        let legs = legs.map(|(ident, nm, role)| {
            let mut point = fix(ident, 0.0);
            point.at = self.before(nm);
            let mut leg = ProcedureLeg::to(point, role);
            if ident == "BEND" {
                let given = Given {
                    fix: leg.leg.fix().copied(),
                    centre: Some(self.centre),
                    turn: Some(self.turn),
                    ..Given::default()
                };
                leg.leg = Leg::coded(Code::Rf, &given).unwrap();
            }
            if role == FixRole::Final {
                leg.leg.altitude = Some(AltitudeLimit::AtOrAbove(at_fix_ft));
            }
            leg
        });
        let flown = Approaching::along(&legs, to_36(guidance), LENGTH_NM);
        (flown, length_nm)
    }
}

/// The path of three degrees is as high as the way along the legs to the threshold is long, also round a turn.
///
/// [2: PFD-307] [2: PFD-304 normal]
#[test]
fn the_path_leads_down_along_the_legs() {
    let high_ft = |nm: f64| path_ft(LENGTH_NM - nm);
    for turn in [Side::Right, Side::Left] {
        for guidance in WITH_PATH {
            let bent = Bent::to(turn);
            let length_nm = BEFORE_NM + RADIUS_NM * FRAC_PI_2 + AFTER_NM;
            let (mut flown, _) = bent.flown(guidance, high_ft(length_nm));
            for (goal, nm) in [
                ("FINAL", length_nm + 3.0),
                ("FINAL", length_nm),
                ("TURN", length_nm),
                ("TURN", length_nm - 0.6),
                ("BEND", AFTER_NM + 3.0),
                ("BEND", AFTER_NM + 0.7),
                ("BEND", AFTER_NM),
                // The turn is over, and the next leg is not the active one yet.
                ("BEND", AFTER_NM - 0.1),
                ("MISSED", AFTER_NM),
                ("MISSED", 0.3),
            ] {
                flown.lead_to(goal);
                flown.flight.says.height_ft = Some(high_ft(nm) - 40.0);
                flown.step(Some(bent.before(nm)));
                let Some(Glidepath::Guides(lies)) = flown.glidepath_shown() else {
                    panic!("{turn:?} {guidance:?} {goal} {nm}");
                };
                let off_ft = lies.above_ft - 40.0;
                assert!(off_ft.abs() < 0.5, "{turn:?} {goal} {nm}: {lies:?}");
            }
        }
    }
}

/// A path that leads too low past the final fix is none, and how high it is there goes by the way along the legs.
///
/// [2: PFD-304 limit]
#[test]
fn the_height_over_the_final_fix_counts_along_the_legs() {
    let bent = Bent::to(Side::Right);
    let length_nm = BEFORE_NM + RADIUS_NM * FRAC_PI_2 + AFTER_NM;
    let over_ft = path_ft(LENGTH_NM - length_nm);
    for (below_ft, is_there) in [(199.0, true), (201.0, false)] {
        let (mut flown, _) = bent.flown(ApproachGuidance::Lpv, over_ft + below_ft);
        flown.lead_to("TURN");
        flown.flight.says.height_ft = Some(over_ft);
        flown.step(Some(bent.before(length_nm - 0.5)));
        let seen = flown.glidepath_shown();
        assert_eq!(seen != Some(Glidepath::Missing), is_there, "{below_ft}");
    }
}
