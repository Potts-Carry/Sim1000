// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! End-to-end checks for user waypoint creation failures on both displays via `Deck::step`.

use super::std::boxed::Box;
use super::std::format;

use avionics_base::memory::Ident;
use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{Message, Position, Range, Reading, Readings, UnitKind};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::{STEP, Time};

use super::{HERE, Whole, ident};
use crate::deck::{Deck, Hand};
use crate::plan_work::{PlanFault, PlanWindow};
use crate::softkeys::Display;
use crate::unit::Act;
use crate::user_page::{Question, UserFault};
use crate::user_points::{MOST, UserPoints};

fn full_points() -> UserPoints {
    let mut points = UserPoints::default();
    for number in 0..MOST {
        assert!(points.make(ident(&format!("P{number:03}")), HERE));
    }
    points
}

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

fn plan_window(deck: &Deck) -> Option<PlanWindow> {
    deck.flight_display()?.unit.shown().plan()?.window
}

/// [2: WPT-059, WPT-094, WPT-104]
#[test]
fn full_user_waypoint_list_shows_fault_on_both_displays() {
    let mut deck = Box::<Deck>::default();
    deck.take_user_points(&full_points());
    let mut now = Time::START;
    step_on(&mut deck, &mut now, Display::Flight, Act::FlightPlan);
    // PlanWork consumes the first click to open an empty entry, so 4 clicks yield 'C'.
    for act in [Act::SmallFms(4), Act::Enter, Act::Enter] {
        step_on(&mut deck, &mut now, Display::Flight, act);
    }
    assert_eq!(
        plan_window(&deck),
        Some(PlanWindow::Fault(PlanFault::UserPointsFull))
    );
    step_on(&mut deck, &mut now, Display::Flight, Act::Enter);
    assert_eq!(plan_window(&deck), None);

    let mut whole = Whole(*deck, now);
    whole.open();
    whole.step(24.0, Some(Act::PushFms));
    for act in [Act::SmallFms(3), Act::Enter, Act::Enter] {
        whole.step(24.0, Some(act));
    }
    assert_eq!(whole.page().unwrap().fault, Some(UserFault::Full));
    whole.step(24.0, Some(Act::Clear));
    assert_eq!(whole.page().unwrap().fault, None);
}

/// [2: WPT-094, WPT-104]
#[test]
fn concurrent_creation_on_other_display_shows_exists_fault() {
    let mut whole = Whole(Deck::default(), Time::START);
    whole.open();
    whole.step(24.0, Some(Act::PushFms));
    whole.step(24.0, Some(Act::SmallFms(3)));
    whole.step(24.0, Some(Act::Enter));
    assert_eq!(
        whole.page().unwrap().question,
        Some((Question::Make(ident("C")), true))
    );

    // PFD creates 'C' while MFD's confirmation is open.
    for act in [Act::FlightPlan, Act::SmallFms(4), Act::Enter, Act::Enter] {
        step_on(&mut whole.0, &mut whole.1, Display::Flight, act);
    }
    assert!(
        whole
            .0
            .user_points()
            .get(Ident::new("C").unwrap())
            .is_some()
    );

    // Confirming MFD now reports that it already exists, dismissed by ENT.
    whole.step(24.0, Some(Act::Enter));
    assert_eq!(whole.page().unwrap().fault, Some(UserFault::Exists));
    whole.step(24.0, Some(Act::Enter));
    assert_eq!(whole.page().unwrap().fault, None);

    // Symmetrically: PFD opens prompt for 'D', MFD creates 'D', PFD confirms -> fault dismissed by CLR.
    for act in [Act::SmallFms(5), Act::Enter] {
        step_on(&mut whole.0, &mut whole.1, Display::Flight, act);
    }
    for act in [Act::SmallFms(4), Act::Enter, Act::Enter] {
        whole.step(24.0, Some(act));
    }
    step_on(&mut whole.0, &mut whole.1, Display::Flight, Act::Enter);
    assert_eq!(
        plan_window(&whole.0),
        Some(PlanWindow::Fault(PlanFault::UserPointExists))
    );
    step_on(&mut whole.0, &mut whole.1, Display::Flight, Act::Clear);
    assert_eq!(plan_window(&whole.0), None);
}
