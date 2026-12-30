// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew looks up while the place is reckoned: the way there goes by that place, and is told as such.

use std::vec;

use avionics_base::navdata::NavPoint;

use super::*;
use crate::nearest_page;
use crate::pages::Group;
use crate::waypoint::tests::{Few, few, point};
use crate::waypoint_page::Sort;

/// How far it is by a way that is reckoned.
fn reckoned(way: Placed<Ahead>) -> f64 {
    let Placed::Reckoned(ahead) = way else {
        panic!("{way:?}");
    };
    assert!(ahead.bearing.is_some());
    ahead.distance_nm.unwrap()
}

impl Trip {
    /// Lost for a minute, with these points in the database.
    fn lost(points: Vec<(NavPoint, &'static str)>) -> Self {
        let mut trip = Self::new();
        trip.database = Box::leak(Box::new(Few(points)));
        trip.lose(Receiver::Empty);
        trip.go_for(60);
        trip
    }

    /// What is `left` to a point that far north on its way.
    fn is_so_far(&self, north_deg: f64, left: f64) {
        let Placed::Reckoned(ahead) = self.ahead() else {
            panic!("{:?}", self.ahead());
        };
        let to_goal = LatLon::new(north_deg, 0.0).distance_nm(self.goal());
        let want = ahead.distance_nm.unwrap() - to_goal;
        assert!((left - want.abs()).abs() < 0.02, "{left}, not {want}");
    }
}

/// Two of one name lie on both sides of the aircraft, and the one that is behind it is nearer to where there is
/// neither latitude nor longitude.
fn two_of_one_name() -> Vec<(NavPoint, &'static str)> {
    let at = |north| (point("IA", PointKind::Ndb, north), "");
    vec![at(0.5), at(1.5)]
}

/// [2: MAP-240]
#[test]
fn the_window_for_a_direct_course_goes_by_the_reckoned_place() {
    for on in Display::ALL {
        let mut trip = Trip::lost(two_of_one_name());
        trip.work(ONE_STEP, on, &[Act::DirectTo, Act::SmallFms(1)]);
        trip.work(ONE_STEP, on, &[Act::SmallFms(9)]);
        let window = match on {
            Display::Flight => {
                let unit = trip.deck.flight_display().unwrap().unit;
                unit.shown().direct().copied()
            }
            Display::MultiFunction => {
                let unit = trip.deck.multi_function_display().unwrap().unit;
                unit.shown().direct().copied()
            }
        };
        let window = window.unwrap();
        let found = window.found.unwrap();
        // The nearest one comes first.
        assert_eq!((found.waypoint.at.lat_deg, found.has_others), (1.5, true));
        trip.is_so_far(1.5, reckoned(window.way));
    }
}

#[test]
fn the_page_of_a_waypoint_goes_by_the_reckoned_place() {
    let mut points = few().0;
    points.push((point("VRPTT", PointKind::VisualPoint, 1.5), ""));
    let mut trip = Trip::lost(points);
    let on = Display::MultiFunction;
    let page = |trip: &Trip| {
        let unit = trip.deck.multi_function_display().unwrap().unit;
        *unit.shown()
    };
    while page(&trip).group != Group::Waypoint {
        trip.work(ONE_STEP, on, &[Act::LargeFms(1)]);
    }
    while page(&trip).waypoint.map(|page| page.sort) != Some(Sort::VisualPoint) {
        trip.work(ONE_STEP, on, &[Act::SmallFms(1)]);
    }
    trip.work(ONE_STEP, on, &[Act::PushFms]);
    trip.work(ONE_STEP, on, &[Act::SmallFms(22)]);
    trip.work(ONE_STEP, on, &[Act::Enter]);
    let page = page(&trip).waypoint.unwrap();
    assert_eq!(page.waypoint.unwrap().ident.as_str(), "VRPTT");
    trip.is_so_far(1.5, reckoned(page.way));
}

/// Each list of the nearest goes by the reckoned place, and says that it does.
///
/// [2: MAP-229 normal]
#[test]
fn the_pages_of_the_nearest_go_by_the_reckoned_place() {
    use nearest_page::Sort::{Ndbs, VisualPoints, Vors};
    let on = Display::MultiFunction;
    let mut points = two_of_one_name();
    points.push((point("VRPTT", PointKind::VisualPoint, 1.5), ""));
    points.push((point("TOP", PointKind::Vor, 1.5), ""));
    let mut trip = Trip::new();
    trip.database = Box::leak(Box::new(Few(points)));
    let page = |trip: &Trip| {
        let unit = trip.deck.multi_function_display().unwrap().unit;
        *unit.shown()
    };
    while page(&trip).group != Group::Nearest {
        trip.work(ONE_STEP, on, &[Act::LargeFms(1)]);
    }
    trip.lose(Receiver::Empty);
    trip.go_for(60);
    for sort in [Ndbs, Vors, VisualPoints] {
        while page(&trip)
            .nearest
            .and_then(|page| page.waypoints().map(|page| page.sort))
            != Some(sort)
        {
            trip.work(ONE_STEP, on, &[Act::SmallFms(1)]);
        }
        let list = page(&trip).nearest.unwrap().waypoints().unwrap().list;
        assert!(list.is_reckoned, "{sort:?}");
        let first = list.lines.unwrap()[0].unwrap();
        trip.is_so_far(1.5, first.way.distance_nm.unwrap());
    }
}
