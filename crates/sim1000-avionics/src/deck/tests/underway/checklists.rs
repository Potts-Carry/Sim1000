// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the checklists, worked by hand.

use super::*;
use crate::checklist_page::{ChecklistPage, Ending, Selected};
use crate::checklists::tests::some;
use crate::multi_function_unit::HELD;
use crate::pages::Group;
use crate::softkeys::levels::Look;

/// The softkeys of the page, by their slots, and that which leads to it.
const GROUP: u8 = 3;
const LIST: u8 = 4;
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

    /// The name of the list that is open, and which of its items are done.
    fn done(&self) -> (String, Vec<bool>) {
        let page = self.checklist();
        let lines = page.lines.iter().flatten();
        let done = lines.map(|line| line.is_checked).collect();
        (page.list.as_str().to_owned(), done)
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

/// [2: ADD-314, ADD-315]
#[test]
fn nothing_is_done_when_a_finished_list_or_a_flight_begins_again() {
    let mut flight = with_lists();
    let done = |name: &str, done: &[bool]| (name.to_owned(), done.to_vec());
    // The two items of the first list, on to the next one, and the only item of that.
    flight.set_up(&[Act::Softkey(CHECKLIST)]);
    flight.set_up(&[Act::Enter; 4]);
    assert_eq!(flight.done(), done("Two", &[true]));
    // To come back to the page is not to open the list again.
    flight.set_up(&[Act::Softkey(EXIT)]);
    flight.set_up(&[Act::Softkey(CHECKLIST)]);
    assert_eq!(flight.done(), done("Two", &[true]));
    assert_eq!(flight.checklist().ending, Some(Ending::Finished));

    let chooses = |clicks| [Act::Softkey(LIST), Act::SmallFms(clicks), Act::Enter];
    flight.set_up(&chooses(-1));
    assert_eq!(flight.done(), done("One", &[false, false]));
    assert_eq!(flight.checklist().ending, None);
    // One that is half done stays as it is, and the way on begins the finished one anew as well.
    flight.set_up(&[Act::Enter]);
    flight.set_up(&chooses(0));
    assert_eq!(flight.done(), done("One", &[true, false]));
    assert_eq!(flight.checklist().selected, Some(Selected::Line(0)));
    flight.set_up(&[Act::LargeFms(2), Act::Enter]);
    assert_eq!(flight.done(), done("Two", &[false]));

    flight.deck.new_flight();
    flight.step();
    assert_eq!(flight.done(), done("One", &[false, false]));
}

/// How long the key is held the deck learns only when the mark is gone, so the mark comes back with the map.
///
/// [2: SYS-040] [2: ADD-261 limit]
#[test]
fn the_key_that_takes_back_leads_to_the_map_and_takes_no_mark_when_it_is_held() {
    let wait = |flight: &mut Flight| {
        for _ in 1..HELD.as_millis() / STEP.as_millis() {
            flight.step();
        }
    };
    let begin = || {
        let mut flight = with_lists();
        flight.set_up(&[Act::Softkey(CHECKLIST), Act::Enter, Act::SmallFms(-1)]);
        flight.set_up(&[Act::Clear]);
        flight
    };
    let mut flight = begin();
    wait(&mut flight);
    assert_eq!(flight.right().group, Group::Checklists);
    flight.step();
    assert_eq!(flight.right().group, Group::Map);
    flight.set_up(&[Act::Softkey(CHECKLIST)]);
    assert!(flight.first_is_checked());

    // Let go in time it has taken the mark, also when the next hold leads to the map from elsewhere.
    let mut flight = begin();
    wait(&mut flight);
    flight.set_up(&[Act::ClearReleased]);
    flight.step();
    assert_eq!(flight.right().group, Group::Checklists);
    flight.set_up(&[Act::Softkey(EXIT)]);
    flight.set_up(&[Act::Clear]);
    wait(&mut flight);
    flight.step();
    flight.set_up(&[Act::Softkey(CHECKLIST)]);
    assert!(!flight.first_is_checked());

    // What the crew does with the item meanwhile is newer.
    let mut flight = begin();
    flight.set_up(&[Act::Softkey(CHECK), Act::SmallFms(-1), Act::Softkey(CHECK)]);
    wait(&mut flight);
    flight.set_up(&[Act::Softkey(CHECKLIST)]);
    assert!(!flight.first_is_checked());
}

/// The key of the flight plan leads there and back again, so that a look at the plan does not count as a page before
/// the checklists. From wherever the crew comes, the two keys never lead round in a circle.
///
/// [2: ADD-311 limit] [2: ADD-322]
#[test]
fn exit_leads_to_what_was_there_before_them_also_after_a_look_at_the_plan() {
    const TO: Act = Act::Softkey(CHECKLIST);
    const OUT: Act = Act::Softkey(EXIT);
    const PLAN: Act = Act::FlightPlan;
    let ways: [(&[Act], Group); 7] = [
        (&[TO, PLAN, PLAN], Group::Checklists),
        (&[TO, PLAN, PLAN, OUT], Group::Nearest),
        (&[PLAN, TO, OUT], Group::FlightPlan),
        (&[PLAN, TO, OUT, PLAN], Group::Nearest),
        (&[TO, PLAN, TO, OUT], Group::FlightPlan),
        (&[TO, PLAN, TO, OUT, PLAN], Group::Nearest),
        (&[PLAN, TO, PLAN, PLAN, OUT], Group::Nearest),
    ];
    for (way, ends) in ways {
        let mut flight = with_lists();
        flight.set_up(&[Act::LargeFms(9)]);
        flight.set_up(&[Act::LargeFms(-1), Act::SmallFms(1)]);
        let from = flight.right().title;
        assert_eq!(flight.right().group, Group::Nearest);
        for act in way {
            flight.set_up(&[*act]);
        }
        assert_eq!(flight.right().group, ends, "{way:?}");
        if ends == Group::Nearest {
            assert_eq!(flight.right().title, from, "{way:?}");
        }
    }
}

/// The page has no options, and the menu says so. For as long as it does the list beneath it rests.
#[test]
fn the_menu_takes_the_place_of_a_window_and_a_softkey_that_of_the_menu() {
    let mut flight = with_lists();
    flight.set_up(&[Act::Softkey(CHECKLIST), Act::Softkey(GROUP)]);
    assert!(flight.checklist().choice.is_some());
    flight.set_up(&[Act::Menu]);
    let rests = |flight: &Flight| {
        assert!(flight.right().menu.is_some());
        let page = flight.checklist();
        assert_eq!(
            (page.choice, page.selected),
            (None, Some(Selected::Line(0)))
        );
        assert!(!flight.first_is_checked());
    };
    rests(&flight);
    for act in [Act::SmallFms(1), Act::LargeFms(1), Act::Enter] {
        flight.set_up(&[act]);
        rests(&flight);
    }
    flight.set_up(&[Act::Softkey(CHECK)]);
    assert_eq!(flight.right().menu, None);
    assert!(flight.first_is_checked());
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
