// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::format;
use std::string::{String, ToString};
use std::vec::Vec;

use super::*;
use crate::checklists::tests::{of, some};
use crate::softkeys::levels::Softkey;

/// The page with these lists, and the crew at it.
struct Tried {
    all: Checklists,
    work: Work,
}

impl Tried {
    /// The page has just been opened by its softkey.
    fn new(all: Checklists) -> Self {
        let mut work = Work::default();
        work.take_cursor();
        work.look(&all);
        Self { all, work }
    }

    fn page(&self) -> ChecklistPage {
        self.work.page(&self.all, false).unwrap()
    }

    fn press(&mut self, label: &str) {
        self.work.press(label, &self.all);
    }

    fn turn(&mut self, clicks: i8) {
        self.work.turn(clicks, &self.all);
    }

    fn enter(&mut self) {
        self.work.enter(&self.all);
    }

    /// The items in sight, each with a sign before it if it is done.
    fn items(&self) -> Vec<String> {
        let page = self.page();
        let lines = page.lines.iter().flatten();
        let said = lines.map(|line| {
            let sign = if line.is_checked { "+" } else { "" };
            format!("{sign}{}", line.what)
        });
        said.collect()
    }

    /// The names of the group and of the list.
    fn head(&self) -> [String; 2] {
        let page = self.page();
        [page.group, page.list].map(|name| name.as_str().to_string())
    }

    /// What the window offers, and which of that is chosen.
    fn offers(&self) -> Option<(Choosing, Vec<String>, usize)> {
        let choice = self.page().choice?;
        let names = choice.names.iter().flatten();
        let names = names.map(|name| name.as_str().to_string()).collect();
        Some((choice.of, names, choice.chosen))
    }

    fn can(&self, label: &str) -> bool {
        self.work.state(label) == Some(KeyState::Ready)
    }
}

/// [2: ADD-259, ADD-260, ADD-261, ADD-314]
#[test]
fn an_item_is_checked_and_the_next_one_is_selected() {
    let mut tried = Tried::new(some());
    assert_eq!(tried.items(), ["Alpha", "Beta"]);
    assert_eq!(tried.page().selected, Some(Selected::Line(0)));
    tried.enter();
    assert_eq!(tried.items(), ["+Alpha", "Beta"]);
    assert_eq!(tried.page().selected, Some(Selected::Line(1)));

    // One that is done stays so.
    tried.turn(-1);
    tried.enter();
    assert_eq!(tried.items(), ["+Alpha", "Beta"]);
    assert_eq!(tried.page().selected, Some(Selected::Line(1)));
    // There is nothing to take back on this one.
    tried.work.clear(&tried.all);
    assert_eq!(tried.items(), ["+Alpha", "Beta"]);

    tried.turn(-1);
    tried.work.clear(&tried.all);
    assert_eq!(tried.items(), ["Alpha", "Beta"]);
    assert_eq!(tried.page().selected, Some(Selected::Line(0)));
    // The softkey does the same both ways.
    tried.press(CHECK);
    tried.turn(-1);
    assert_eq!(tried.items(), ["+Alpha", "Beta"]);
    tried.press(CHECK);
    assert_eq!(tried.items(), ["Alpha", "Beta"]);
    assert_eq!(tried.page().selected, Some(Selected::Line(0)));
}

/// [2: ADD-262]
#[test]
fn the_knob_goes_through_the_items_and_to_the_question_behind_them() {
    let mut tried = Tried::new(some());
    tried.turn(-3);
    assert_eq!(tried.page().selected, Some(Selected::Line(0)));
    tried.turn(1);
    assert_eq!(tried.page().selected, Some(Selected::Line(1)));
    tried.turn(9);
    assert_eq!(tried.page().selected, Some(Selected::Next));
    tried.turn(-1);
    assert_eq!(tried.page().selected, Some(Selected::Line(1)));
}

