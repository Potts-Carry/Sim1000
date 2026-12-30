// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The crew points at a waypoint and looks at its page, or makes one where there is none.

use avionics_base::navdata::PointKind;

use super::super::marks::{Region, airport_and_plan, settle, step_on};
use super::*;
use crate::user_page::{UserFault, UserPage};
use crate::user_points::{Comment, Reference, UserPoint, UserPoints};

const ON: Display = Display::MultiFunction;
const MAP: &str = "Navigation Map";
const OWN: &str = "User WPT Information";

/// A crew that has the pointer so many pushes above the aircraft.
struct Crew {
    flight: Flight,
    region: Region,
}

impl Crew {
    fn new(ups: usize) -> Self {
        let (flight, region) = airport_and_plan();
        let mut crew = Self { flight, region };
        settle(&mut crew.flight, &crew.region, &[]);
        crew.work(&[Act::PushStick]);
        crew.work(&taps(UP, ups));
        crew
    }

    fn work(&mut self, acts: &[Act]) {
        step_on(&mut self.flight, &self.region, ON, acts);
    }

    fn title(&self) -> &'static str {
        self.flight.right().title
    }

    fn pointed(&self) -> Option<Pointed> {
        map(&self.flight, ON)?.pointer
    }

    fn under(&self) -> Option<(String, PointKind)> {
        let mark = self.pointed()?.under?;
        Some((mark.name.as_str().to_owned(), mark.sign.kind))
    }

    /// The waypoint of the page that is open.
    fn shown(&self) -> Option<String> {
        let page = self.flight.right();
        let of_database = page.waypoint.and_then(|page| page.waypoint);
        let of_crew = page.user.and_then(|page| page.point);
        let ident = of_database.map(|waypoint| waypoint.ident);
        let ident = ident.or(of_crew.map(|point| point.ident));
        ident.map(|ident| ident.as_str().to_owned())
    }

    fn own(&self) -> UserPage {
        self.flight.right().user.unwrap()
    }

    fn go_back(&self) -> Option<&'static str> {
        let row = self.flight.right().softkeys;
        row[10]
            .map(|key| key.label)
            .filter(|label| *label == "Go Back")
    }
}

/// The key that confirms opens the page of what the pointer points at. From there the softkey and both keys lead back to
/// the map, where the pointer still is.
///
/// [2: MAP-105] [2: MAP-305]
#[test]
fn the_page_of_a_waypoint_opens_and_leads_back() {
    use PointKind::{Airport, Fix, User, VisualPoint};
    for (ups, name, kind, title) in [
        (12, "LARGE", Airport, "Airport Information"),
        (16, "INT", Fix, "Intersection Information"),
        (19, "VRP", VisualPoint, "VRP Information"),
        (28, "OWN", User, OWN),
    ] {
        for back in [Act::Softkey(11), Act::Clear, Act::Enter] {
            let mut crew = Crew::new(ups);
            assert_eq!(crew.under(), Some((name.to_owned(), kind)));
            let before = crew.pointed().unwrap();
            assert_eq!(crew.go_back(), None);
            crew.work(&[Act::Enter]);
            crew.work(&[]);
            assert_eq!((crew.title(), crew.shown().as_deref()), (title, Some(name)));
            assert_eq!((crew.go_back(), crew.pointed()), (Some("Go Back"), None));
            crew.work(&[back]);
            assert_eq!(crew.title(), MAP);
            let after = crew.pointed().unwrap();
            assert_eq!((after.at, after.middle), (before.at, before.middle));
        }
    }
}

