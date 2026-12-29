// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What stands in the boxes and the lists, and what loading makes of the ends of the plan.

use avionics_base::navdata::ApproachGuidance;

use super::world::Row;
use super::*;

/// There are more than ten approaches. The highlighted one is chosen with its first transition, and its legs are there.
///
/// [2: PRC-107]
#[test]
fn what_is_highlighted_is_chosen_at_once() {
    for on in BOTH {
        let (mut crew, world) = crew(on, &[&two_points]);
        for title in ["ILS 01", "ILS 02", "ILS 03", "ILS 04"] {
            let mut another = world.0.rows.borrow().last().unwrap().clone();
            (another.key, another.title) = (title, title);
            world.0.rows.borrow_mut().push(another);
        }
        crew.open(ProcedureKind::Approach);
        crew.work(&[Act::Enter]);
        let list = |crew: &Crew| {
            let list = crew.loading().list.unwrap();
            (list.above, list.selected, list.all)
        };
        assert_eq!(list(&crew), (0, 0, 12));
        assert_eq!(crew.chosen(), ["ILS 01", "36", "-"]);
        crew.work(&[Act::SmallFms(10)]);
        assert_eq!(list(&crew), (1, 10, 12));
        assert_eq!(crew.chosen(), ["VISUAL 18", "18", "STRAIGHT"]);
        assert_eq!(sequence(&crew.loading())[0].0, "STRGHT");
        // No more of them move than that needs, and beyond the last there is none.
        crew.work(&[Act::LargeFms(-9)]);
        assert_eq!(list(&crew), (1, 1, 12));
        crew.work(&[Act::LargeFms(90)]);
        assert_eq!(list(&crew), (2, 11, 12));
        for closes in [Act::PushFms, Act::Clear] {
            let before = crew.chosen();
            crew.work(&[closes]);
            assert_eq!((crew.loading().list, crew.chosen()), (None, before));
            crew.work(&[Act::SmallFms(1)]);
            assert!(crew.loading().list.is_some());
        }
        crew.work(&[Act::Clear]);
        crew.work(&[Act::Clear]);
        assert!(!crew.is_open());
    }
}

/// The way by vectors is the first, and of a visual approach the last.
///
/// [2: PRC-110]
#[test]
fn the_transitions_of_an_approach_have_an_order() {
    for on in BOTH {
        let (mut crew, world) = crew(on, &[&two_points]);
        let mut second = world.0.rows.borrow().last().unwrap().clone();
        (second.key, second.transitions) = ("I36B", std::vec!["SOME", "OTHER"]);
        world.0.rows.borrow_mut().push(second);
        crew.open(ProcedureKind::Approach);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.list()[..2], ["ILS 36", "ILS 36"]);
        crew.work(&[Act::SmallFms(1), Act::Enter]);
        assert_eq!(crew.list(), ["-", "OTHER", "SOME"]);
        crew.work(&[Act::SmallFms(1)]);
        assert_eq!(sequence(&crew.loading())[0].0, "OTHER");
        crew.work(&[Act::Clear]);
        crew.work(&[Act::LargeFms(-1), Act::SmallFms(1)]);
        crew.pick("VISUAL 18");
        assert_eq!(crew.list(), ["STRAIGHT", "-"]);
    }
}

