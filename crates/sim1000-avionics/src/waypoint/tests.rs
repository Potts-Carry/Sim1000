// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::string::String;
use std::vec::Vec;

use avionics_base::navdata::{Airport, Count, Found as Went, NavDbError, Site, Usage};

use super::*;
use crate::user_points::{Comment, Reference};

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
                // That of the others is not known.
                fuel: point.towered.then_some(true),
                fuels: &[],
                runways: &[],
                frequencies: &[],
                time_zone: None,
            });
        }
        Ok(one.is_some())
    }

    fn nearest(
        &self,
        kind: PointKind,
        near: LatLon,
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Went, NavDbError> {
        Ok(self.give(near, most, |point| point.kind == kind, each))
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

    /// Also where the text is not at the beginning.
    fn searching(
        &self,
        text: &str,
        city: bool,
        near: LatLon,
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Went, NavDbError> {
        let has = |point: &NavPoint| {
            let mut all = self.0.iter();
            let of = all.find(|(one, _)| one == point);
            let city_of = of.map_or("", |(_, city)| city);
            let name = if city { city_of } else { &*point.name };
            let large = |text: &str| text.to_uppercase();
            large(name).contains(&large(text))
        };
        Ok(self.give(near, most, has, each))
    }
}

/// One that gives so many of what a search finds, and fails then.
pub(crate) struct Failing(pub(crate) Few, pub(crate) usize, pub(crate) NavDbError);

impl NavDb for Failing {
    fn named(
        &self,
        ident: &str,
        near: LatLon,
        _most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Went, NavDbError> {
        self.0.named(ident, near, self.1, each).and(Err(self.2))
    }

    fn starting_with(
        &self,
        prefix: &str,
        near: LatLon,
        _most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Went, NavDbError> {
        self.0
            .starting_with(prefix, near, self.1, each)
            .and(Err(self.2))
    }

    fn airport(&self, ident: &str, take: &mut dyn FnMut(&Airport<'_>)) -> Result<bool, NavDbError> {
        self.0.airport(ident, take)
    }

    fn searching(
        &self,
        text: &str,
        city: bool,
        near: LatLon,
        _most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Went, NavDbError> {
        self.0
            .searching(text, city, near, self.1, each)
            .and(Err(self.2))
    }
}

/// One of whose entries one cannot be read, whatever is looked for.
pub(crate) struct Lacking(pub(crate) Few);

impl NavDb for Lacking {
    fn named(
        &self,
        ident: &str,
        near: LatLon,
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Went, NavDbError> {
        self.0.named(ident, near, most, each).map(less_one)
    }

    fn airport(&self, ident: &str, take: &mut dyn FnMut(&Airport<'_>)) -> Result<bool, NavDbError> {
        self.0.airport(ident, take)
    }

    fn searching(
        &self,
        text: &str,
        city: bool,
        near: LatLon,
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Went, NavDbError> {
        self.0.searching(text, city, near, most, each).map(less_one)
    }
}

fn less_one(went: Went) -> Went {
    Went {
        left_out: 1,
        ..went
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
    // Whether this one has services is not known.
    assert!(!index.beginning("KAAO").unwrap().waypoint.has_services);
}

/// The first that it gives is the nearest and not the first of the alphabet, and more of one name can follow.
#[test]
fn a_database_that_fails_meanwhile_has_told_nothing() {
    let points = UserPoints::default();
    let mut with_own = UserPoints::default();
    assert!(with_own.make(ident("KAAO"), LatLon::new(8.0, 0.0)));
    for given in 0..4 {
        let failing = Failing(few(), given, NavDbError::Unreadable);
        let index = Index::new(&points, &failing, HERE);
        assert_eq!(index.beginning("K"), None);
        assert_eq!(index.exactly(ident("IA")), None);
        assert_eq!(index.duplicates(ident("KAAO"), 0, 0), None);
        // The crew has its own all the same.
        let index = Index::new(&with_own, &failing, HERE);
        assert_eq!(north(&index.beginning("K").unwrap().waypoint), 8.0);
        let alone = index.exactly(ident("KAAO")).unwrap();
        assert_eq!((north(&alone.waypoint), alone.has_others), (8.0, false));
    }
}

/// Where no data is installed, or none for the place, there is nothing that it could keep to itself.
#[test]
fn only_a_database_that_was_read_says_that_there_is_none() {
    let points = UserPoints::default();
    let failing = |error| Failing(few(), 0, error);
    let may_have = |database: &dyn NavDb| {
        let index = Index::new(&points, database, HERE);
        index.confirm(ident("KX"), None) == Confirmed::Unreadable
    };
    assert!(!may_have(&few()));
    assert!(may_have(&Lacking(few())));
    for (error, is_unsure) in [
        (NavDbError::Missing, false),
        (NavDbError::NotCovered, false),
        (NavDbError::Unreadable, true),
        (NavDbError::TooLong, true),
        (NavDbError::OtherEdition, true),
    ] {
        assert_eq!(may_have(&failing(error)), is_unsure, "{error:?}");
    }
}

#[test]
fn what_no_flight_plan_leads_over_is_not_found() {
    let points = UserPoints::default();
    for (kind, is_found) in [
        (PointKind::Vor, true),
        (PointKind::Fix, true),
        (PointKind::VisualPoint, true),
        (PointKind::Runway, false),
        (PointKind::City, false),
        (PointKind::Centre, false),
        (PointKind::FlightService, false),
    ] {
        let one = Few(std::vec![(point("XA", kind, 1.0), "")]);
        let index = Index::new(&points, &one, HERE);
        assert_eq!(index.beginning("X").is_some(), is_found, "{kind:?}");
        assert_eq!(index.exactly(ident("XA")).is_some(), is_found, "{kind:?}");
    }
}

/// Before the aircraft knows where it is, the order is that from one place too.
#[test]
fn without_a_position_the_order_is_always_the_same() {
    let (points, few) = (UserPoints::default(), few());
    let nowhere = Index::new(&points, &few, None);
    let all = nowhere.duplicates(ident("IA"), 0, 0).unwrap();
    let all: Vec<_> = all.lines.iter().flatten().map(north).collect();
    assert_eq!(all, [2.0, 5.0, 9.0]);
    let one = nowhere.exactly(ident("IA")).unwrap();
    assert_eq!((north(&one.waypoint), one.has_others), (2.0, true));
}

#[test]
fn a_small_airport_has_no_tower_and_no_long_runway() {
    let small = |towered, longest_runway_ft| {
        let airport = NavPoint {
            towered,
            longest_runway_ft,
            ..point("KAAA", PointKind::Airport, 1.0)
        };
        Waypoint::of_the_database(&airport, &few()).sign().is_small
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
        reference: Reference::Place,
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

/// Fewer are left than when the window came, down to one of the crew. The last of them is highlighted.
#[test]
fn a_list_that_has_become_shorter_shows_its_end() {
    let beacon = |north| (point("IA", PointKind::Ndb, f64::from(north)), "");
    let some = |last: i32| Few((1..=last).map(beacon).collect());
    let points = UserPoints::default();
    let six = some(6);
    let index = Index::new(&points, &six, HERE);
    let all = index.duplicates(ident("IA"), 5, 0).unwrap();
    let five = some(5);
    let index = Index::new(&points, &five, HERE);
    let left = index.turned(&all, 0).unwrap();
    assert_eq!((left.all, left.selected, left.above), (5, 4, 2));
    let norths: Vec<_> = left.lines.iter().flatten().map(north).collect();
    assert_eq!(norths, [3.0, 4.0, 5.0]);
    // The last one is another now, and the crew has not seen it highlighted.
    assert_eq!(index.confirm_of(&all), Confirmed::Several(left));
}