/// [2: ADD-263, ADD-264, ADD-265, ADD-310]
#[test]
fn at_the_end_stands_whether_all_is_done_and_the_way_goes_on() {
    let mut tried = Tried::new(some());
    tried.enter();
    assert_eq!(tried.page().ending, None);
    tried.turn(1);
    assert_eq!(tried.page().ending, Some(Ending::NotFinished));
    tried.turn(-1);
    assert_eq!(tried.page().ending, None);
    tried.enter();
    let page = tried.page();
    assert_eq!(page.ending, Some(Ending::Finished));
    assert_eq!(page.selected, Some(Selected::Next));
    assert!(page.has_next);
    // Finished it stays, wherever the cursor is.
    tried.turn(-2);
    assert_eq!(tried.page().ending, Some(Ending::Finished));
    tried.turn(2);

    tried.enter();
    assert_eq!(tried.head(), ["Normal", "Two"]);
    assert_eq!(tried.items(), ["Gamma"]);
    assert_eq!(tried.page().selected, Some(Selected::Line(0)));
    // Past the lists for an emergency, also with something left.
    tried.turn(1);
    tried.press(CHECK);
    assert_eq!(tried.head(), ["Other", "Three"]);
    tried.turn(2);
    assert!(!tried.page().has_next);
    assert!(!tried.can(CHECK));
    tried.enter();
    assert_eq!(tried.head(), ["Other", "Three"]);
    assert_eq!(tried.page().selected, Some(Selected::Next));
}

/// [2: ADD-258, ADD-312]
#[test]
fn a_group_is_chosen_and_then_one_of_its_lists() {
    let mut tried = Tried::new(some());
    tried.turn(1);
    tried.press(GROUP);
    let groups = ["Normal", "Emergency", "Other"].map(String::from).to_vec();
    assert_eq!(tried.offers(), Some((Choosing::Group, groups.clone(), 0)));
    assert_eq!(tried.page().selected, None);
    assert!(!tried.can(CHECK));
    tried.turn(5);
    assert_eq!(tried.offers(), Some((Choosing::Group, groups.clone(), 2)));
    // The page beneath stays as it is until a list is chosen.
    assert_eq!(tried.head(), ["Normal", "One"]);
    tried.turn(-1);
    tried.enter();
    let lists = ["Fire", "Smoke"].map(String::from).to_vec();
    assert_eq!(tried.offers(), Some((Choosing::List, lists.clone(), 0)));
    assert_eq!(tried.head(), ["Emergency", "One"]);
    tried.turn(4);
    assert_eq!(tried.offers(), Some((Choosing::List, lists, 1)));
    tried.enter();
    assert_eq!(tried.offers(), None);
    assert_eq!(tried.head(), ["Emergency", "Smoke"]);
    assert_eq!(tried.page().selected, Some(Selected::Line(0)));

    // The second step at once, with the list that is open.
    tried.press(LIST);
    let (of, names, chosen) = tried.offers().unwrap();
    assert_eq!((of, names.len(), chosen), (Choosing::List, 2, 1));
    // The group in which the crew is begins with that as well.
    tried.press(GROUP);
    assert_eq!(tried.offers(), Some((Choosing::Group, groups, 1)));
    tried.enter();
    assert_eq!(tried.offers().unwrap().2, 1);
}

/// [2: ADD-312]
#[test]
fn a_window_closes_and_nothing_is_chosen() {
    for close in [Work::clear, Work::push] {
        let mut tried = Tried::new(some());
        tried.enter();
        tried.press(GROUP);
        tried.turn(1);
        close(&mut tried.work, &tried.all);
        assert_eq!(tried.offers(), None);
        assert_eq!(tried.head(), ["Normal", "One"]);
        assert_eq!(tried.items(), ["+Alpha", "Beta"]);
        assert_eq!(tried.page().selected, Some(Selected::Line(1)));
    }
}

/// [2: ADD-266, ADD-311]
#[test]
fn the_way_leads_to_those_for_an_emergency_and_back() {
    let mut tried = Tried::new(some());
    assert!(tried.can(EMERGENCY) && !tried.can(RETURN));
    tried.enter();
    tried.press(EMERGENCY);
    let (of, names, chosen) = tried.offers().unwrap();
    assert_eq!((of, names[0].as_str(), chosen), (Choosing::List, "Fire", 0));
    assert!(!tried.can(RETURN));
    tried.enter();
    assert_eq!(tried.head(), ["Emergency", "Fire"]);
    assert!(tried.can(RETURN));
    // The knob checks as well here.
    tried.work.push(&tried.all);
    assert_eq!(tried.items(), ["+Delta", "Epsilon"]);
    assert_eq!(tried.page().selected, Some(Selected::Line(1)));
    // From one of them to the next the way back stays.
    tried.work.push(&tried.all);
    tried.work.push(&tried.all);
    assert_eq!(tried.head(), ["Emergency", "Smoke"]);
    tried.press(RETURN);
    assert_eq!(tried.head(), ["Normal", "One"]);
    assert_eq!(tried.items(), ["+Alpha", "Beta"]);
    assert_eq!(tried.page().selected, Some(Selected::Line(1)));
    assert!(!tried.can(RETURN));

    // Who goes elsewhere by the names has no way back to go.
    tried.press(EMERGENCY);
    tried.enter();
    tried.press(GROUP);
    tried.turn(-1);
    tried.enter();
    tried.enter();
    assert_eq!(tried.head(), ["Normal", "One"]);
    assert!(!tried.can(RETURN));
}

