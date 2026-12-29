// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::string::String;

use avionics_base::earth::LatLon;
use avionics_base::navdata::{Found as Went, NavDb};

use super::*;
use crate::user_points::UserPoints;
use crate::waypoint::tests::{Few, point};

/// From the blank to each of these letters.
const C: i8 = 3;
const L: i8 = 12;

/// Airports with their identifier, facility, city and how far north they are.
fn airports() -> Few {
    let all = [
        ("KLNK", "Lincoln", "Lincoln", 6.0),
        ("KAAA", "Logan Co", "LINCOLN", 3.0),
        ("KLWV", "Lawrenceville", "Lawrenceville", 1.0),
        ("KLOL", "Logan Co", "Logan", 2.0),
        ("KLOT", "Lewis", "Chicago", 5.0),
        ("KORD", "O'Hare", "Chicago", 4.0),
    ];
    let one = |(ident, name, city, north): (_, _, &'static str, _)| {
        let airport = NavPoint {
            name: PlaceName::new(name).unwrap(),
            ..point(ident, PointKind::Airport, north)
        };
        (airport, city)
    };
    Few(all.into_iter().map(one).collect())
}

/// An entry with the aircraft at the equator.
struct Tried {
    database: Few,
    points: UserPoints,
    search: Search,
    found: Option<Found>,
    here: Option<LatLon>,
}

impl Tried {
    fn new() -> Self {
        Self {
            database: airports(),
            points: UserPoints::default(),
            search: Search::of(Entry::of(None)),
            found: None,
            here: Some(LatLon::new(0.0, 0.0)),
        }
    }

    fn large(&mut self, clicks: i8) {
        self.search.go(clicks, self.found.as_ref());
    }

    /// Turns the small ring, and gives what is entered of a name and the waypoint found.
    fn small(&mut self, clicks: i8) -> (String, Option<String>) {
        let index = Index::new(&self.points, &self.database, self.here);
        self.found = self.search.turn(clicks, index);
        self.shown()
    }

    fn shown(&self) -> (String, Option<String>) {
        let ident = |found: Found| String::from(&*found.waypoint.ident);
        (String::from(&*self.search.words), self.found.map(ident))
    }
}

fn is(words: &str, ident: &str) -> (String, Option<String>) {
    (words.into(), Some(ident.into()))
}

/// The first in the alphabet comes, and the other two fields have what belongs to it.
///
/// [2: WPT-002]
#[test]
fn a_waypoint_is_found_by_its_facility_and_by_its_city() {
    let mut tried = Tried::new();
    // Nothing is entered, so the ring goes straight on to the next field.
    tried.large(1);
    assert_eq!(tried.search.field, Field::Facility);
    assert_eq!(tried.small(L), is("L", "KLWV"));
    assert_eq!(&*tried.search.ident.ident(), "KLWV");
    assert!(!tried.search.is_by_ident());
    // The next letter is there already. From A to O, the second letter of Logan.
    tried.large(1);
    assert_eq!(tried.shown(), is("La", "KLWV"));
    assert_eq!(tried.small(14), is("LO", "KLOL"));
    // By the city, of which the first in the alphabet is Lawrenceville again.
    tried.large(-3);
    assert_eq!(
        (tried.search.field, tried.search.words.len()),
        (Field::Ident, 0)
    );
    tried.large(6);
    tried.large(2);
    assert_eq!(tried.search.field, Field::City);
    assert_eq!(tried.small(C), is("C", "KORD"));
    assert_eq!(
        tried.found.unwrap().waypoint.city,
        PlaceName::new("Chicago").unwrap()
    );
    // The other one there, and then a letter with which nothing in the database begins.
    assert_eq!(tried.small(1), is("C", "KLOT"));
    assert_eq!(tried.small(1), ("D".into(), None));
    assert!(tried.search.ident.ident().is_empty());
}

/// The nearest comes first, and the letter changes only behind the last one.
///
/// [2: WPT-008]
#[test]
fn the_small_ring_goes_through_those_with_the_same_name() {
    let mut tried = Tried::new();
    tried.large(1);
    tried.small(L);
    tried.large(1);
    assert_eq!(tried.small(14), is("LO", "KLOL"));
    assert_eq!(tried.small(1), is("LO", "KAAA"));
    assert_eq!(tried.small(-1), is("LO", "KLOL"));
    assert_eq!(tried.small(2), ("LP".into(), None));
    assert_eq!(tried.small(-1), is("LO", "KLOL"));
    assert_eq!(tried.small(-1), ("LN".into(), None));
    // In the city, small letters and large ones are the same: Lincoln has two.
    tried.large(4);
    assert_eq!(tried.search.field, Field::City);
    tried.small(L);
    tried.large(1);
    assert_eq!(tried.small(8), is("LI", "KAAA"));
    assert_eq!(tried.small(1), is("LI", "KLNK"));
    assert_eq!(tried.small(1), ("LJ".into(), None));
}

