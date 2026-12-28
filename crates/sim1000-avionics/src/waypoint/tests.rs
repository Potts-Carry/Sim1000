// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::string::String;
use std::vec::Vec;

use avionics_base::navdata::{Airport, Count, Found as Went, NavDbError, Site, Usage};

use super::*;
use crate::user_points::Comment;

/// A database with these points, each with its city.
pub(crate) struct Few(pub(crate) Vec<(NavPoint, &'static str)>);

impl Few {
    fn give(
        &self,
        near: LatLon,
        most: usize,
        is_meant: impl Fn(&NavPoint) -> bool,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Went {
        let mut found: Vec<_> = self.0.iter().map(|(point, _)| point).collect();
        found.retain(|point| is_meant(point));
        found.sort_by(|a, b| {
            let far = |point: &NavPoint| point.at.distance_nm(near);
            far(a).total_cmp(&far(b))
        });
        let mut count = Count::of(most);
        for point in found {
            if count.give(|| each(point)).is_break() {
                break;
            }
        }
        count.found()
    }
}

impl NavDb for Few {
    fn airport(&self, ident: &str, take: &mut dyn FnMut(&Airport<'_>)) -> Result<bool, NavDbError> {
        let mut all = self.0.iter();
        let one = all.find(|(point, _)| point.kind == PointKind::Airport && *point.ident == *ident);
        if let Some((point, city)) = one {
            take(&Airport {
                point: point.clone(),
                city,
                usage: Usage::Public,
                site: Site::Land,
                fuel: Some(point.towered),
                fuels: &[],
                runways: &[],
                frequencies: &[],
                time_zone: None,
            });
        }
        Ok(one.is_some())
    }

    fn named(
        &self,
        ident: &str,
        near: LatLon,
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Went, NavDbError> {
        Ok(self.give(near, most, |point| *point.ident == *ident, each))
    }

    fn starting_with(
        &self,
        prefix: &str,
        near: LatLon,
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Went, NavDbError> {
        Ok(self.give(near, most, |point| point.ident.starts_with(prefix), each))
    }
}

/// A point so far north of the equator.
pub(crate) fn point(ident: &str, kind: PointKind, north_deg: f64) -> NavPoint {
    let at = LatLon::new(north_deg, 0.0);
    NavPoint::new(Ident::new(ident).unwrap(), kind, at)
}

/// Three airports of which the one that is first in the alphabet is the farthest, three beacons of one name
/// and a fix whose name is longer than any that can be entered.
pub(crate) fn few() -> Few {
    let named = |point: NavPoint, name: &str| NavPoint {
        name: PlaceName::new(name).unwrap(),
        ..point
    };
    let airport = |ident, north| point(ident, PointKind::Airport, north);
    let beacon = |region: &str, north| NavPoint {
        region: Region::new(region).unwrap(),
        khz: Some(329),
        ..point("IA", PointKind::Ndb, north)
    };
    Few(std::vec![
        (named(airport("KAAO", 1.0), "COLONEL"), "WICHITA"),
        (named(airport("KAAA", 3.0), "LOGAN CO"), "LINCOLN"),
        (airport("KAAAA", 2.0), ""),
        (beacon("FAR", 9.0), ""),
        (beacon("NEAR", 2.0), ""),
        (beacon("MIDDLE", 5.0), ""),
        (point("IALONGER", PointKind::Fix, 0.1), ""),
    ])
}

const HERE: Option<LatLon> = Some(LatLon::new(0.0, 0.0));

fn ident(name: &str) -> Ident {
    Ident::new(name).unwrap()
}

/// So many degrees north, which tells one from another.
fn north(waypoint: &Waypoint) -> f64 {
    waypoint.at.lat_deg
}

/// The first of the alphabet, though others that begin so are nearer: 02177-03b#fig-5-23.
#[test]
fn the_letters_bring_the_first_that_begins_so() {
    let (points, few) = (UserPoints::default(), few());
    let index = Index::new(&points, &few, HERE);
    let found = |letters| index.beginning(letters).map(|found| found.waypoint);
    for (letters, first) in [
        ("K", "KAAA"),
        ("KAA", "KAAA"),
        ("KAAAA", "KAAAA"),
        ("KAAO", "KAAO"),
    ] {
        assert_eq!(&*found(letters).unwrap().ident, first, "{letters}");
    }
    assert_eq!(found("KB"), None);
    assert_eq!(found(""), None);
    // The long name is nearer and is not found.
    assert_eq!(&*found("IA").unwrap().ident, "IA");
    assert_eq!(found("IAL"), None);
}

#[test]
fn an_airport_comes_with_its_city_and_a_plan_takes_all_that_is_known() {
    let mut few = few();
    few.0[1].0.towered = true;
    few.0[1].0.longest_runway_ft = Some(4_000.0);
    few.0[1].0.elevation_ft = Some(597.0);
    let points = UserPoints::default();
    let index = Index::new(&points, &few, HERE);
    let is = index.beginning("KAAA").unwrap().waypoint;
    assert_eq!((&*is.name, &*is.city), ("LOGAN CO", "LINCOLN"));
    assert!(is.has_services && is.is_towered);
    assert_eq!(is.point(), few.0[1].0);
    let beacon = index.beginning("IA").unwrap().waypoint;
    assert_eq!(beacon.point(), few.0[4].0);
}

#[test]
fn a_small_airport_has_no_tower_and_no_long_runway() {
    let small = |towered, longest_runway_ft| {
        let airport = NavPoint {
            towered,
            longest_runway_ft,
            ..point("KAAA", PointKind::Airport, 1.0)
        };
        Waypoint::of_the_database(&airport, &few()).is_small_airport()
    };
    assert!(small(false, Some(4_999.0)));
    assert!(!small(false, Some(5_000.0)));
    assert!(!small(true, Some(4_999.0)));
    assert!(!small(false, None));
}

/// A waypoint of the crew stands among those of the database, by its name and by how far it is.
#[test]
fn those_of_the_crew_are_found_with_the_others() {
    let few = few();
    let mut points = UserPoints::default();
    assert!(points.add(UserPoint {
        ident: ident("KAAA"),
        at: LatLon::new(4.0, 0.0),
        comment: Comment::new("OLD FARM").unwrap(),
        is_temporary: false,
    }));
    assert!(points.make(ident("K1"), LatLon::new(8.0, 0.0)));
    let index = Index::new(&points, &few, HERE);
    let own = index.beginning("K").unwrap();
    assert_eq!((&*own.waypoint.ident, own.has_others), ("K1", false));
    // Both have this name. The nearer one is shown.
    let both = index.beginning("KAAA").unwrap();
    assert_eq!((north(&both.waypoint), both.has_others), (3.0, true));
    let from_afar = Index::new(&points, &few, Some(LatLon::new(9.0, 0.0)));
    let both = from_afar.beginning("KAAA").unwrap();
    assert_eq!((north(&both.waypoint), both.has_others), (4.0, true));
    assert_eq!(both.waypoint.kind, PointKind::User);
    assert_eq!(&*both.waypoint.name, "OLD FARM");
    let all = |index: Index<'_>| {
        let all = index.duplicates(ident("KAAA"), 0, 0).unwrap();
        all.lines.iter().flatten().map(north).collect::<Vec<_>>()
    };
    assert_eq!(all(index), [3.0, 4.0]);
    assert_eq!(all(from_afar), [4.0, 3.0]);
}

/// Where nobody has given a database, those of the crew are found all the same.
#[test]
fn without_a_database_there_are_those_of_the_crew() {
    let mut points = UserPoints::default();
    assert!(points.make(ident("BARN"), LatLon::new(8.0, 0.0)));
    let index = Index::new(&points, &avionics_base::navdata::EmptyNavDb, None);
    let found = index.beginning("BA").unwrap();
    assert_eq!((&*found.waypoint.ident, found.has_others), ("BARN", false));
    assert_eq!(index.duplicates(ident("BARN"), 0, 0).unwrap().all, 1);
    assert_eq!(index.duplicates(ident("BAR"), 0, 0), None);
}

/// The window has four lines and follows the highlight, which stops at both ends.
#[test]
fn the_window_goes_over_all_that_have_one_name() {
    let beacon = |north| (point("IA", PointKind::Ndb, f64::from(north)), "");
    let (points, six) = (
        UserPoints::default(),
        Few((1..=6).rev().map(beacon).collect()),
    );
    let index = Index::new(&points, &six, HERE);
    let mut all = index.duplicates(ident("IA"), 0, 0).unwrap();
    assert_eq!(all.all, 6);
    let mut seen = Vec::new();
    for clicks in [0, 1, 2, 1, 1, 1, -2, -1, -100] {
        all = index.turned(&all, clicks).unwrap();
        let shown: String = all
            .lines
            .iter()
            .flatten()
            .map(|one| std::format!("{:.0}", north(one)))
            .collect();
        seen.push((shown, north(all.chosen().unwrap())));
    }
    let expected = [
        ("1234", 1.0),
        ("1234", 2.0),
        ("1234", 4.0),
        ("2345", 5.0),
        ("3456", 6.0),
        ("3456", 6.0),
        ("3456", 4.0),
        ("3456", 3.0),
        ("1234", 1.0),
    ];
    assert_eq!(seen, expected.map(|(shown, at)| (String::from(shown), at)));
}

/// The order stays as it was when the window came, however far the aircraft has flown.
#[test]
fn the_highlight_stays_on_its_waypoint_while_the_aircraft_moves() {
    let (points, few) = (UserPoints::default(), few());
    let all = Index::new(&points, &few, HERE);
    let all = all.duplicates(ident("IA"), 0, 0).unwrap();
    assert_eq!(north(all.chosen().unwrap()), 2.0);
    let later = Index::new(&points, &few, Some(LatLon::new(9.0, 0.0)));
    assert_eq!(later.turned(&all, 0), Some(all));
    let next = later.turned(&all, 1).unwrap();
    assert_eq!(north(next.chosen().unwrap()), 5.0);
}
