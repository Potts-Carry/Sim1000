// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The sign that the aircraft is too low for the final fix ahead.

use avionics_base::navdata::AltitudeLimit;
use avionics_plan::CrewAltitude;

use super::*;

/// The sign is there from this altitude down, with one of 2,000 feet at the final fix.
const LOW: f64 = 1_835.9;
const HIGH: f64 = 1_836.1;
const AT: Option<AltitudeLimit> = Some(AltitudeLimit::At(2_000.0));

/// On the way to a final fix with this altitude.
fn over(guidance: ApproachGuidance, altitude: Option<AltitudeLimit>) -> Approaching {
    let legs = [
        ("BEGIN", -9.0, FixRole::Initial),
        ("FINAL", 0.0, FixRole::Final),
        ("MISSED", 5.0, FixRole::MissedApproachPoint),
    ];
    let legs = legs.map(|(ident, nm, role)| {
        let mut leg = ProcedureLeg::to(fix(ident, behind(nm).lat_deg), role);
        // Another altitude says nothing here.
        leg.leg.altitude = match role {
            FixRole::Final => altitude,
            _ => Some(AltitudeLimit::AtOrAbove(9_000.0)),
        };
        leg
    });
    Approaching::along(&legs, to_36(guidance), 5.0)
}

impl Approaching {
    /// Whether the sign is there after a step at this altitude, three miles before the final fix.
    fn is_low_at(&mut self, feet: f64) -> bool {
        self.flight.says.altitude_ft = Some(feet);
        // The plan goes by what the altimeter has shown.
        self.step(Some(behind(-3.0)));
        self.step(Some(behind(-3.0)));
        self.has_sign()
    }

    fn has_sign(&self) -> bool {
        let shown = self.flight.deck.flight_display().unwrap().unit.shown();
        shown.navigation.is_low
    }

    /// Whether the sign is there at some time, and whether it is there all the time, in these seconds.
    fn sign_for(&mut self, seconds: u64) -> [bool; 2] {
        let end = self.flight.now.after(Duration::from_secs(seconds));
        let [mut some, mut all] = [false, true];
        while self.flight.now < end {
            self.step(Some(behind(-3.0)));
            some |= self.has_sign();
            all &= self.has_sign();
        }
        [some, all]
    }
}

/// It flashes for five seconds, and then it stands until the aircraft is high enough. When that happens again it
/// flashes again.
///
/// [2: PFD-182] [2: PFD-183 limit] [2: PFD-295]
#[test]
fn the_sign_flashes_and_then_stands_as_long_as_the_aircraft_is_too_low() {
    let mut flown = over(ApproachGuidance::Lpv, AT);
    assert!(!flown.is_low_at(HIGH));
    assert_eq!(flown.sign_for(10), [false, false]);
    for _ in 0..2 {
        flown.is_low_at(LOW);
        for second in 0..5 {
            assert_eq!(flown.sign_for(1), [true, false], "{second}");
        }
        assert_eq!(flown.sign_for(20), [true, true]);
        assert!(!flown.is_low_at(HIGH));
        assert_eq!(flown.sign_for(2), [false, false]);
    }
}

/// Only an approach by satellite with a path down has it, and only on the leg to its final fix.
///
/// [2: PFD-183] [2: PFD-295]
#[test]
fn the_sign_belongs_to_the_leg_to_the_final_fix_of_an_approach_with_a_path_down() {
    use ApproachGuidance::{Ils, Lnav, LnavPlusV, LnavVnav, Lp, LpPlusV, Lpv, Visual, Vor};
    for (guidance, is_guided) in [
        (Lpv, true),
        (LnavVnav, true),
        (LnavPlusV, true),
        (LpPlusV, true),
        (Lnav, false),
        (Lp, false),
        (Visual, false),
        (Ils, false),
        (Vor, false),
    ] {
        let mut flown = over(guidance, AT);
        flown.is_low_at(LOW);
        assert_eq!(flown.sign_for(6)[0], is_guided, "{guidance:?}");
        for elsewhere in ["MISSED", "BEGIN"] {
            flown.lead_to(elsewhere);
            assert!(!flown.is_low_at(LOW), "{elsewhere}");
            assert!(!flown.sign_for(2)[0], "{elsewhere}");
        }
    }
}

/// One that is a highest altitude says nothing, and that of the crew does not count.
///
/// [2: PFD-295]
#[test]
fn the_least_altitude_that_is_published_at_the_fix_counts() {
    use AltitudeLimit::{At, AtOrAbove, AtOrBelow, Between};
    for (altitude, is_told) in [
        (AT, true),
        (Some(AtOrAbove(2_000.0)), true),
        (Some(Between(2_000.0, 3_000.0)), true),
        (Some(AtOrBelow(2_000.0)), false),
        (None, false),
    ] {
        let mut flown = over(ApproachGuidance::Lpv, altitude);
        let leg = flown.id("FINAL");
        for by_crew in [CrewAltitude::Published, CrewAltitude::Own(At(500.0))] {
            let plan = &mut flown.flight.deck.counted.plan;
            plan.change(&|plan, _| plan.set_altitude(leg, by_crew))
                .unwrap();
            assert!(!flown.is_low_at(HIGH));
            flown.is_low_at(LOW);
            assert_eq!(flown.sign_for(6)[0], is_told, "{altitude:?} {by_crew:?}");
        }
    }
}

/// [2: PFD-183 invalid] [2: PFD-183 failure] [2: PFD-295]
#[test]
fn the_sign_needs_an_altitude_and_a_place_and_does_not_come_on_the_ground() {
    let mut flown = over(ApproachGuidance::Lpv, AT);
    flown.flight.says.on_ground = Some(true);
    flown.is_low_at(LOW);
    assert!(!flown.sign_for(6)[0]);
    flown.flight.says.on_ground = Some(false);
    flown.sign_for(6);
    assert!(flown.has_sign());
    flown.flight.says.altitude_ft = None;
    flown.sign_for(1);
    assert!(!flown.has_sign());
    flown.is_low_at(LOW);
    flown.sign_for(6);
    assert!(flown.has_sign());
    for _ in 0..3 {
        flown.step(None);
    }
    assert!(!flown.has_sign());
}