/// [2: ADD-266 failure]
#[test]
fn without_lists_for_an_emergency_their_key_is_dead() {
    let tried = Tried::new(of(&[1]));
    assert_eq!(tried.work.state(EMERGENCY), Some(KeyState::Unavailable));
    assert_eq!(tried.work.state("Engine"), None);
}

/// [2: ADD-313]
#[test]
fn a_push_brings_the_cursor_and_takes_it_away() {
    let mut tried = Tried::new(some());
    assert!(tried.work.has_knob());
    tried.work.push(&tried.all);
    assert!(!tried.work.has_knob() && !tried.can(CHECK));
    assert_eq!(tried.page().selected, None);
    // Without it nothing is taken back.
    tried.work.mark(0, true);
    tried.work.clear(&tried.all);
    assert_eq!(tried.items(), ["+Alpha", "Beta"]);
    tried.work.push(&tried.all);
    assert!(tried.work.has_knob());
    assert_eq!(tried.page().selected, Some(Selected::Line(0)));
}

/// [2: ADD-267]
#[test]
fn the_key_for_an_item_has_the_name_of_what_it_does() {
    let mut tried = Tried::new(some());
    let name = |tried: &Tried| {
        let mut row = Row::default();
        for (slot, label) in [GROUP, CHECK].into_iter().enumerate() {
            row[slot] = Some(Softkey {
                label,
                ..Softkey::default()
            });
        }
        tried.work.name_key(&mut row);
        [0, 1].map(|slot| row[slot].unwrap().label)
    };
    assert_eq!(name(&tried), [GROUP, "Check"]);
    tried.enter();
    assert_eq!(name(&tried), [GROUP, "Check"]);
    tried.turn(-1);
    assert_eq!(name(&tried), [GROUP, "Uncheck"]);
    tried.turn(2);
    assert_eq!(name(&tried), [GROUP, "Open"]);
    tried.press(LIST);
    assert_eq!(name(&tried), [GROUP, "Check"]);
}

/// [2: ADD-312]
#[test]
fn a_long_list_moves_with_the_cursor() {
    let mut tried = Tried::new(of(&[LINES + 2, 1]));
    assert_eq!(tried.page().reach, [0, LINES + 2]);
    tried.turn(12);
    assert_eq!(tried.page().reach[0], 0);
    assert_eq!(tried.page().selected, Some(Selected::Line(LINES - 1)));
    tried.turn(1);
    let page = tried.page();
    assert_eq!(
        (page.reach[0], page.selected),
        (1, Some(Selected::Line(LINES - 1)))
    );
    assert_eq!(tried.items()[0], "1");
    // The question has a line of its own below the last item.
    tried.turn(2);
    let page = tried.page();
    assert_eq!((page.reach[0], page.selected), (2, Some(Selected::Next)));
    assert_eq!(page.lines[LINES - 1].unwrap().what.as_str(), "14");

    // The names in the window as well.
    let mut tried = Tried::new(of(&[1; NAMES + 1]));
    tried.press(LIST);
    tried.turn(10);
    let choice = tried.page().choice.unwrap();
    assert_eq!((choice.reach, choice.chosen), ([1, NAMES + 1], NAMES - 1));
}

/// [2: ADD-259, ADD-265]
#[test]
fn the_question_flashes_and_the_frame_around_an_item_does_not() {
    let mut tried = Tried::new(some());
    let dark = |tried: &Tried| tried.work.page(&tried.all, true).unwrap().selected;
    assert_eq!(dark(&tried), Some(Selected::Line(0)));
    tried.turn(2);
    assert_eq!(dark(&tried), None);
    assert_eq!(tried.page().selected, Some(Selected::Next));
}
