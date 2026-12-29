// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew writes about a plan.

use std::format;

use super::changed::{A, EDIT, NEW, NEW_POINT};
use super::*;
use crate::plan_comment::{CommentEntry, LETTERS};

/// From the active leg, or from the line for a new waypoint, to the name of the plan.
pub(super) const UP: Act = Act::LargeFms(-20);
/// Writes "GO" over what is there.
pub(super) const GO: [Act; 5] = [
    Act::SmallFms(1),
    Act::SmallFms(7),
    Act::LargeFms(1),
    Act::SmallFms(15),
    Act::Enter,
];

impl Flight {
    /// The name on this display with the cursor there, if it stands there.
    pub(super) fn named(&self, on: Display) -> (String, Option<Option<CommentEntry>>) {
        let (name, cursor) = match on {
            Display::Flight => (self.left().name, self.left().on_name),
            Display::MultiFunction => {
                let list = self.right().plan.unwrap();
                (list.name, list.on_name)
            }
        };
        let comment = name.comment.as_str().to_owned();
        (comment, cursor.map(|cursor| cursor.entry))
    }

    /// The comments in the list of the stored plans.
    fn comments(&self) -> Vec<String> {
        let lines = self.catalogue().lines;
        let names = lines.iter().flatten();
        names.map(|name| name.comment.as_str().to_owned()).collect()
    }

    /// Opens the active plan on this display, with the cursor on its name.
    fn reach_the_name(&mut self, on: Display) {
        self.work_on(on, &[Act::FlightPlan]);
        if on == OTHER_SIDE {
            self.work_on(on, &[Act::PushFms]);
        }
        self.work_on(on, &[UP]);
        assert_eq!(self.named(on).1, Some(None));
    }
}

/// [2: FPL-219]
#[test]
fn the_crew_writes_about_the_active_plan_on_both_displays() {
    for on in BOTH {
        let mut flight = Flight::new(&[&corner]);
        flight.reach_the_name(on);
        // The first click opens the comment, and the ring goes round from the blank.
        flight.work_on(on, &GO[..4]);
        let entry = flight.named(on).1.flatten().unwrap();
        assert_eq!((entry.written().trim_end(), entry.place), ("GO", 1));
        assert_eq!(entry.written().len(), LETTERS);
        assert_eq!(flight.named(on).0, "");
        flight.work_on(on, &[Act::Enter]);
        assert_eq!(flight.named(on), ("GO".to_owned(), Some(None)));
        // What this display does itself is no news to it.
        assert_eq!(flight.window(on), None);
        // The route is not touched, and the plan is flown on.
        assert_eq!(flight.deck.navigation().plan().legs().len(), 4);
        // It goes with the plan into the memory, and with that back.
        assert!(flight.choose(on, "Store Flight Plan"));
        flight.work_on(on, &[Act::Enter]);
        assert_eq!(flight.stored.name(0).unwrap().comment.as_str(), "GO");
        assert!(flight.choose(on, "Delete Flight Plan"));
        flight.work_on(on, &[Act::Enter]);
        assert_eq!(flight.named(on).0, "");
        assert_eq!(flight.stored.name(0).unwrap().comment.as_str(), "GO");
    }
}

/// [2: FPL-219]
#[test]
fn the_crew_writes_about_a_stored_plan() {
    let mut flight = with_three();
    flight.set_up(&[Act::PushFms, Act::LargeFms(1), EDIT, Act::LargeFms(1)]);
    assert_eq!(flight.named(OTHER_SIDE), (String::new(), Some(None)));
    flight.set_up(&GO);
    assert_eq!(flight.named(OTHER_SIDE), ("GO".to_owned(), Some(None)));
    flight.set_up(&[Act::PushFms, Act::PushFms]);
    assert_eq!(flight.comments(), ["", "GO", ""]);
    // A copy has it too, and so has the active plan that takes the place of the other.
    flight.set_up(&[Act::Softkey(8), Act::Enter]);
    assert_eq!(flight.comments(), ["", "GO", "", "GO"]);
    flight.set_up(&[Act::Softkey(5), Act::Enter, Act::FlightPlan]);
    flight.set_up(&[Act::FlightPlan]);
    assert_eq!(flight.named(OTHER_SIDE).0, "GO");
    // It opens with what is there, and an empty one takes the name back.
    flight.set_up(&[Act::SmallFms(2), Act::PushFms, EDIT, Act::LargeFms(1)]);
    let clear = [
        Act::SmallFms(-8),
        Act::LargeFms(1),
        Act::SmallFms(-15),
        Act::Enter,
    ];
    flight.set_up(&clear);
    assert_eq!(flight.named(OTHER_SIDE).0, "");
    flight.set_up(&[Act::PushFms, Act::PushFms]);
    assert_eq!(flight.comments(), ["", "", "", "GO"]);
}

