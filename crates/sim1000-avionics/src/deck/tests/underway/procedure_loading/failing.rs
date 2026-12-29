// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The database cannot be read, leaves something out or changes while the page is open.

use avionics_base::navdata::ApproachGuidance;

use super::*;

const KINDS: [ProcedureKind; 3] = [
    ProcedureKind::Departure,
    ProcedureKind::Arrival,
    ProcedureKind::Approach,
];

/// It is said that the database cannot be read, and not that there are none.
///
/// [2: PRC-001 failure]
#[test]
fn a_list_that_cannot_be_read_is_not_an_airport_without_procedures() {
    for on in BOTH {
        for kind in KINDS {
            let (mut crew, world) = crew(on, &[&two_points]);
            crew.open(kind);
            for fails in [Fails::PartOfLists, Fails::Lists, Fails::All] {
                world.0.fails.set(fails);
                crew.work(&[Act::Enter]);
                assert_eq!(crew.trouble(), Some(Trouble::Unreadable));
                crew.work(&[Act::Enter]);
                assert_eq!(crew.trouble(), None);
            }
            world.0.fails.set(Fails::Nothing);
            crew.work(&[Act::Enter]);
            assert!(crew.loading().list.is_some());
        }
    }
}

/// An airport without any, which the database covers.
///
/// [2: PRC-001 invalid] [2: ADD-284]
#[test]
fn an_airport_without_procedures_says_so() {
    let to_third = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.set_destination(airport("CCCC", 6.0), numbers)
    };
    for on in BOTH {
        for kind in [ProcedureKind::Arrival, ProcedureKind::Approach] {
            let (mut crew, _) = crew(on, &[&to_third]);
            crew.open(kind);
            crew.work(&[Act::Enter]);
            assert!(crew.loading().has_none);
            assert_eq!((crew.trouble(), crew.loading().selection), (None, None));
            assert_eq!(crew.loading().cursor, Cursor::Airport);
            // Its box says so when it is turned there too, and another airport is not said to have none.
            crew.work(&[Act::LargeFms(5), Act::SmallFms(1)]);
            assert!(crew.loading().has_none && crew.loading().list.is_none());
            crew.work(&[Act::LargeFms(-5), Act::SmallFms(1)]);
            assert!(!crew.loading().has_none);
        }
    }
}

/// Some of its legs come and then the database fails: nothing of it is shown and nothing loaded.
#[test]
fn a_procedure_that_cannot_be_read_whole_is_not_loaded() {
    for on in BOTH {
        for kind in KINDS {
            let (mut crew, world) = crew(on, &[&two_points]);
            let before = crew.legs();
            crew.open(kind);
            world.0.fails.set(Fails::Legs);
            crew.work(&[Act::Enter]);
            assert_eq!(crew.loading().sequence.all, 0);
            assert_eq!(crew.loading().frequency, None);
            crew.work(&[Act::Enter]);
            assert_eq!(crew.trouble(), Some(Trouble::Unreadable));
            crew.work(&[Act::Clear]);
            assert_eq!(crew.trouble(), None);
            assert!(crew.loading().list.is_some());
            crew.go_on_in_spite_of(Trouble::Unreadable);
            assert_eq!(crew.legs(), before);
            assert_eq!(crew.loaded(), [None, None, None]);
        }
    }
}

impl Crew {
    /// Leaves the list and presses the button all the same.
    fn go_on_in_spite_of(&mut self, trouble: Trouble) {
        self.work(&[Act::PushFms]);
        self.go_to(Cursor::Load);
        self.work(&[Act::Enter]);
        assert_eq!(self.trouble(), Some(trouble));
        self.work(&[Act::Enter]);
        assert!(self.is_open());
    }
}

/// It fails only when the crew presses the button, and once it can be read again the same button loads.
///
/// [2: PRC-111 failure]
#[test]
fn a_database_that_fails_before_loading_loads_nothing() {
    for on in BOTH {
        for fails in [Fails::Lists, Fails::Legs, Fails::All] {
            let (mut crew, world) = crew(on, &[&two_points]);
            crew.open(ProcedureKind::Departure);
            crew.work(&[Act::Enter]);
            crew.pick("WEST2");
            world.0.fails.set(fails);
            crew.work(&[Act::Enter]);
            assert_eq!(crew.trouble(), Some(Trouble::Unreadable));
            assert_eq!(crew.loaded(), [None, None, None]);
            world.0.fails.set(Fails::Nothing);
            crew.work(&[Act::Enter]);
            crew.work(&[Act::Enter]);
            assert_eq!(crew.loaded(), [Some("WEST2".to_owned()), None, None]);
        }
    }
}

