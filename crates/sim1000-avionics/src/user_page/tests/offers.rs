// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const CREATE: &str = "Create New User Waypoint";
const SETUP: &str = "Waypoint Setup";
const DELETE: &str = "Delete User Waypoint";
const DELETE_ALL: &str = "Delete All User Waypoints";

impl Whole {
    /// The page with waypoints A and B, of which B is shown.
    fn with_two() -> Self {
        let mut whole = Self(Deck::default(), Time::START);
        whole.open();
        whole.step(24.0, Some(Act::PushFms));
        make(&mut whole, 1);
        make(&mut whole, 1);
        whole.step(24.0, Some(Act::PushFms));
        whole
    }

    /// The labels of the menu that is open, and whether each can be chosen.
    fn menu(&self) -> Vec<(&'static str, bool)> {
        let menu = self.0.multi_function_display().unwrap().unit.shown().menu;
        let options = menu.iter().flat_map(crate::menu::Menu::options);
        options
            .map(|option| (option.label, option.is_available))
            .collect()
    }

    /// Opens the menu and turns to this option.
    fn turn_to(&mut self, label: &str, on_ground: Reading<bool>) {
        self.step_told(24.0, Some(Act::Menu), on_ground);
        for _ in 0..9 {
            let display = self.0.multi_function_display().unwrap();
            if display.unit.shown().menu.unwrap().chosen() == Some(label) {
                return;
            }
            self.step_told(24.0, Some(Act::SmallFms(1)), on_ground);
        }
        panic!("{label}");
    }

    fn names(&self) -> Vec<Ident> {
        let lines = self.page().unwrap().lines.into_iter().flatten();
        lines.map(|point| point.ident).collect()
    }
}

#[test]
fn the_menu_of_the_page_has_what_the_guide_names() {
    let mut whole = Whole(Deck::default(), Time::START);
    whole.open();
    whole.step(24.0, Some(Act::Menu));
    let others = [
        "Rename User Waypoint",
        "Use Present Position",
        "Auto Comment",
        SETUP,
        DELETE,
        DELETE_ALL,
    ]
    .map(|label| (label, label == SETUP));
    assert_eq!(whole.menu(), [&[(CREATE, true)], &others[..]].concat());
    whole.step(24.0, Some(Act::Enter));
    assert!(whole.menu().is_empty());
    // An entry waits for its first letter.
    let cursor = whole.page().unwrap().cursor.unwrap();
    assert_eq!(cursor.field, Field::Name);
    assert_eq!(cursor.entry, Some(Entry::of(None)));
    // The name is accepted without a question, which stands there for one that the cursor alone began.
    for act in [Act::SmallFms(3), Act::Enter] {
        whole.step(24.0, Some(act));
    }
    assert_eq!(whole.names(), [ident("C")]);
    assert_eq!(whole.page().unwrap().question, None);
    for act in [Act::SmallFms(1), Act::Enter] {
        whole.step(24.0, Some(act));
    }
    let question = Some((Question::Make(ident("D")), true));
    assert_eq!(whole.page().unwrap().question, question);
}

/// The name of a new waypoint is that of one that is there. The page says so and stays with the one it had.
///
/// [2: WPT-104 failure]
#[test]
fn a_name_that_is_there_already_makes_no_new_waypoint() {
    let mut whole = Whole::with_two();
    let had = whole.page().unwrap().point;
    for act in [Act::Menu, Act::Enter, Act::SmallFms(1), Act::Enter] {
        whole.step(24.0, Some(act));
    }
    let page = whole.page().unwrap();
    assert_eq!((page.fault, page.point), (Some(UserFault::Exists), had));
    whole.step(24.0, Some(Act::Enter));
    assert_eq!(whole.page().unwrap().fault, None);
    assert_eq!(whole.names(), [ident("A"), ident("B")]);
}

