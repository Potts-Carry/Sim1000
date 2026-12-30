// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the softkeys and the menu do with the waypoints of the crew.

use super::*;

const NEW: &str = "Create New User Waypoint";
const RENAME: &str = "Rename User Waypoint";
pub(super) const PRESENT: &str = "Use Present Position";
const AUTO: &str = "Auto Comment";

impl Crew {
    /// Whether the menu has this option, and can do it.
    fn can(&mut self, label: &str) -> bool {
        self.work(&[Act::Menu]);
        let menu = self.display().menu.unwrap();
        let option = menu.options().find(|option| option.label == label);
        self.work(&[Act::Clear]);
        assert_eq!(self.display().menu, None);
        option.unwrap().is_available
    }

    fn names(&self) -> Vec<String> {
        let all = self.flight.deck.user_points().all().iter();
        all.map(|point| point.ident.as_str().to_owned()).collect()
    }
}

/// [2: WPT-128]
#[test]
fn the_softkeys_stand_where_the_figure_has_them() {
    let mut crew = Crew::new(&[]);
    crew.open_own();
    let keys = |has_one| {
        [
            (3, "Map Opt", false),
            (5, "New", true),
            (8, "Delete", has_one),
            (9, "Rename", has_one),
            (10, "Hide LST", true),
            (12, "Checklist", false),
        ]
    };
    let of_the_page = |crew: &Crew| crew.keys().split_off(1);
    assert_eq!(crew.keys()[0].1, "Engine");
    assert_eq!(of_the_page(&crew), keys(false));
    // A key that cannot be pressed does nothing.
    crew.press("Delete");
    crew.press("Rename");
    assert_eq!((crew.own().question, crew.own().cursor), (None, None));
    crew.work(&[Act::PushFms]);
    crew.make("A");
    assert_eq!(of_the_page(&crew), keys(true));
    // The window for the direct course lies over the page, and has the knobs.
    crew.work(&[Act::DirectTo]);
    crew.press("Delete");
    crew.press("New");
    assert_eq!((crew.own().question, crew.own_cursor().entry), (None, None));
}

/// [2: WPT-092] [2: WPT-101]
#[test]
fn the_softkeys_make_and_delete_one() {
    let mut crew = Crew::new(&[]);
    crew.open_own();
    for (clicks, name) in [(1, "A"), (2, "B")] {
        crew.press("New");
        crew.work(&[Act::SmallFms(clicks), Act::Enter]);
        assert_eq!(
            (crew.own().question, crew.point().ident),
            (None, name_of(name))
        );
    }
    // The one on which the cursor stands, whichever is chosen.
    crew.work(&[Act::LargeFms(100), Act::LargeFms(-1)]);
    crew.press("Delete");
    let asked = Question::Delete(name_of("A"));
    assert_eq!(crew.own().question, Some((asked, true)));
    crew.work(&[Act::Enter]);
    assert_eq!(crew.names(), ["B"]);
    // The menu closes for it.
    crew.work(&[Act::Menu]);
    crew.press("New");
    assert_eq!(crew.display().menu, None);
    assert!(crew.own_cursor().entry.is_some());
}

fn name_of(name: &str) -> Ident {
    Ident::new(name).unwrap()
}

/// [2: WPT-062] [2: WPT-129] [2: WPT-134]
#[test]
fn a_waypoint_gets_another_name_and_keeps_the_rest() {
    let ways: [fn(&mut Crew); 2] = [
        |crew| crew.press("Rename"),
        |crew| crew.choose_option(RENAME),
    ];
    for begin in ways {
        let mut crew = Crew::with_own("A");
        let had = crew.point();
        // Push away the cursor, which the key brings back.
        crew.work(&[Act::PushFms]);
        begin(&mut crew);
        let entry = crew.own_cursor().entry.unwrap();
        assert_eq!((entry.letters, entry.place), (*b"A     ", 0));
        crew.work(&[Act::SmallFms(1), Act::Enter]);
        let (from, to) = (name_of("A"), name_of("B"));
        let asked = Question::Rename { from, to };
        assert_eq!(crew.own().question, Some((asked, true)));
        assert_eq!(crew.names(), ["A"]);
        // Asked once more after a no.
        crew.work(&[Act::SmallFms(1), Act::Enter]);
        assert_eq!((crew.own().question, crew.point()), (None, had));
        begin(&mut crew);
        crew.work(&[Act::SmallFms(1), Act::Enter]);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.names(), ["B"]);
        assert_eq!(crew.point(), UserPoint { ident: to, ..had });
        // An entry that the crew begins itself is no other name for it.
        crew.work(&[Act::SmallFms(1), Act::Enter]);
        let asked = Question::Make(name_of("C"));
        assert_eq!(crew.own().question, Some((asked, true)));
    }
}