/// A new edition has the final fix elsewhere. The crew is shown that first, and then it can be loaded.
///
/// [2: PRC-111]
#[test]
fn an_approach_that_has_changed_is_shown_before_it_is_loaded() {
    for on in BOTH {
        let (mut crew, world) = crew(on, &[&two_points]);
        crew.open(ProcedureKind::Approach);
        crew.work(&[Act::Enter]);
        crew.pick("RNAV 18");
        crew.pick("BEGIN");
        crew.go_to(Cursor::Load);
        let before = sequence(&crew.loading());
        world.0.moved_deg.set(-0.05);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.trouble(), Some(Trouble::Changed));
        assert_ne!(sequence(&crew.loading()), before);
        assert_eq!(crew.loaded(), [None, None, None]);
        crew.work(&[Act::Enter]);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.loaded(), [None, None, Some("RNAV 18".to_owned())]);
    }
}

/// Its legs are the same, and something else of what the page shows or asks is not: how it guides, its frequency, or
/// that it is not to be flown by satellites alone. What is asked already is not answered for something else either.
///
/// [2: PRC-111 limit]
#[test]
fn what_an_approach_is_has_changed_and_its_legs_have_not() {
    use ApproachGuidance::{Ils, Lnav, Lpv, Vor};
    let guides = |world: &Shared, title: &str, guidance| {
        let mut rows = world.0.rows.borrow_mut();
        rows.iter_mut()
            .find(|row| row.title == title)
            .unwrap()
            .guidance = guidance;
    };
    let lowers = |world: &Shared| guides(world, "RNAV 18", Lnav);
    let asks = |world: &Shared| guides(world, "RNAV 18", Vor);
    let asks_no_more = |world: &Shared| guides(world, "ILS 36", Lpv);
    let tunes = |world: &Shared| world.0.localizer_khz.set(111_100);
    type Change<'a> = (&'a str, bool, &'a dyn Fn(&Shared));
    let changes: [Change<'_>; 5] = [
        ("RNAV 18", false, &lowers),
        ("RNAV 18", false, &asks),
        ("ILS 36", true, &asks_no_more),
        ("ILS 36", false, &tunes),
        ("ILS 36", true, &tunes),
    ];
    for on in BOTH {
        for (title, is_asked, change) in changes {
            let (mut crew, world) = crew(on, &[&two_points]);
            crew.choose_approach(title, "BEGIN", Cursor::Load);
            if is_asked {
                crew.work(&[Act::Enter]);
                assert!(matches!(crew.loading().over, Some(Over::Monitoring { .. })));
            }
            let before = crew.loading();
            change(&world);
            crew.work(&[Act::Enter]);
            assert_eq!(crew.trouble(), Some(Trouble::Changed), "{title}");
            assert_eq!(crew.loaded(), [None, None, None]);
            let after = crew.loading();
            let shown = |page: &LoadingPage| {
                let titled = page.selection.unwrap().titled;
                (titled.guidance, page.frequency)
            };
            assert_ne!(shown(&after), shown(&before));
            // It stays on what was chosen, and is loaded as it is now.
            assert_eq!(crew.chosen()[2], "BEGIN");
            crew.work(&[Act::Enter]);
            crew.work(&[Act::Enter]);
            if crew.is_open() {
                let guidance = after.selection.unwrap().titled.guidance;
                assert!([Ils, Vor].contains(&guidance));
                crew.work(&[Act::Enter]);
            }
            assert_eq!(crew.loaded(), [None, None, Some(title.to_owned())]);
        }
    }
}

/// The new edition has not got it any more, and the list has other lines than those that are shown.
#[test]
fn a_procedure_that_has_gone_is_not_loaded() {
    for on in BOTH {
        let (mut crew, world) = crew(on, &[&two_points]);
        crew.open(ProcedureKind::Departure);
        crew.work(&[Act::Enter]);
        world.0.rows.borrow_mut().retain(|row| row.title != "AWAY4");
        crew.work(&[Act::Enter]);
        assert_eq!(crew.trouble(), Some(Trouble::Changed));
        assert_eq!(crew.list(), ["WEST2"]);
        assert_eq!(crew.chosen(), ["WEST2", "ALL", "-"]);
        crew.work(&[Act::Clear]);
        crew.pick("WEST2");
        world.0.rows.borrow_mut().clear();
        crew.work(&[Act::Enter]);
        assert_eq!(crew.trouble(), Some(Trouble::Changed));
        assert_eq!(crew.loaded(), [None, None, None]);
    }
}

/// Two approaches have one title, and one runway or two. Both are in the list, and each has its own legs.
#[test]
fn two_of_one_name_are_told_apart_by_their_legs() {
    for (on, runway) in BOTH.into_iter().flat_map(|on| [(on, "36"), (on, "18")]) {
        let (mut crew, world) = crew(on, &[&two_points]);
        let mut second = world.0.rows.borrow().last().unwrap().clone();
        (second.key, second.transitions) = ("I36B", std::vec!["OTHER"]);
        second.runway = Some(runway);
        world.0.rows.borrow_mut().push(second);
        crew.open(ProcedureKind::Approach);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.list()[..2], ["ILS 36", "ILS 36"]);
        // They stand by their runways.
        let place = i8::from(runway == "36");
        crew.work(&[Act::SmallFms(place), Act::Enter]);
        assert_eq!(crew.list(), ["-", "OTHER"]);
        crew.pick("OTHER");
        crew.go_to(Cursor::Load);
        crew.work(&[Act::Enter]);
        crew.work(&[Act::Enter]);
        let plan = crew.flight.deck.navigation().plan();
        let loaded = plan.procedure(ProcedureKind::Approach).unwrap();
        assert_eq!(loaded.key.as_str(), "I36B");
    }
}