/// [2: FPL-236]
#[test]
fn a_comment_that_is_not_confirmed_is_lost() {
    for on in BOTH {
        for refuse in [Act::Clear, Act::PushFms, Act::Menu] {
            let mut flight = Flight::new(&[&corner]);
            flight.reach_the_name(on);
            flight.work_on(on, &GO);
            flight.work_on(on, &[Act::SmallFms(1), Act::SmallFms(1), refuse]);
            flight.work_on(on, &[Act::ClearReleased]);
            assert_eq!(flight.deck.counted.plan.comment().as_str(), "GO");
            let (comment, cursor) = flight.named(on);
            assert_eq!(comment, "GO");
            match (on, refuse) {
                // The cursor of the page goes too. That of the window has nothing to do with the push.
                (OTHER_SIDE, Act::PushFms) => assert_eq!(cursor, None),
                (_, Act::PushFms) => assert!(cursor.flatten().is_some()),
                _ => assert_eq!(cursor, Some(None)),
            }
        }
    }
}

/// [2: FPL-236 limit]
#[test]
fn a_comment_has_twenty_five_letters_and_blanks_between_them() {
    let mut flight = with_three();
    flight.set_up(&[Act::PushFms, EDIT, Act::LargeFms(1), Act::SmallFms(2)]);
    flight.set_up(&[Act::LargeFms(2), Act::SmallFms(-1), Act::LargeFms(120)]);
    let entry = flight.named(OTHER_SIDE).1.flatten().unwrap();
    assert_eq!(entry.place, 24);
    flight.set_up(&[Act::SmallFms(3), Act::Enter]);
    let written = format!("A 9{}C", " ".repeat(21));
    assert_eq!(flight.named(OTHER_SIDE).0, written);
    flight.set_up(&[Act::PushFms, Act::PushFms]);
    assert_eq!(flight.comments()[0], written);
}

/// A blank plan has no name in the list, and shows what is written about it all the same.
///
/// [2: FPL-219 limit]
#[test]
fn the_comment_on_a_blank_plan_is_there_before_its_first_point() {
    let mut flight = with_three().with_own();
    flight.set_up(&[NEW, Act::LargeFms(1)]);
    flight.set_up(&GO);
    assert_eq!(flight.named(OTHER_SIDE), ("GO".to_owned(), Some(None)));
    assert_eq!(flight.stored.used(), 3);
    flight.set_up(&[NEW_POINT, Act::SmallFms(A), Act::Enter]);
    assert_eq!(flight.named(OTHER_SIDE).0, "GO");
    flight.set_up(&[Act::PushFms, Act::PushFms]);
    assert_eq!(flight.comments(), ["", "", "", "GO"]);
}

/// The other display learns of it as of every change.
#[test]
fn both_displays_show_the_comment_and_one_that_is_at_work_is_told() {
    let mut flight = Flight::new(&[&corner]);
    flight.work_on(
        OTHER_SIDE,
        &[Act::FlightPlan, Act::PushFms, Act::SmallFms(1)],
    );
    flight.reach_the_name(Display::Flight);
    flight.work_on(Display::Flight, &GO);
    assert_eq!(flight.named(OTHER_SIDE).0, "GO");
    assert_eq!(flight.window(OTHER_SIDE), Some(PlanWindow::Modified));
    assert_eq!(flight.window(Display::Flight), None);
}
