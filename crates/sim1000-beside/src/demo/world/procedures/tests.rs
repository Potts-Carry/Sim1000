// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::ops::ControlFlow;

use avionics_base::earth::FEET_PER_NM;
use avionics_base::legs::{End, Path};
use avionics_base::navdata::{Ended, NavDb};

use super::super::World;
use super::*;

fn legs(airport: &str, key: &str, transition: Option<&str>) -> Vec<ProcedureLeg> {
    let mut legs = Vec::new();
    let known = World.procedure(airport, key, transition, &mut |leg| legs.push(leg.clone()));
    assert_eq!(known, Ok(true), "{airport} {key} {transition:?}");
    legs
}

/// Every one can be flown from each of its transitions, and nothing is told of one that is not there.
#[test]
fn each_procedure_has_all_of_its_legs() {
    for own in &ALL {
        for head in own.heads {
            let without = legs(own.airport, head.key, None);
            assert!(!without.is_empty());
            for transition in head.transitions {
                let legs = legs(own.airport, head.key, Some(transition));
                assert!(legs.len() > without.len(), "{} {transition}", head.key);
                let has = |leg: &ProcedureLeg| {
                    let point = leg.point.as_ref();
                    point.is_some_and(|point| *point.ident == **transition)
                };
                assert!(legs.iter().any(has), "{} {transition}", head.key);
            }
            let runway = head.runway.map(|runway| ends(own.airport, runway));
            assert!(runway.is_none_or(|ends| ends.is_some()), "{}", head.key);
        }
    }
    for (airport, key, transition) in [
        ("DMHB", APPROACH, None),
        ("DMPL", "A1", None),
        ("DMPL", APPROACH, Some("DEMOA")),
        ("DMRG", APPROACH, None),
    ] {
        let known = World.procedure(airport, key, transition, &mut |_| panic!("{key}"));
        assert_eq!(known, Ok(false));
        assert_eq!(World.path_point(airport, "A1"), Ok(None));
    }
    assert_eq!(World.path_point("DMHB", APPROACH), Ok(None));
    assert_eq!(World.path_point("DMPL", "A2"), Ok(None));
}

/// Whoever has room for one is told that there are more.
#[test]
fn the_procedures_of_an_airport_are_listed() {
    let listed = |airport: &str, most| {
        let mut titles = Vec::new();
        let found = World.procedures(airport, most, &mut |head| {
            titles.push((head.title.to_owned(), head.runway.map(str::to_owned)));
            ControlFlow::Continue(())
        });
        (titles, found.unwrap().ended)
    };
    let line = |title: &str, runway: Option<&str>| (title.to_owned(), runway.map(str::to_owned));
    let [arrival, approach] = [line("DEMO2", None), line("RNAV 12", Some("12"))];
    assert_eq!(
        listed("DMPL", 9),
        (vec![arrival.clone(), approach], Ended::All)
    );
    assert_eq!(listed("DMPL", 1), (vec![arrival], Ended::Limit));
    assert_eq!(listed("DMRG", 9), (Vec::new(), Ended::All));
}

/// It climbs straight on behind the runway from which it leads.
#[test]
fn the_departure_begins_on_the_course_of_its_runway() {
    for (key, runway) in [("D1-10", "10"), ("D1-28", "28")] {
        let [end, _] = ends("DMHB", runway).unwrap();
        let legs = legs("DMHB", key, None);
        let deg = end.course_deg;
        assert_eq!(*legs[0].leg.path(), Path::Heading { deg });
        assert_eq!(*legs[0].leg.end(), End::Altitude(630.0));
        assert!(legs[1].leg.altitude.is_some());
    }
}

/// It begins on the final course where the crew is led to that, and ends round and round behind the runway.
#[test]
fn the_approach_has_a_final_course_and_a_place_to_wait() {
    let [end, _] = ends("DMPL", LANDING).unwrap();
    let legs = legs("DMPL", APPROACH, None);
    let roles: Vec<_> = legs.iter().map(|leg| leg.leg.role).collect();
    let all = [
        FixRole::Final,
        FixRole::MissedApproachPoint,
        FixRole::Missed,
        FixRole::MissedHold,
    ];
    assert_eq!(roles, all);
    assert!(legs.iter().all(|leg| leg.leg.altitude.is_some()));
    let [last, landing, _, waits] = &legs[..] else {
        panic!("{legs:?}");
    };
    assert!(matches!(last.leg.path(), Path::Course { deg, .. } if *deg == end.course_deg));
    assert!(landing.leg.overfly);
    assert_eq!(landing.leg.angle_deg, Some(-3.0));
    let inbound = match waits.leg.path() {
        Path::Hold { inbound_deg, .. } => inbound_deg,
        other => panic!("{other:?}"),
    };
    assert_eq!(*inbound, end.course_deg);
}

/// The fixes of the approach lie on the line of the runway and above the way down, which ends at the threshold.
#[test]
fn the_approach_leads_to_its_runway() {
    let path = World.path_point("DMPL", APPROACH).unwrap().unwrap();
    let course = path.threshold.course_deg(path.beyond);
    let legs = legs("DMPL", APPROACH, Some("DEMOD"));
    let named = |ident: &str| {
        let points = legs.iter().filter_map(|leg| leg.point.as_ref());
        let mut points = points.filter(|point| *point.ident == *ident);
        points.next().unwrap().at
    };
    for ident in ["DEMOG", "DEMOH"] {
        let there = named(ident).course_deg(path.threshold);
        assert!((there - course).abs() < 0.5, "{ident}: {there}, {course}");
    }
    assert!(named("RW12").distance_nm(path.threshold) < 0.001);
    let down = path.angle_deg.unwrap().to_radians().tan() * FEET_PER_NM;
    let height =
        path.elevation_ft + path.crossing_ft + down * named("DEMOH").distance_nm(path.threshold);
    assert!((1_700.0..1_900.0).contains(&height), "{height}");
}