/// Two departures have one title and are both for every runway. Nothing is guessed: both are in the list.
#[test]
fn two_departures_of_one_name_are_both_there() {
    for on in BOTH {
        let (mut crew, world) = crew(on, &[&two_points]);
        let mut second = world.0.rows.borrow().first().unwrap().clone();
        (second.key, second.transitions) = ("D1B", std::vec!["NORTH"]);
        world.0.rows.borrow_mut().push(second);
        crew.open(ProcedureKind::Departure);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.list(), ["AWAY4", "WEST2", "WEST2"]);
        crew.work(&[Act::SmallFms(1)]);
        assert_eq!(crew.chosen(), ["WEST2", "ALL", "-"]);
        crew.work(&[Act::SmallFms(1)]);
        assert_eq!(crew.chosen(), ["WEST2", "ALL", "NORTH"]);
    }
}

/// Two departures have one title. One leads from both runways, and the other from the second alone.
///
/// [2: PRC-110 limit]
#[test]
fn a_second_departure_of_one_name_is_there_for_the_runway_that_it_serves() {
    for on in BOTH {
        let (mut crew, world) = crew(on, &[&two_points]);
        let mut rows = Vec::new();
        for (key, runway, transition) in [
            ("A01", "01", "FIRST"),
            ("A19", "19", "FIRST"),
            ("B19", "19", "OTHER"),
        ] {
            let mut row = world.0.rows.borrow().first().unwrap().clone();
            (row.key, row.runway, row.transitions) = (key, Some(runway), std::vec![transition]);
            rows.push(row);
        }
        *world.0.rows.borrow_mut() = rows;
        crew.open(ProcedureKind::Departure);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.list(), ["WEST2", "WEST2"]);
        assert_eq!(crew.chosen(), ["WEST2", "01", "FIRST"]);
        crew.work(&[Act::SmallFms(1)]);
        assert_eq!(crew.chosen(), ["WEST2", "19", "OTHER"]);
        crew.work(&[Act::SmallFms(-1), Act::Enter]);
        assert_eq!(crew.list(), ["01", "19"]);
        crew.work(&[Act::SmallFms(1)]);
        assert_eq!(crew.chosen(), ["WEST2", "19", "FIRST"]);
    }
}

/// It has more legs than any that the lists here can hold.
///
/// [2: PRC-111 limit]
#[test]
fn a_procedure_that_is_too_long_is_not_loaded() {
    for on in BOTH {
        let (mut crew, world) = crew(on, &[]);
        world.0.more_legs.set(200);
        crew.open(ProcedureKind::Departure);
        crew.work(&[Act::SmallFms(1)]);
        crew.work(&[Act::SmallFms(1)]);
        crew.work(&[Act::Enter]);
        crew.pick("WEST2");
        assert_eq!(crew.trouble(), Some(Trouble::TooMany));
        crew.work(&[Act::Enter]);
        assert_eq!(crew.trouble(), None);
        assert_eq!(crew.loading().sequence.all, 0);
        crew.go_on_in_spite_of(Trouble::TooMany);
        assert_eq!(crew.loaded(), [None, None, None]);
        assert!(crew.legs().is_empty());
    }
}

/// The plan has no room for it, and stays as it was.
#[test]
fn a_plan_that_is_full_takes_no_procedure() {
    let full = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.set_destination(airport("BBBB", 4.0), numbers)?;
        for place in 0..LEGS - 2 {
            let north = 1.0 + place as f64 * 0.001;
            plan.add(fix(&std::format!("P{place}"), north), numbers)?;
        }
        Ok(())
    };
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&full]);
        let before = crew.legs();
        crew.open(ProcedureKind::Approach);
        crew.work(&[Act::Enter]);
        crew.pick("RNAV 18");
        crew.pick("BEGIN");
        crew.go_to(Cursor::Activate);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.trouble(), Some(Trouble::Plan(PlanFault::Full)));
        assert_eq!(crew.legs(), before);
        assert_eq!(crew.loaded(), [None, None, None]);
    }
}

/// Nobody knows where the aircraft is, so there is no way to the first waypoint: it is not loaded either, as the crew
/// has asked for both.
///
/// [2: PRC-075 invalid]
#[test]
fn an_approach_is_not_begun_without_a_position() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.flight.at = None;
        crew.open(ProcedureKind::Approach);
        crew.work(&[Act::Enter]);
        crew.pick("RNAV 18");
        crew.pick("BEGIN");
        crew.go_to(Cursor::Activate);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.trouble(), Some(Trouble::Plan(PlanFault::NoPosition)));
        assert_eq!(crew.loaded(), [None, None, None]);
        crew.work(&[Act::Enter]);
        crew.work(&[Act::LargeFms(-1), Act::Enter]);
        assert_eq!(crew.loaded(), [None, None, Some("RNAV 18".to_owned())]);
    }
}