/// [2: WPT-134 failure] [2: WPT-104]
#[test]
fn a_name_that_cannot_be_leaves_the_old_one() {
    let mut crew = Crew::with_own("A");
    crew.make("B");
    // The same name and none.
    for clicks in [0, -2] {
        crew.press("Rename");
        crew.work(&[Act::SmallFms(clicks), Act::Enter]);
        let own = crew.own();
        assert_eq!((own.question, own.fault), (None, None));
        assert_eq!(own.cursor.unwrap().entry, None);
        assert_eq!(crew.names(), ["A", "B"]);
    }
    crew.press("Rename");
    crew.work(&[Act::SmallFms(-1), Act::Enter]);
    assert_eq!(crew.own().fault, Some(UserFault::Exists));
    crew.work(&[Act::Enter]);
    assert_eq!(crew.names(), ["A", "B"]);
    assert_eq!(crew.point().ident, *"B");
}

/// Another display can make one of that name, or delete the one that is meant, while the question stands.
///
/// [2: WPT-134 failure]
#[test]
fn what_changes_before_the_answer_is_not_overwritten() {
    let mut crew = Crew::with_own("A");
    crew.press("Rename");
    crew.work(&[Act::SmallFms(1), Act::Enter]);
    let other = UserPoint {
        ident: name_of("B"),
        at: TOP,
        ..crew.point()
    };
    assert!(crew.flight.deck.counted.points.add(other));
    crew.work(&[Act::Enter]);
    assert_eq!(crew.own().fault, Some(UserFault::Exists));
    assert_eq!(crew.names(), ["A", "B"]);
    assert_eq!(
        crew.flight.deck.user_points().get(other.ident),
        Some(&other)
    );

    let mut crew = Crew::with_own("A");
    crew.press("Rename");
    crew.work(&[Act::SmallFms(1), Act::Enter]);
    crew.flight.deck.counted.points.delete_all();
    crew.work(&[Act::Enter]);
    assert!(crew.names().is_empty());
    assert_eq!((crew.own().point, crew.own().fault), (None, None));
}

/// [2: WPT-120]
#[test]
fn a_waypoint_told_from_one_that_is_renamed_keeps_what_it_has() {
    let mut crew = Crew::with_own("A");
    crew.make("B");
    crew.go_to(Field::Station(0));
    crew.look_for("A");
    let had = crew.point();
    assert_eq!(crew.told().0.ident, *"A");
    crew.work(&[
        Act::PushFms,
        Act::PushFms,
        Act::LargeFms(100),
        Act::LargeFms(-1),
    ]);
    crew.press("Rename");
    // While its name is entered the page shows the one on which the cursor stood.
    assert_eq!(crew.point().ident, *"A");
    crew.work(&[Act::SmallFms(3), Act::Enter]);
    crew.work(&[Act::Enter]);
    assert_eq!(crew.names(), ["B", "D"]);
    assert_eq!(crew.flight.deck.user_points().get(had.ident), Some(&had));
}