/// Both kinds of beacon have pages of their own.
///
/// [2: MAP-105]
#[test]
fn a_beacon_opens_its_own_page() {
    for (kind, name, title) in [
        (PointKind::Vor, "VOR", "VOR Information"),
        (PointKind::Ndb, "NDB", "NDB Information"),
    ] {
        let (flight, mut region) = airport_and_plan();
        region.navaids.retain(|mark| mark.point.kind == kind);
        let mut crew = Crew { flight, region };
        settle(&mut crew.flight, &crew.region, &[]);
        crew.work(&[Act::PushStick]);
        crew.work(&taps(UP, 14));
        (0..100).for_each(|_| crew.work(&[]));
        assert_eq!(crew.under(), Some((name.to_owned(), kind)));
        crew.work(&[Act::Enter]);
        crew.work(&[]);
        assert_eq!((crew.title(), crew.shown().as_deref()), (title, Some(name)));
    }
}

/// The page is a page like others: the knob leads away from it, after which there is no way back, and the pointer goes.
/// After a minute it goes too, and the way back is still there.
///
/// [2: MAP-305] [2: MAP-102, MAP-305 limit]
#[test]
fn the_way_back_ends_with_the_page() {
    let mut crew = Crew::new(16);
    crew.work(&[Act::Enter]);
    crew.work(&[Act::SmallFms(1)]);
    crew.work(&[Act::SmallFms(1)]);
    assert_ne!(crew.title(), "Intersection Information");
    assert_eq!(crew.go_back(), None);
    crew.work(&[Act::SmallFms(-1)]);
    assert_eq!(
        (crew.title(), crew.go_back()),
        ("Intersection Information", None)
    );
    let mut crew = Crew::new(16);
    crew.work(&[Act::Enter]);
    crew.flight.now = crew.flight.now.after(Duration::from_secs(61));
    crew.work(&[]);
    assert_eq!(crew.go_back(), Some("Go Back"));
    crew.work(&[Act::Softkey(11)]);
    assert_eq!((crew.title(), crew.pointed()), (MAP, None));
}

/// With the cursor on the page the keys belong to that.
///
/// [2: MAP-305]
#[test]
fn the_cursor_of_the_page_keeps_its_keys() {
    let mut crew = Crew::new(16);
    crew.work(&[Act::Enter]);
    crew.work(&[Act::PushFms]);
    crew.work(&[Act::Enter]);
    assert_eq!(crew.title(), "Intersection Information");
    crew.work(&[Act::PushFms]);
    crew.work(&[Act::Enter]);
    assert_eq!(crew.title(), MAP);
}

/// Where there is nothing under the pointer the crew makes a waypoint with that key. It has the first name that is free,
/// and its page is open, on which the crew can give it another one.
///
/// [2: WPT-090] [2: WPT-139]
#[test]
fn the_crew_makes_a_waypoint_at_the_pointer() {
    let mut crew = Crew::new(0);
    crew.work(&taps(RIGHT, 15));
    let there = crew.pointed().unwrap();
    assert_eq!(there.under, None);
    crew.work(&[Act::Enter]);
    assert_eq!(
        (crew.title(), crew.shown().as_deref()),
        (OWN, Some("MAP001"))
    );
    let made = crew.own().point.unwrap();
    assert_eq!((made.at, made.is_temporary), (there.at, false));
    assert_eq!(crew.flight.deck.user_points().get(made.ident), Some(&made));
    assert_eq!(crew.go_back(), Some("Go Back"));
    crew.work(&[Act::Enter]);
    assert_eq!(crew.title(), MAP);
    // It stands on the map now, and the pointer points at it.
    assert_eq!(crew.under(), Some(("MAP001".to_owned(), PointKind::User)));
    crew.work(&taps(RIGHT, 5));
    assert_eq!(crew.under(), None);
    crew.work(&[Act::Enter]);
    assert_eq!(crew.shown().as_deref(), Some("MAP002"));
    // The name can be changed there: the cursor stands on it, and the first letter becomes another one.
    crew.work(&[Act::PushFms]);
    assert!(crew.own().cursor.is_some());
}