/// A name that is half entered goes with the key that takes back, and with the question about the one that is
/// shown. The next one is asked about again. The entry begins with the name of B.
#[test]
fn an_entry_that_is_given_up_is_no_new_waypoint() {
    let begins = [Act::Menu, Act::Enter, Act::SmallFms(3)];
    for asks in [false, true] {
        let mut whole = Whole::with_two();
        for act in begins {
            whole.step(24.0, Some(act));
        }
        if asks {
            whole.turn_to(DELETE, Reading::no_data());
            for act in [Act::Enter, Act::SmallFms(1), Act::Enter] {
                whole.step(24.0, Some(act));
            }
        } else {
            whole.step(24.0, Some(Act::Clear));
        }
        let cursor = whole.page().unwrap().cursor.unwrap();
        assert_eq!(cursor.entry, None);
        for act in [Act::SmallFms(1), Act::Enter] {
            whole.step(24.0, Some(act));
        }
        let question = Some((Question::Make(ident("C")), true));
        assert_eq!(whole.page().unwrap().question, question);
        assert_eq!(whole.names(), [ident("A"), ident("B")]);
    }
}

#[test]
fn the_menu_deletes_the_waypoint_that_is_shown_once_it_is_confirmed() {
    let mut whole = Whole::with_two();
    whole.turn_to(DELETE, Reading::no_data());
    whole.step(24.0, Some(Act::Enter));
    let page = whole.page().unwrap();
    assert_eq!(page.question, Some((Question::Delete(ident("B")), true)));
    assert_eq!(whole.names(), [ident("A"), ident("B")]);
    whole.step(24.0, Some(Act::Enter));
    assert_eq!(whole.names(), [ident("A")]);
}

/// The key opens the menu, and pressed twice more it chooses and confirms. What the airframe tells may change
/// in between.
///
/// [2: WPT-102] [2: WPT-103]
#[test]
fn all_of_them_are_deleted_while_the_aircraft_stands_on_the_ground() {
    let (stands, flies) = (Reading::told(true), Reading::told(false));
    let mut whole = Whole::with_two();
    let work = |whole: &mut Whole, acts: &[Act], on_ground| {
        for act in acts {
            whole.step_told(24.0, Some(*act), on_ground);
        }
    };
    // Neither in flight nor while that is not known.
    for on_ground in [flies, Reading::no_data()] {
        work(&mut whole, &[Act::Menu], on_ground);
        assert!(whole.menu().contains(&(DELETE_ALL, false)));
        work(&mut whole, &[Act::PushFms], on_ground);
    }
    // It lifts off while the menu is open, or while the question is.
    whole.turn_to(DELETE_ALL, stands);
    assert!(whole.menu().contains(&(DELETE_ALL, true)));
    work(&mut whole, &[Act::Enter], flies);
    assert_eq!(whole.page().unwrap().question, None);
    work(&mut whole, &[Act::Enter], stands);
    let asked = Some((Question::DeleteAll, true));
    assert_eq!(whole.page().unwrap().question, asked);
    work(&mut whole, &[Act::Enter], flies);
    assert_eq!(whole.page().unwrap().question, None);
    assert_eq!(whole.names(), [ident("A"), ident("B")]);

    whole.turn_to(DELETE_ALL, stands);
    work(&mut whole, &[Act::Enter, Act::Enter], stands);
    assert!(whole.names().is_empty());
}

#[test]
fn all_of_them_go_once_it_is_confirmed() {
    let mut tried = Tried::with(&["A", "B", "C"]);
    tried.large(3);
    let stands = (None, true);
    let offer = tried.work.offers(DELETE_ALL, &tried.points, stands);
    let offer = offer.unwrap();
    for (clicks, left) in [(1, 3), (0, 0)] {
        tried.act(|work, around| work.take(offer, around));
        assert_eq!(tried.page().question, Some((Question::DeleteAll, true)));
        tried.small(clicks);
        tried.enter();
        assert_eq!(tried.page().all, left);
    }
    let page = tried.page();
    assert_eq!((page.point, page.question), (None, None));
    assert_eq!(tried.work.offers(DELETE_ALL, &tried.points, stands), None);
}