/// [2: WPT-062] [2: WPT-130] [2: WPT-134]
#[test]
fn a_waypoint_comes_to_the_aircraft() {
    let mut crew = Crew::with_own("A");
    crew.go_to(Field::Radial(0));
    crew.figures("0705");
    crew.flight.at = Some(LatLon::new(0.5, 0.0));
    crew.choose_option(PRESENT);
    let point = crew.point();
    assert_eq!(point.at, LatLon::new(0.5, 0.0));
    assert_eq!((crew.told().0.tenths, crew.told().1), (1_600, 300));
    assert_eq!(point.comment.as_str(), "TOP160 / 30");
    // One that was entered by its latitude and longitude stays so.
    crew.go_to(Field::Kind);
    crew.work(&[Act::SmallFms(1), Act::Enter]);
    crew.flight.at = Some(LatLon::new(0.0, 0.0));
    crew.choose_option(PRESENT);
    let point = crew.point();
    assert_eq!(
        (point.at, point.reference),
        (LatLon::new(0.0, 0.0), Reference::Place)
    );
}

/// [2: WPT-134 invalid]
#[test]
fn an_option_that_cannot_be_done_is_not_offered() {
    let mut crew = Crew::new(&[]);
    crew.open_own();
    assert!(crew.can(NEW));
    for label in [RENAME, PRESENT, AUTO] {
        assert!(!crew.can(label), "{label}");
    }
    crew.work(&[Act::PushFms]);
    crew.make("A");
    for label in [RENAME, PRESENT, AUTO] {
        assert!(crew.can(label), "{label}");
    }
    let had = crew.point();
    crew.go_to(Field::Kind);
    crew.work(&[Act::SmallFms(1), Act::Enter]);
    assert!(!crew.can(AUTO));
    // The place is lost while the menu is open.
    crew.work(&[Act::Menu, Act::SmallFms(2)]);
    assert_eq!(crew.display().menu.unwrap().chosen(), Some(PRESENT));
    crew.flight.at = None;
    crew.flight.says.ground_kt = None;
    crew.work(&[Act::Enter, Act::Clear]);
    assert_eq!(crew.point().at, had.at);
    assert!(!crew.can(PRESENT));
}

/// [2: WPT-131]
#[test]
fn the_comment_of_the_system_comes_back() {
    let mut crew = Crew::with_own("A");
    let had = crew.point();
    crew.go_to(Field::Comment);
    crew.work(&[Act::SmallFms(1), Act::Enter]);
    assert_eq!(crew.point().comment.as_str(), "UOP160 / 60");
    crew.choose_option(AUTO);
    assert_eq!(crew.point(), had);
}

/// [2: WPT-132]
#[test]
fn the_list_is_put_away_and_comes_back() {
    let mut crew = Crew::with_own("A");
    crew.work(&[Act::LargeFms(100)]);
    assert_eq!(crew.own_cursor().field, Field::Listed(0));
    crew.press("Hide LST");
    assert!(crew.own().is_list_hidden);
    assert_eq!(crew.own_cursor().field, Field::Name);
    assert!(crew.keys().contains(&(10, "Show LST", true)));
    crew.work(&[Act::LargeFms(100)]);
    assert_eq!(crew.own_cursor().field, Field::Distance);
    // On other pages too.
    crew.work(&[Act::PushFms, Act::SmallFms(-1), Act::SmallFms(-1)]);
    assert_eq!(crew.display().user, None);
    crew.open_own();
    assert!(crew.own().is_list_hidden);
    crew.press("Show LST");
    assert!(!crew.own().is_list_hidden);
    assert!(crew.keys().contains(&(10, "Hide LST", true)));
    crew.work(&[Act::PushFms, Act::LargeFms(100)]);
    assert_eq!(crew.own_cursor().field, Field::Listed(0));
    crew.press("Hide LST");
    crew.volts = 0.0;
    crew.work(&[]);
    crew.has_power_again();
    crew.open_own();
    assert!(!crew.own().is_list_hidden);
}

/// [2: WPT-137 failure]
#[test]
fn a_waypoint_without_a_place_is_not_made() {
    let mut crew = Crew::new(&[]);
    crew.open_own();
    crew.flight.at = None;
    crew.press("New");
    crew.work(&[Act::SmallFms(1), Act::Enter]);
    assert_eq!(crew.own().fault, Some(UserFault::NoPosition));
    assert_eq!(crew.names(), Vec::<String>::new());
    crew.work(&[Act::Enter]);
    assert_eq!(crew.own().fault, None);
}