/// From the third airport to the third one, and what is loaded belongs to the other two.
///
/// [2: PRC-113]
#[test]
fn a_procedure_brings_its_airport_to_the_end_of_the_plan() {
    let third = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.set_origin(airport("CCCC", 6.0), numbers)?;
        plan.set_destination(airport("CCCC", 6.0), numbers)
    };
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&third]);
        let ends = |crew: &Crew| {
            let plan = crew.flight.deck.navigation().plan();
            [plan.origin(), plan.destination()].map(|end| {
                let end = end.unwrap();
                let runway = end.runway.as_ref();
                let runway = runway.map(|runway| runway.ident.as_str().to_owned());
                (end.airport.ident.as_str().to_owned(), runway)
            })
        };
        // The airport is entered by its first letter.
        let mut load = |kind, letter, title: &str| {
            crew.open(kind);
            crew.work(&[Act::SmallFms(1)]);
            crew.work(&[Act::SmallFms(letter)]);
            crew.work(&[Act::Enter]);
            crew.pick(title);
            for _ in 0..2 {
                if crew.loading().list.is_some() {
                    crew.work(&[Act::Enter]);
                }
            }
            crew.go_to(Cursor::Load);
            crew.work(&[Act::Enter]);
            assert!(!crew.is_open());
            ends(&crew)
        };
        let end = |ident: &str, runway: Option<&str>| (ident.to_owned(), runway.map(str::to_owned));
        let origin = end("AAAA", Some("RW01"));
        assert_eq!(
            load(ProcedureKind::Departure, 1, "AWAY4"),
            [origin.clone(), end("CCCC", None)]
        );
        let arrived = load(ProcedureKind::Arrival, 2, "INTO3");
        assert_eq!((&arrived[0], arrived[1].0.as_str()), (&origin, "BBBB"));
        assert_eq!(load(ProcedureKind::Approach, 2, "RNAV 18"), arrived);
    }
}

/// An arrival and an approach have one airport in common. The one that is there has to go before the other one of another
/// airport comes, and the crew is told which that is.
///
/// [2: PRC-113 limit]
#[test]
fn a_plan_ends_at_one_airport_alone() {
    use ProcedureKind::{Approach, Arrival};
    for on in BOTH {
        for (first, second) in [(Arrival, Approach), (Approach, Arrival)] {
            let (mut crew, world) = crew(on, &[&two_points]);
            for row in world.0.rows.borrow_mut().iter_mut() {
                if row.kind == second {
                    row.airport = "CCCC";
                }
            }
            crew.load_first(first);
            let before = (crew.legs(), crew.loaded());
            crew.open(second);
            crew.work(&[Act::SmallFms(1)]);
            crew.work(&[Act::SmallFms(3), Act::Enter]);
            crew.load_what_is_first();
            assert_eq!(crew.trouble(), Some(Trouble::Elsewhere(first)));
            assert_eq!((crew.legs(), crew.loaded()), before);
            crew.work(&[Act::Enter]);
            assert_eq!(crew.trouble(), None);
        }
    }
}

impl Crew {
    /// Loads what the airport of the plan has first of this kind.
    fn load_first(&mut self, kind: ProcedureKind) {
        self.open(kind);
        self.work(&[Act::Enter]);
        self.load_what_is_first();
        assert!(!self.is_open());
    }

    /// Goes through the lists and presses the button, with a yes to what is asked.
    fn load_what_is_first(&mut self) {
        while self.loading().list.is_some() {
            self.work(&[Act::Enter]);
        }
        self.go_to(Cursor::Load);
        self.work(&[Act::Enter]);
        if self.is_open() && self.trouble().is_none() {
            self.work(&[Act::Enter]);
        }
    }

    /// The names of the legs in sight, and which of all is highlighted.
    fn in_sight(&self) -> (Vec<String>, usize) {
        let sequence = self.loading().sequence;
        let lines = sequence.lines.iter().flatten();
        let lines = lines.map(|line| words_of(&line.name)).collect();
        (lines, sequence.selected)
    }
}

