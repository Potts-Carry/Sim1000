// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the checklists, worked by hand.

use super::*;
use crate::checklist_page::{ChecklistPage, Selected};
use crate::checklists::tests::some;
use crate::pages::Group;
use crate::softkeys::levels::Look;

/// The softkeys of the page, by their slots, and that which leads to it.
const CHECK: u8 = 6;
const EXIT: u8 = 11;
const EMERGENCY: u8 = 12;
const CHECKLIST: u8 = 12;

/// A flight whose aircraft has checklists.
fn with_lists() -> Flight {
    let mut flight = Flight::new(&[&two_points]);
    flight.checklists = Some(Box::new(some()));
    flight.step();
    flight
}

impl Flight {
    fn checklist(&self) -> ChecklistPage {
        self.right().checklist.unwrap()
    }

    /// The label in a slot and whether it is subdued.
    fn key_there(&self, slot: u8) -> Option<(&'static str, bool)> {
        let key = self.right().softkeys[usize::from(slot.saturating_sub(1))]?;
        Some((key.label, key.look == Look::Subdued))
    }

    fn first_is_checked(&self) -> bool {
        self.checklist().lines[0].unwrap().is_checked
    }
}

/// [2: ADD-257, ADD-259, ADD-267, ADD-311, SYS-443]
#[test]
fn the_softkey_leads_there_from_a_page_and_exit_back_to_it() {
    let mut flight = with_lists();
    flight.open_setup();
    assert_eq!(flight.key_there(CHECKLIST), Some(("Checklist", false)));
    flight.set_up(&[Act::Softkey(CHECKLIST)]);
    assert_eq!(flight.right().group, Group::Checklists);
    assert_eq!(flight.right().title, "Checklist");
    assert_eq!(flight.checklist().group.as_str(), "Normal");
    assert_eq!(flight.checklist().list.as_str(), "One");
    assert_eq!(flight.checklist().selected, Some(Selected::Line(0)));
    let keys: Vec<_> = (1..=12).map(|slot| flight.key_there(slot)).collect();
    let engine = keys[0];
    assert_eq!(engine.unwrap().0, "Engine");
    assert_eq!(
        keys[1..],
        [
            None,
            Some(("Group", false)),
            Some(("Checklist", false)),
            None,
            Some(("Check", false)),
            Some(("Return", true)),
            None,
            None,
            None,
            Some(("Exit", false)),
            Some(("EMER", false)),
        ]
    );
    flight.set_up(&[Act::Softkey(EXIT)]);
    assert_eq!(flight.right().title, "System Setup 1");
    assert_eq!(flight.right().checklist, None);
}

/// [2: ADD-256 failure] [2: ADD-257, SYS-257]
#[test]
fn without_a_file_there_is_neither_the_group_nor_a_key_that_works() {
    let mut flight = Flight::new(&[&two_points]);
    flight.step();
    assert_eq!(flight.key_there(CHECKLIST), Some(("Checklist", true)));
    flight.set_up(&[Act::Softkey(CHECKLIST)]);
    assert_eq!(flight.right().group, Group::Map);
    assert!(!flight.right().has_checklists);
    // A quick turn ends at the last group that is there.
    flight.set_up(&[Act::LargeFms(9)]);
    assert_eq!(flight.right().group, Group::Nearest);

    // The same when the file goes away while its page is open.
    let mut flight = with_lists();
    flight.set_up(&[Act::Softkey(CHECKLIST)]);
    flight.checklists = None;
    flight.step();
    flight.step();
    assert_eq!(flight.right().group, Group::Map);
    assert_eq!(flight.right().checklist, None);
}

