// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which altitudes the way leads down to.

use super::*;

/// A procedure to FIRST, thirty miles away, and on to LAST, with these altitudes, whose first leg is flown.
pub(super) fn procedure(
    kind: ProcedureKind,
    [first, last]: [Option<AltitudeLimit>; 2],
    [role, last_role]: [FixRole; 2],
) -> Flight {
    let end = |ident, north, role, altitude| {
        let mut leg = ProcedureLeg::to(fix(ident, north), role);
        leg.leg.altitude = altitude;
        leg
    };
    let legs = [
        end("FIRST", 0.5, role, first),
        end("LAST", 0.8, last_role, last),
    ];
    let to = if kind == ProcedureKind::Departure {
        "AAAA"
    } else {
        "BBBB"
    };
    let load = move |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.set_origin(airport("AAAA", 0.0), numbers)?;
        // The approach begins behind the airport, which is flown over.
        let end = if kind == ProcedureKind::Approach {
            0.1
        } else {
            0.9
        };
        plan.set_destination(airport("BBBB", end), numbers)?;
        plan.load(made(kind, to), &legs, numbers)
    };
    let mut flight = Flight::new(&[&load]);
    let place = flight.place("FIRST");
    flight.activate(place);
    flight.says.altitude_ft = Some(9_000.0);
    flight
}

impl Flight {
    /// Where the leg to this point stands in the plan.
    pub(super) fn place(&self, ident: &str) -> usize {
        let legs = self.deck.navigation().plan().legs();
        let ends = |leg: &avionics_plan::PlanLeg| {
            leg.ends_at()
                .is_some_and(|point| point.ident.as_str() == ident)
        };
        legs.iter().position(ends).unwrap()
    }

    /// The altitude that is led down to, from so near that a descent has begun.
    fn target(&mut self) -> Option<f64> {
        self.at = Some(LatLon::new(0.3, 0.0));
        self.told().path.map(|path| match path.target {
            Feet(ft) => ft,
            CrossingAltitude::Level(level) => panic!("flight level {level}"),
        })
    }
}

pub(super) const NO_ROLE: [FixRole; 2] = [FixRole::Enroute; 2];
pub(super) const AT: Option<AltitudeLimit> = Some(AltitudeLimit::At(5_000.0));

/// They count from the moment that the procedure is loaded, and whatever kind they are they are crossed at.
///
/// [2: VNV-005] [2: VNV-007] [2: VNV-004]
#[test]
fn the_altitudes_of_an_arrival_count_by_themselves() {
    use AltitudeLimit::{At, AtOrAbove, AtOrBelow, Between};
    for altitude in [
        At(5_000.0),
        AtOrAbove(5_000.0),
        AtOrBelow(5_000.0),
        Between(5_000.0, 7_000.0),
    ] {
        let mut flight = procedure(ProcedureKind::Arrival, [Some(altitude), None], NO_ROLE);
        assert_eq!(flight.target(), Some(5_000.0), "{altitude:?}");
        // With an altitude of the crew its own counts, and without one none.
        let first = flight.place("FIRST");
        flight.set_altitude(first, at(6_000.0));
        assert_eq!(flight.target(), Some(6_000.0), "{altitude:?}");
        flight.set_altitude(first, CrewAltitude::Off);
        assert_eq!(flight.target(), None, "{altitude:?}");
    }
}

/// [2: VNV-097]
#[test]
fn a_climb_does_not_count_and_an_altitude_of_the_crew_does() {
    let mut flight = procedure(ProcedureKind::Departure, [AT, None], NO_ROLE);
    assert_eq!(flight.target(), None);
    let first = flight.place("FIRST");
    flight.set_altitude(first, at(5_000.0));
    assert_eq!(flight.target(), Some(5_000.0));
}

/// Up to the final fix they count, and behind it the approach leads down itself.
///
/// [2: VNV-097 limit]
#[test]
fn an_approach_counts_up_to_its_final_fix() {
    use FixRole::{Final, Initial, Missed, MissedApproachPoint};
    for (roles, altitudes, target) in [
        ([Initial, Final], [AT, None], Some(5_000.0)),
        ([Final, MissedApproachPoint], [AT, None], Some(5_000.0)),
        ([Final, MissedApproachPoint], [None, AT], None),
        ([MissedApproachPoint, Missed], [None, AT], None),
    ] {
        let mut flight = procedure(ProcedureKind::Approach, altitudes, roles);
        assert_eq!(flight.target(), target, "{roles:?}");
    }
}