/// The aircraft passes between them, or nobody knows any more where it is, while the crew turns the ring. Each of
/// them comes, and none twice.
///
/// [2: WPT-008 failure]
#[test]
fn those_with_the_same_name_keep_their_places() {
    for elsewhere in [Some(LatLon::new(6.0, 0.0)), None] {
        let mut tried = Tried::new();
        // South, north and far have one city.
        let one = |(ident, north)| (point(ident, PointKind::Airport, north), "Lyon");
        tried.database = Few([("KSOU", 1.0), ("KNOR", 3.0), ("KFAR", 5.0)]
            .map(one)
            .into());
        tried.here = Some(LatLon::new(1.5, 0.0));
        tried.large(2);
        assert_eq!(tried.small(L), is("L", "KSOU"));
        tried.here = elsewhere;
        assert_eq!(tried.small(1), is("L", "KNOR"));
        assert_eq!(tried.small(1), is("L", "KFAR"));
        assert_eq!(tried.small(-1), is("L", "KNOR"));
        // Another letter counts from where the aircraft is then.
        tried.small(-2);
        let nearest = if elsewhere.is_some() { "KFAR" } else { "KSOU" };
        assert_eq!(tried.small(1), is("L", nearest));
    }
}

/// The letters are taken over as the database writes them, also those that the ring does not have.
#[test]
fn a_name_with_other_letters_is_gone_along() {
    let mut tried = Tried::new();
    let city = |ident, city| (point(ident, PointKind::Airport, 1.0), city);
    tried.database = Few(std::vec![
        city("SBSP", "S\u{e3}o Paulo"),
        city("SBSV", "S\u{e3}o Vicente"),
    ]);
    tried.large(2);
    assert_eq!(tried.small(19), is("S", "SBSP"));
    tried.large(1);
    assert_eq!(tried.shown(), is("S\u{e3}", "SBSP"));
    tried.large(3);
    assert_eq!(tried.shown(), is("S\u{e3}o P", "SBSP"));
    assert_eq!(tried.small(6), is("S\u{e3}o V", "SBSV"));
    tried.large(-3);
    assert_eq!(tried.shown(), is("S\u{e3}", "SBSV"));
}

/// Fewer letters can have another first name than the one that is shown.
#[test]
fn a_letter_taken_back_is_chosen_anew() {
    let mut tried = Tried::new();
    tried.large(1);
    tried.small(L);
    tried.large(1);
    tried.small(14);
    tried.large(-1);
    assert_eq!(tried.shown(), is("L", "KLOL"));
    assert_eq!(tried.small(1), ("M".into(), None));
    assert_eq!(tried.small(-1), is("L", "KLWV"));
}

/// The large ring stops with the last letter of the city.
#[test]
fn the_large_ring_goes_along_the_letters_and_from_field_to_field() {
    let mut tried = Tried::new();
    tried.large(-1);
    assert_eq!(tried.search.field, Field::Ident);
    // K brings KAAA, and the blank behind that ends it.
    tried.small(11);
    tried.large(4);
    assert_eq!(
        (tried.search.field, tried.search.ident.place),
        (Field::Ident, 4)
    );
    tried.large(1);
    assert_eq!(tried.search.field, Field::Facility);
    assert!(tried.search.is_by_ident());
    tried.large(100);
    assert_eq!(
        (tried.search.field, tried.search.words.len()),
        (Field::City, 0)
    );
    assert!(tried.search.is_by_ident());
    tried.small(L);
    tried.large(100);
    assert_eq!(&*tried.search.words, "Lawrenceville");
    tried.large(-13);
    assert_eq!(
        (tried.search.field, tried.search.words.len()),
        (Field::City, 0)
    );
    tried.large(-1);
    assert_eq!(tried.search.field, Field::Facility);
}

/// A city or a runway is no waypoint, though its name is the first.
#[test]
fn what_is_no_waypoint_is_not_found_by_its_name() {
    let mut tried = Tried::new();
    let city = NavPoint {
        name: PlaceName::new("La").unwrap(),
        ..point("LA", PointKind::City, 0.1)
    };
    tried.database.0.push((city, ""));
    tried.large(1);
    assert_eq!(tried.small(L), is("L", "KLWV"));
}

/// The record of an airport that cannot be read may be that of the city which is looked for.
#[test]
fn an_airport_that_cannot_be_read_hides_its_city() {
    struct Torn(Few);
    impl NavDb for Torn {
        fn searching(
            &self,
            text: &str,
            city: bool,
            near: LatLon,
            most: usize,
            each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
        ) -> Result<Went, NavDbError> {
            self.0.searching(text, city, near, most, each)
        }
        fn airport(
            &self,
            ident: &str,
            take: &mut dyn FnMut(&Airport<'_>),
        ) -> Result<bool, NavDbError> {
            if ident == "KLOT" {
                return Err(NavDbError::Unreadable);
            }
            self.0.airport(ident, take)
        }
    }
    let (torn, points) = (Torn(airports()), UserPoints::default());
    let index = Index::new(&points, &torn, Some(LatLon::new(0.0, 0.0)));
    let mut search = Search::of(Entry::of(None));
    search.go(2, None);
    assert_eq!(search.turn(C, index), None);
    assert!(search.may_be_there(index));
    let lincoln = search.turn(L - C, index).unwrap();
    assert_eq!(&*lincoln.waypoint.ident, "KLWV");
    assert!(!search.may_be_there(index));
}