/// [2: ADD-257, ADD-262, ADD-313]
#[test]
fn the_large_knob_reaches_them_last_and_leaves_them_again() {
    let mut flight = with_lists();
    flight.set_up(&[Act::LargeFms(9)]);
    assert_eq!(flight.right().group, Group::Checklists);
    assert_eq!(flight.checklist().selected, None);
    assert_eq!(flight.key_there(CHECK), Some(("Check", true)));
    // Without the cursor ENT checks nothing.
    flight.set_up(&[Act::Enter]);
    assert!(!flight.first_is_checked());
    flight.set_up(&[Act::LargeFms(-1)]);
    assert_eq!(flight.right().group, Group::Nearest);
    flight.set_up(&[Act::LargeFms(1), Act::PushFms]);
    assert_eq!(flight.checklist().selected, Some(Selected::Line(0)));
    for knob in [Act::LargeFms(1), Act::SmallFms(-1), Act::SmallFms(1)] {
        flight.set_up(&[knob]);
        assert_eq!(flight.right().group, Group::Checklists);
    }
    assert_eq!(flight.checklist().selected, Some(Selected::Line(1)));
    // The first click only shows the window with the groups, as everywhere.
    flight.set_up(&[Act::PushFms, Act::LargeFms(-1)]);
    assert_eq!(flight.right().group, Group::Checklists);
    flight.set_up(&[Act::LargeFms(-1)]);
    assert_eq!(flight.right().group, Group::Nearest);
}

/// [2: ADD-260, ADD-261, ADD-267, ADD-314]
#[test]
fn what_is_done_stays_while_the_crew_is_elsewhere() {
    let mut flight = with_lists();
    flight.set_up(&[Act::Softkey(CHECKLIST)]);
    flight.set_up(&[Act::Enter]);
    assert!(flight.first_is_checked());
    flight.set_up(&[Act::Softkey(EXIT)]);
    assert_eq!(flight.right().group, Group::Map);
    // The keys of the page before are there at once, and those of this one after it.
    flight.set_up(&[Act::Softkey(CHECKLIST), Act::SmallFms(-1)]);
    assert!(flight.first_is_checked());
    assert_eq!(flight.key_there(CHECK), Some(("Uncheck", false)));
    flight.set_up(&[Act::Softkey(CHECK)]);
    assert!(!flight.first_is_checked());
    assert_eq!(flight.key_there(CHECK), Some(("Check", false)));
    flight.set_up(&[Act::Softkey(CHECK), Act::SmallFms(-1), Act::Clear]);
    assert!(!flight.first_is_checked());
}

/// [2: ADD-315]
#[test]
fn a_new_flight_begins_with_nothing_done() {
    let mut flight = with_lists();
    flight.set_up(&[Act::Softkey(CHECKLIST), Act::Enter, Act::Enter, Act::Enter]);
    assert_eq!(flight.checklist().list.as_str(), "Two");
    flight.deck.new_flight();
    flight.step();
    assert_eq!(flight.checklist().list.as_str(), "One");
    assert!(!flight.first_is_checked());
}

/// [2: ADD-266]
#[test]
fn their_own_keys_win_over_those_of_every_page() {
    let mut flight = with_lists();
    flight.set_up(&[Act::Softkey(CHECKLIST), Act::Softkey(EMERGENCY)]);
    let choice = flight.checklist().choice.unwrap();
    assert_eq!(choice.names[0].unwrap().as_str(), "Fire");
    flight.set_up(&[Act::Enter, Act::PushFms]);
    assert_eq!(flight.checklist().list.as_str(), "Fire");
    assert!(flight.first_is_checked());
    // A window over it is gone when the crew comes back, whichever way it has left the page.
    for away in [Act::Softkey(EXIT), Act::FlightPlan] {
        flight.set_up(&[Act::Softkey(EMERGENCY)]);
        assert!(flight.checklist().choice.is_some());
        flight.set_up(&[away]);
        flight.set_up(&[Act::LargeFms(9)]);
        let page = flight.checklist();
        assert_eq!((page.choice, page.selected), (None, None), "{away:?}");
    }
}

/// [2: ADD-257]
#[test]
fn a_window_over_the_page_has_the_knob_and_the_keys() {
    let mut flight = with_lists();
    flight.set_up(&[Act::Softkey(CHECKLIST)]);
    flight.set_up(&[Act::Procedures]);
    assert_eq!(flight.key_there(CHECK), None);
    flight.set_up(&[Act::Softkey(CHECK), Act::SmallFms(1)]);
    assert!(!flight.first_is_checked());
    assert_eq!(flight.checklist().selected, Some(Selected::Line(0)));
    flight.set_up(&[Act::Procedures]);
    flight.set_up(&[Act::Softkey(CHECK)]);
    assert!(flight.first_is_checked());
}
