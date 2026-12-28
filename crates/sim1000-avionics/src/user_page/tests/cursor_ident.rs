// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Verifies the User Waypoint List cursor stays pinned to the waypoint identifier across concurrent edits.

use super::std::boxed::Box;
use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{Message, Position, Range, Reading, Readings, UnitKind};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::{STEP, Time};

use super::{HERE, Whole, ident};
use crate::deck::{Deck, Hand};
use crate::softkeys::Display;
use crate::unit::Act;
use crate::user_page::Field;
use crate::user_points::UserPoints;

fn step_on(deck: &mut Deck, now: &mut Time, on: Display, act: Act) {
    *now = now.after(STEP);
    let position = [Message::measured(
        *now,
        UnitKind::SatelliteReceiver,
        1,
        Position {
            latitude: Reading::measured(HERE.lat_deg, Range::new(-90.0, 90.0).unwrap()),
            longitude: Reading::measured(HERE.lon_deg, Range::new(-180.0, 180.0).unwrap()),
            ..Position::default()
        },
    )];
    let readings = Readings {
        position: &position,
        ..Readings::NONE
    };
    let hand = [Hand { on, act }];
    let handed = HandedOver::new(Events::new().last(), &readings);
    deck.step(*now, handed, &hand, &EmptyNavDb).unwrap();
}

#[test]
fn list_cursor_tracks_waypoint_ident_when_other_display_inserts_or_deletes_before_it() {
    let mut points = UserPoints::default();
    for name in ["B", "M", "Z"] {
        assert!(points.make(ident(name), HERE));
    }
    let mut deck = Box::<Deck>::default();
    deck.take_user_points(&points);
    let mut whole = Whole(*deck, Time::START);
    whole.open();
    whole.step(24.0, Some(Act::PushFms));
    // Name (0) -> Temporary (1) -> Listed(0)="B" (2) -> Listed(1)="M" (3).
    whole.step(24.0, Some(Act::LargeFms(3)));
    assert_eq!(whole.page().unwrap().point.unwrap().ident, ident("M"));

    // PFD creates "A" alphabetically before "M".
    for act in [Act::FlightPlan, Act::SmallFms(2), Act::Enter, Act::Enter] {
        step_on(&mut whole.0, &mut whole.1, Display::Flight, act);
    }
    let page = whole.page().unwrap();
    assert_eq!(page.point.unwrap().ident, ident("M"));
    assert_eq!(page.cursor.unwrap().field, Field::Listed(2));

    // Delete "M" itself while the cursor stands on it -> settles cleanly on neighbor "Z" (index 2).
    whole.step(24.0, Some(Act::Clear));
    whole.step(24.0, Some(Act::Enter));
    let page = whole.page().unwrap();
    assert_eq!(page.point.unwrap().ident, ident("Z"));
    assert_eq!(page.cursor.unwrap().field, Field::Listed(2));
}
