// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::collections::BTreeSet;

use super::*;

/// Where the flight begins.
const HERE: LatLon = LatLon::new(37.45, -122.6);

fn found(ask: impl FnOnce(Each<'_>) -> Result<Found, NavDbError>) -> Vec<String> {
    let mut names = Vec::new();
    ask(&mut |point| {
        names.push(point.ident.to_string());
        ControlFlow::Continue(())
    })
    .unwrap();
    names
}

/// None is left out because its name is too long, and no two have the same.
#[test]
fn every_point_has_a_name_of_its_own() {
    let names: BTreeSet<_> = points().map(|point| point.ident.to_string()).collect();
    let own = procedures::points().count();
    assert_eq!(names.len(), FIELDS.len() + 1 + FIXES.len() + own);
    for name in &names {
        let same = found(|each| World.named(name, HERE, 9, each));
        assert_eq!(same, std::slice::from_ref(name));
    }
}

#[test]
fn the_nearest_comes_first_and_the_words_are_found() {
    let nearest = found(|each| World.nearest(PointKind::Airport, HERE, 9, each));
    assert_eq!(nearest, ["DMHB", "DMRG", "DMVY", "DMPL"]);
    let two = found(|each| World.nearest(PointKind::Airport, HERE, 2, each));
    assert_eq!(two, ["DMHB", "DMRG"]);
    let begun = found(|each| World.starting_with("DMR", HERE, 9, each));
    assert_eq!(begun, ["DMRG"]);
    let named = found(|each| World.searching("valley", false, HERE, 9, each));
    assert_eq!(named, ["DMVY"]);
    let city = found(|each| World.searching("Plain", true, HERE, 9, each));
    assert_eq!(city, ["DMPL"]);
    let nothing = found(|each| World.named("KSFO", HERE, 9, each));
    assert!(nothing.is_empty());
}

/// The runways fit their names and lie where the airport is.
#[test]
fn an_airport_is_as_its_table_says() {
    for field in &FIELDS {
        let mut seen = 0;
        let known = World.airport(field.ident, &mut |airport| {
            seen += 1;
            assert_eq!(airport.runways.len(), field.runways.len());
            assert_eq!(airport.point.towered, field.towered);
            let has_tower = airport.frequencies.iter().any(|it| it.service == "Tower");
            assert_eq!(has_tower, field.towered, "{}", field.ident);
            assert_eq!(
                airport.point.longest_runway_ft,
                Some(airport.runways[0].length_ft)
            );
            for runway in airport.runways {
                let [first, other] = runway.ends;
                let long = first.threshold.distance_nm(other.threshold) * FEET_PER_NM;
                assert!((long - runway.length_ft).abs() < 20.0, "{long}");
                for (end, far) in [(first, other), (other, first)] {
                    let course = end.threshold.course_deg(far.threshold);
                    assert!((course - end.course_deg).abs() < 1.0, "{course}");
                    // Magnetic north is some thirteen degrees to the east there.
                    let number: f64 = end.ident.parse().unwrap();
                    let off = (end.course_deg - 13.0 - number * 10.0).rem_euclid(360.0);
                    assert!(!(8.0..352.0).contains(&off), "{} {off}", end.ident);
                }
            }
        });
        assert_eq!((known, seen), (Ok(true), 1));
    }
    assert_eq!(World.airport("KSFO", &mut |_| {}), Ok(false));
}

/// A radio that is tuned to what the page says hears the station.
#[test]
fn the_station_is_on_its_frequency() {
    let mut khz = None;
    let found = World.named(LETTERS, HERE, 9, &mut |point| {
        assert_eq!((point.kind, point.at), (PointKind::Vor, STATION));
        khz = point.khz;
        ControlFlow::Continue(())
    });
    assert!(found.is_ok());
    assert_eq!(khz.map(f64::from), Some(STATION_KHZ));
}
