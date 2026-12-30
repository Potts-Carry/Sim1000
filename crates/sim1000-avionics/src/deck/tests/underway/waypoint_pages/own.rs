// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the waypoints of the crew: from what the place of one is told.

use avionics_base::navdata::NavDbError;

use super::*;
use crate::plan_work::PlanWindow;
use crate::setup::{North, PositionFormat};
use crate::softkeys::levels::Look;
use crate::user_page::{Cursor as OwnCursor, Field, Question, UserFault, UserPage};
use crate::user_points::{Radial, Reference, ReferenceKind, UserPoint};
use crate::waypoint::tests::few;

mod commented;
mod edited;
mod entered;
mod flown;
mod limits;
mod looked_for;
mod storage;

/// Where the VOR is from which a new waypoint is told: a degree to the north of the aircraft.
const TOP: LatLon = LatLon::new(1.0, 0.0);

impl Crew {
    /// Goes to the page and makes a waypoint of this name where the aircraft is.
    fn with_own(name: &str) -> Self {
        let mut crew = Self::new(&[]);
        crew.open_own();
        crew.work(&[Act::PushFms]);
        crew.make(name);
        crew
    }

    pub(super) fn open_own(&mut self) {
        self.work(&[]);
        for _ in 0..12 {
            if self.display().user.is_some() {
                return;
            }
            let has_group = self.display().waypoint.is_some();
            self.work(&[if has_group {
                Act::SmallFms(1)
            } else {
                Act::LargeFms(1)
            }]);
        }
        panic!("{}", self.display().title);
    }

    /// Makes one of this name of one letter, with the cursor on the name.
    pub(super) fn make(&mut self, name: &str) {
        self.work(&[Act::SmallFms(1)]);
        for _ in 0..40 {
            let entry = self.own().cursor.unwrap().entry.unwrap();
            if entry.letters[0] == name.as_bytes()[0] {
                break;
            }
            self.work(&[Act::SmallFms(1)]);
        }
        self.work(&[Act::Enter]);
        let asked = Question::Make(Ident::new(name).unwrap());
        assert_eq!(self.own().question, Some((asked, true)));
        self.work(&[Act::Enter]);
        assert_eq!(self.point().ident, *name);
    }

    fn own(&self) -> UserPage {
        self.display().user.unwrap()
    }

    fn own_cursor(&self) -> OwnCursor {
        self.own().cursor.unwrap()
    }

    /// The waypoint that the page shows, as it is stored.
    fn point(&self) -> UserPoint {
        let point = self.own().point.unwrap();
        assert_eq!(
            self.flight.deck.user_points().get(point.ident),
            Some(&point)
        );
        point
    }

    /// The radial and the distance, or the two radials, of its reference.
    fn told(&self) -> (Radial, u16) {
        match self.point().reference {
            Reference::Distance(Some(told)) => told,
            other => panic!("{other:?}"),
        }
    }

    /// Turns the large ring until the cursor stands on this field.
    fn go_to(&mut self, field: Field) {
        self.work(&[Act::LargeFms(-9)]);
        for _ in 0..9 {
            if self.own_cursor().field == field {
                return;
            }
            self.work(&[Act::LargeFms(1)]);
        }
        panic!("{field:?} {:?}", self.own());
    }

    /// Goes so many fields further on, to this one. What was entered is kept only among the fields of a reference.
    fn go(&mut self, clicks: i8, field: Field) {
        self.work(&[Act::LargeFms(clicks)]);
        assert_eq!(self.own_cursor().field, field);
    }

    /// Enters these figures in the field at the cursor, a sign too if it has one, and confirms them.
    fn figures(&mut self, figures: &str) {
        for (place, figure) in figures.chars().enumerate() {
            if place > 0 {
                self.work(&[Act::LargeFms(1)]);
            }
            for _ in 0..10 {
                // The entry begins with a click, and one round leads back to what stood there.
                let entry = self.own_cursor().number;
                if entry.and_then(|entry| entry.letters().nth(place)) == Some(figure) {
                    break;
                }
                self.work(&[Act::SmallFms(1)]);
            }
            let entry = self.own_cursor().number.unwrap();
            assert_eq!(entry.letters().nth(place), Some(figure), "{figures}");
        }
        self.work(&[Act::Enter]);
    }

    /// Enters this identifier in the window that the small ring opens, and confirms it.
    fn look_for(&mut self, ident: &str) {
        self.work(&[Act::SmallFms(1)]);
        for (place, letter) in ident.bytes().enumerate() {
            if place > 0 {
                self.work(&[Act::LargeFms(1)]);
            }
            for _ in 0..40 {
                if self.sought(place) == letter {
                    break;
                }
                self.work(&[Act::SmallFms(1)]);
            }
            assert_eq!(self.sought(place), letter, "{ident}");
        }
        self.work(&[Act::Enter]);
    }

    fn sought(&self, place: usize) -> u8 {
        match self.own().window {
            Some(PlanWindow::Entry { search, .. }) => search.ident.letters[place],
            other => panic!("{other:?}"),
        }
    }

    /// The softkeys, each with its slot and whether it can be pressed.
    fn keys(&self) -> Vec<(u8, &'static str, bool)> {
        let keys = (1..).zip(self.display().softkeys);
        let keys = keys.filter_map(|(slot, key)| Some((slot, key?)));
        keys.map(|(slot, key)| (slot, key.label, key.look != Look::Subdued))
            .collect()
    }

    fn press(&mut self, label: &str) {
        let slot = self.keys().iter().find(|key| key.1 == label).unwrap().0;
        self.work(&[Act::Softkey(slot)]);
    }

    /// How far to the east magnetic north is taken to lie at the VOR.
    fn set_east(&mut self, east: fn(LatLon) -> Option<f64>) {
        self.flight.deck.set_variation(Variation(east));
    }
}

/// Where this true course and way lead from the VOR.
fn from_top(course: f64, nm: f64) -> LatLon {
    TOP.moved(course, nm)
}

fn is_at(point: &UserPoint, at: LatLon) -> bool {
    point.at.distance_nm(at) < 0.01
}