/// The large ring leads to the legs, and the small one through them. Not one of them is passed over, and what is chosen
/// stays.
///
/// [2: PRC-120]
#[test]
fn the_small_ring_goes_through_the_legs() {
    for on in BOTH {
        for (kind, steps) in [(ProcedureKind::Departure, 7), (ProcedureKind::Approach, 4)] {
            let (mut crew, world) = crew(on, &[&two_points]);
            world.0.more_legs.set(4);
            crew.open(kind);
            crew.work(&[Act::Enter]);
            while crew.loading().list.is_some() {
                crew.work(&[Act::Enter]);
            }
            let is_departure = kind == ProcedureKind::Departure;
            // ENT has passed over the legs.
            let behind = if is_departure {
                Cursor::Load
            } else {
                Cursor::Minimum
            };
            assert_eq!(crew.loading().cursor, behind);
            crew.work(&[Act::LargeFms(-9)]);
            crew.go_to(Cursor::Sequence);
            let chosen = crew.chosen();
            let all = crew.loading().sequence.all;
            let (first, at) = crew.in_sight();
            assert_eq!(at, 0);
            let mut seen = first.clone();
            for place in 1..all {
                crew.work(&[Act::SmallFms(1)]);
                let (lines, at) = crew.in_sight();
                let above = crew.loading().sequence.above;
                assert_eq!((at, above), (place, (place + 1).saturating_sub(steps)));
                seen.truncate(above);
                seen.extend(lines);
            }
            let whole = if is_departure {
                std::vec![
                    "RW01", "6368ft", "MANSEQ", "AWAY", "EAST", "M0", "M1", "M2", "M3"
                ]
            } else {
                std::vec!["FINAL", "RW36", "GOING"]
            };
            assert_eq!(seen, whole);
            // The last leg and the first one are the ends.
            crew.work(&[Act::SmallFms(1)]);
            assert_eq!(crew.in_sight().1, all - 1);
            crew.work(&[Act::SmallFms(-40)]);
            assert_eq!(crew.in_sight(), (first, 0));
            crew.work(&[Act::Enter]);
            assert_eq!(crew.loading().cursor, Cursor::Load);
            assert_eq!(crew.chosen(), chosen);
            crew.work(&[Act::Enter]);
            if crew.is_open() {
                crew.work(&[Act::Enter]);
            }
            assert!(!crew.is_open());
        }
    }
}

/// While the database cannot be read, or has another edition, the legs in sight stay and no others come.
///
/// [2: PRC-120 failure]
#[test]
fn legs_that_cannot_be_read_do_not_come_into_sight() {
    for on in BOTH {
        let (mut crew, world) = crew(on, &[&two_points]);
        world.0.more_legs.set(4);
        crew.open(ProcedureKind::Departure);
        crew.work(&[Act::Enter]);
        crew.pick("WEST2");
        crew.work(&[Act::LargeFms(-1)]);
        assert_eq!(crew.loading().cursor, Cursor::Sequence);
        let before = crew.in_sight();
        world.0.fails.set(Fails::Legs);
        crew.work(&[Act::SmallFms(20)]);
        assert_eq!(crew.in_sight(), before);
        world.0.fails.set(Fails::Nothing);
        world.0.more_legs.set(5);
        crew.work(&[Act::SmallFms(20)]);
        assert_eq!(crew.in_sight(), before);
        // The button takes note of the new edition, and says so.
        crew.go_to(Cursor::Load);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.trouble(), Some(Trouble::Changed));
        assert_eq!(crew.loading().sequence.all, 9);
    }
}

/// The new edition has fewer legs than there were above those in sight. The crew sees all of them before it can load them.
///
/// [2: PRC-111 limit] [2: PRC-120 limit]
#[test]
fn a_shorter_edition_is_shown_from_its_first_leg() {
    for on in BOTH {
        let (mut crew, world) = crew(on, &[&two_points]);
        world.0.more_legs.set(9);
        crew.open(ProcedureKind::Departure);
        crew.work(&[Act::Enter]);
        crew.pick("WEST2");
        crew.work(&[Act::LargeFms(-1)]);
        crew.work(&[Act::SmallFms(20)]);
        assert_eq!(crew.loading().sequence.above, 6);
        world.0.more_legs.set(0);
        crew.go_to(Cursor::Load);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.trouble(), Some(Trouble::Changed));
        let whole = ["AAAA", "6368ft", "MANSEQ", "AWAY"].map(str::to_owned);
        assert_eq!(crew.in_sight().0, whole);
        assert_eq!(crew.loading().sequence.above, 0);
        // With one that is not so short the last leg stays at the end of the box.
        crew.work(&[Act::Enter]);
        world.0.more_legs.set(9);
        crew.work(&[Act::Enter]);
        crew.work(&[Act::Enter]);
        crew.work(&[Act::LargeFms(-1)]);
        crew.work(&[Act::SmallFms(20)]);
        world.0.more_legs.set(6);
        crew.go_to(Cursor::Load);
        crew.work(&[Act::Enter]);
        let shown = crew.loading().sequence;
        assert_eq!((shown.all, shown.above), (10, 3));
        assert_eq!(crew.in_sight().0.last().unwrap(), "M5");
    }
}

