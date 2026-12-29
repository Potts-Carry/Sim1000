// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;
use crate::flight_plan::Phase;
use crate::flight_plan::tests::with_a_runway;
use crate::navigation_source::Course;

/// A leg of this kind on this course, to or from a point so many degrees to the north.
fn leg(code: Code, course_deg: f64, north_deg: f64) -> ProcedureLeg {
    let there = fix("THERE", north_deg);
    let given = Given {
        fix: Some(Fix {
            ident: there.ident,
            at: there.at,
        }),
        course_deg: Some(course_deg),
        altitude_ft: Some(3_000.0),
        ..Given::default()
    };
    ProcedureLeg {
        leg: Leg::coded(code, &given).unwrap(),
        point: Some(there),
    }
}

fn shown(flight: &mut Flight) -> Course {
    flight.step();
    flight
        .deck
        .flight_display()
        .unwrap()
        .unit
        .shown()
        .course
        .measured()
        .unwrap()
}

/// The course on a line to the north through this place, after a step along it and one beside it, 0.15 miles
/// to the right.
fn beside(mut flight: Flight, on_line: LatLon) -> Course {
    flight.at = Some(on_line);
    flight.step();
    flight.at = Some(on_line.moved(90.0, 0.15));
    shown(&mut flight)
}

/// The course on the last of these legs of a departure.
fn departing(legs: &[ProcedureLeg], change: Change<'_>) -> Course {
    let departure = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.load(made(ProcedureKind::Departure, "AAAA"), legs, numbers)
    };
    let mut flight = Flight::new(&[&two_points, change, &departure]);
    flight.activate(legs.len());
    beside(flight, LatLon::new(0.02, 0.0))
}

/// [2: PFD-130, PFD-142] [2: PFD-131] [2: PFD-132] [2: PFD-133]
#[test]
fn a_departure_begins_straight_out_on_the_narrow_scale() {
    let nothing: Change<'_> = &|_, _| Ok(());
    let climb = || leg(Code::Ca, 0.0, 0.1);
    let (narrow, wide) = (Some(Phase::Departure), Some(Phase::Terminal));
    let cases: [(&[ProcedureLeg], _); 9] = [
        (&[climb()], narrow),
        (&[climb(), leg(Code::Cf, 0.0, 0.2)], narrow),
        (
            &[climb(), leg(Code::Fa, 2.0, 0.1), leg(Code::Cf, 358.0, 0.2)],
            narrow,
        ),
        // The point with which it begins is not flown, here one to the south.
        (&[leg(Code::If, 0.0, -0.1), leg(Code::Cf, 0.0, 0.2)], narrow),
        // Not aligned with the first one.
        (&[climb(), leg(Code::Cf, 5.0, 0.2)], wide),
        (
            &[climb(), leg(Code::Fa, 5.0, 0.1), leg(Code::Cf, 0.0, 0.2)],
            wide,
        ),
        // On a heading.
        (&[leg(Code::Va, 0.0, 0.1)], wide),
        // Behind a leg that does not end at an altitude.
        (&[leg(Code::Cf, 0.0, 0.1), leg(Code::Cf, 0.0, 0.2)], wide),
        (
            &[climb(), leg(Code::Fm, 0.0, 0.1), leg(Code::Cf, 0.0, 0.2)],
            wide,
        ),
    ];
    for (number, (legs, wanted)) in cases.into_iter().enumerate() {
        assert_eq!(departing(legs, nothing).phase, wanted, "{number}");
    }
    let course = departing(&[leg(Code::Cf, 0.0, 0.2)], nothing);
    assert_eq!(course.phase, narrow);
    assert!((course.deviation.unwrap().right() + 0.5).abs() < 0.01);
}

/// That of AAAA leads ten degrees to the right of north.
///
/// [2: PFD-131 limit]
#[test]
fn a_departure_is_aligned_with_its_runway() {
    let runway: Change<'_> = &with_a_runway;
    for (course_deg, wanted) in [
        (6.9, Phase::Terminal),
        (7.1, Phase::Departure),
        (12.9, Phase::Departure),
        (13.1, Phase::Terminal),
    ] {
        let course = departing(&[leg(Code::Ca, course_deg, 0.1)], runway);
        assert_eq!(course.phase, Some(wanted), "{course_deg}");
    }
}

/// [2: PFD-135]
#[test]
fn flown_direct_to_a_departure_has_no_narrow_scale() {
    let legs = [leg(Code::Ca, 0.0, 0.1), leg(Code::Cf, 0.0, 0.2)];
    let departure = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.load(made(ProcedureKind::Departure, "AAAA"), &legs, numbers)
    };
    let mut flight = Flight::new(&[&two_points, &departure]);
    let plan = &mut flight.deck.counted.plan;
    let direct = PlanCommand::DirectTo {
        leg: plan.navigation().plan().legs()[2].id(),
        direct: avionics_plan::Direct::default(),
    };
    plan.command_at(&direct, Here { at: flight.at });
    assert_eq!(shown(&mut flight).phase, Some(Phase::Terminal));
}

/// The final course leads to the north. The aircraft is on the last of these legs behind it.
fn missing(legs: &[ProcedureLeg]) -> Course {
    let to = |ident, north, role| ProcedureLeg::to(fix(ident, north), role);
    let mut all = std::vec![
        to("FINAL", 3.8, FixRole::Final),
        to("MISSED", 3.99, FixRole::MissedApproachPoint),
    ];
    all.extend(legs.iter().cloned().map(|mut one| {
        one.leg.role = FixRole::Missed;
        one
    }));
    let approach = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.load(made(ProcedureKind::Approach, "BBBB"), &all, numbers)
    };
    let mut flight = Flight::new(&[&two_points, &approach]);
    let on_line = LatLon::new(4.02, 0.0);
    flight.at = Some(on_line);
    let last = flight.deck.navigation().plan().legs().len().checked_sub(1);
    flight.activate(last.unwrap());
    beside(flight, on_line)
}

/// [2: PFD-153, PFD-156]
#[test]
fn a_missed_approach_begins_straight_on_the_narrow_scale() {
    let climb = || leg(Code::Ca, 0.0, 4.1);
    let on = missing(&[climb(), leg(Code::Cf, 0.0, 4.2)]);
    assert_eq!(on.phase, Some(Phase::MissedApproach));
    assert!((on.deviation.unwrap().right() + 0.5).abs() < 0.02);
    for legs in [
        [climb(), leg(Code::Cf, 90.0, 4.2)],
        // In line with each other, and not with the final course.
        [leg(Code::Ca, 90.0, 4.1), leg(Code::Cf, 90.0, 4.2)],
        [leg(Code::Cf, 0.0, 4.1), leg(Code::Cf, 0.0, 4.2)],
    ] {
        assert_eq!(missing(&legs).phase, Some(Phase::Terminal));
    }
}

/// [2: PFD-126]
#[test]
fn a_leg_on_a_heading_is_told() {
    let nothing: Change<'_> = &|_, _| Ok(());
    let is_heading = |code| departing(&[leg(code, 0.0, 0.1)], nothing).is_heading;
    assert!(is_heading(Code::Va) && is_heading(Code::Vm));
    assert!(!is_heading(Code::Ca) && !is_heading(Code::Cf));
}