/// When all the places or all the names are taken none is made, and the page says so. The key that confirms takes that
/// away before it leads back.
///
/// [2: WPT-139 limit]
#[test]
fn no_waypoint_is_made_where_there_is_no_room() {
    let named = |count: usize| std::format!("MAP{count:03}");
    let other = |count: usize| std::format!("A{count:03}");
    for fill in [
        &named as &dyn Fn(usize) -> String,
        &other as &dyn Fn(usize) -> String,
    ] {
        let mut crew = Crew::new(0);
        let points: &mut UserPoints = &mut crew.flight.deck.counted.points;
        for count in 1..=999 {
            let point = UserPoint {
                ident: Ident::new(&fill(count)).unwrap(),
                at: LatLon::new(60.0, 60.0),
                reference: Reference::Place,
                comment: Comment::EMPTY,
                is_temporary: false,
            };
            assert!(points.add(point));
        }
        crew.work(&taps(RIGHT, 15));
        crew.work(&[Act::Enter]);
        assert_eq!(
            (crew.title(), crew.own().fault),
            (OWN, Some(UserFault::Full))
        );
        assert_eq!(crew.flight.deck.user_points().all().len(), 1_000);
        crew.work(&[Act::Enter]);
        assert_eq!((crew.title(), crew.own().fault), (OWN, None));
        crew.work(&[Act::Enter]);
        assert_eq!(crew.title(), MAP);
    }
}

/// The key does what the crew has seen last. After the knob for the pages it belongs to the page, until the joystick
/// moves again.
///
/// [2: MAP-304]
#[test]
fn the_key_belongs_to_what_was_used_last() {
    let mut crew = Crew::new(16);
    crew.work(&[Act::PushFms]);
    crew.work(&[Act::Enter]);
    assert_eq!(crew.title(), MAP);
    assert!(crew.pointed().is_some());
    crew.work(&taps(UP, 0));
    crew.work(&[
        Act::TiltStick(Toward { right: 0, up: 0 }),
        Act::ReleaseStick,
    ]);
    crew.work(&[Act::Enter]);
    assert_eq!(crew.title(), "Intersection Information");
}

/// On each page with a map a waypoint is made, but on that where procedures are chosen. Neither is one made on a page
/// without a map, as that with the trip, nor on the inset map of the flight display, which has the pointer too.
///
/// [2: WPT-060]
#[test]
fn a_waypoint_is_made_on_every_map_but_two() {
    let count = |flight: &Flight| flight.deck.user_points().all().len();
    let point = |flight: &mut Flight, on| {
        let before = count(flight);
        flight.work_on(on, &[Act::PushStick]);
        flight.work_on(on, &taps(RIGHT, 30));
        flight.work_on(on, &[Act::Enter]);
        let made = count(flight) - before;
        assert_eq!(made, flight.deck.user_points().all().len() - before);
        made
    };
    let mut titles = Vec::new();
    for group in 0..6 {
        for page in 0..8 {
            let mut flight = with_both(&[&corner]);
            if group > 0 {
                flight.work_on(ON, &[Act::LargeFms(1), Act::LargeFms(group - 1)]);
            }
            if page > 0 {
                flight.work_on(ON, &[Act::SmallFms(1), Act::SmallFms(page - 1)]);
            }
            let title = flight.right().title;
            let has_map = map(&flight, ON).is_some();
            assert_eq!(point(&mut flight, ON), usize::from(has_map), "{title}");
            if has_map && !titles.contains(&title) {
                titles.push(title);
            }
        }
    }
    for title in [
        MAP,
        "Airport Information",
        OWN,
        "Active Flight Plan",
        "Nearest Airports",
    ] {
        assert!(titles.contains(&title), "{title} {titles:?}");
    }
    let mut flight = with_both(&[&corner]);
    flight.work_on(ON, &[Act::Procedures]);
    flight.work_on(ON, &[Act::LargeFms(5), Act::Enter]);
    assert!(flight.right().loading().is_some());
    assert!(map(&flight, ON).is_some());
    assert_eq!(point(&mut flight, ON), 0);
    let on = Display::Flight;
    assert_eq!(point(&mut flight, on), 0);
    assert!(pointed(&flight, on).is_some());
}