/// What begins an approach does not depend on which of its legs are in sight.
///
/// [2: PRC-120]
#[test]
fn an_approach_begins_with_its_first_leg_wherever_the_cursor_stands() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.choose_approach("VOR 18", "BEGIN", Cursor::Load);
        let begins = |crew: &Crew| crew.loading().sequence.begins;
        assert_eq!(begins(&crew), Some(FixRole::Initial));
        crew.work(&[Act::LargeFms(-9)]);
        crew.go_to(Cursor::Sequence);
        crew.work(&[Act::SmallFms(9)]);
        assert_eq!(crew.loading().sequence.above, 1);
        assert_eq!(begins(&crew), Some(FixRole::Initial));
        crew.work(&[Act::Clear]);
        crew.choose_approach("VOR 18", "-", Cursor::Load);
        assert_eq!(begins(&crew), Some(FixRole::Final));
    }
}

/// AAAA with so many departures, each of which leads from every one of so many runways.
fn large(departures: usize, runways: &[&'static str]) -> Vec<Row> {
    let of = |place: usize, runway| {
        let title: &'static str = std::format!("BIG{place:03}").leak();
        let key: &'static str = std::format!("{title}.RW{runway}").leak();
        Row {
            airport: "AAAA",
            key,
            title,
            kind: ProcedureKind::Departure,
            runway: Some(runway),
            guidance: ApproachGuidance::Lnav,
            transitions: std::vec!["NORTH"],
        }
    };
    let all =
        (0..departures).flat_map(|place| runways.iter().map(move |runway| of(place, *runway)));
    all.collect()
}

/// Its list has a line for each, however many runways it leads from. More than the lists can hold are told, and none of
/// them is chosen.
///
/// [2: PRC-001 limit]
#[test]
fn a_large_airport_has_all_its_departures() {
    const RUNWAYS: [&str; 16] = [
        "01L", "01R", "02L", "02R", "03L", "03R", "04L", "04R", "19L", "19R", "20L", "20R", "21L",
        "21R", "22L", "22R",
    ];
    for on in BOTH {
        for departures in [22, 60] {
            let (mut crew, world) = crew(on, &[&two_points]);
            *world.0.rows.borrow_mut() = large(departures, &RUNWAYS);
            crew.open(ProcedureKind::Departure);
            crew.work(&[Act::Enter]);
            assert_eq!(crew.loading().list.unwrap().all, departures);
            crew.work(&[Act::SmallFms(100)]);
            let last = std::format!("BIG{:03}", departures - 1);
            assert_eq!(crew.chosen(), [last.as_str(), "01L", "NORTH"]);
            crew.work(&[Act::Enter]);
            assert_eq!(crew.loading().list.unwrap().all, RUNWAYS.len());
            crew.work(&[Act::SmallFms(15)]);
            crew.work(&[Act::Enter]);
            assert_eq!(crew.chosen()[1], "22R");
            crew.work(&[Act::Enter]);
            assert_eq!(crew.loaded(), [Some(last), None, None]);
        }
        let (mut crew, world) = crew(on, &[&two_points]);
        *world.0.rows.borrow_mut() = large(200, &RUNWAYS[..1]);
        crew.open(ProcedureKind::Departure);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.trouble(), Some(Trouble::TooMany));
        assert_eq!(crew.loading().selection, None);
    }
}
