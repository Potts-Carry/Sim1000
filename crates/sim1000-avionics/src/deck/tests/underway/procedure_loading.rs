// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A departure, an arrival and an approach are chosen from the database and loaded, from either display.

use avionics_plan::PlanLeg;

use super::direct_to::{BOTH, Crew};
use super::*;
use crate::flight_display::Window;
use crate::leg_name::{LegEnd, LegName};
use crate::plan_work::{PlanFault, PlanWindow};
use crate::procedure_loading::{Cursor, Item, LoadingPage, Over, Trouble};
use crate::softkeys::levels::Look;
use world::{Fails, Shared};

mod another;
mod approaches;
mod begun;
mod boxes;
mod checklists;
mod departures;
mod failing;
mod handed_over;
mod lacks;
mod minimums;
mod on_map;
mod removals;
mod retained;
mod stored;
mod tuned;
mod viewed;
mod world;

/// A crew with the plan and the database of these tests, and the database for the test.
fn crew(on: Display, changes: &[Change<'_>]) -> (Crew, Shared) {
    let world = Shared::new();
    let mut crew = Crew::with(on, changes);
    crew.database = Box::new(world.clone());
    (crew, world)
}

/// On the leg to the final fix of this approach, 17 miles before the fix, with both radios tuned to the localizer. The
/// plan is the source.
pub(super) fn on_the_line(title: &str) -> Crew {
    let (crew, _) = handed_over::on_the_way(title, handed_over::TO_IT);
    crew
}

impl Crew {
    /// The page on which something is loaded, on one of the displays.
    fn loading_on(&self, display: Display) -> Option<LoadingPage> {
        match display {
            Display::Flight => {
                let unit = self.flight.deck.flight_display().unwrap().unit;
                match unit.shown().window {
                    Some(Window::Loading(page)) => Some(page),
                    _ => None,
                }
            }
            Display::MultiFunction => self.page().loading().copied(),
        }
    }

    fn loading(&self) -> LoadingPage {
        self.loading_on(self.on).unwrap()
    }

    /// Why nothing could be chosen or loaded.
    fn trouble(&self) -> Option<Trouble> {
        match self.loading().over {
            Some(Over::Trouble(trouble)) => Some(trouble),
            _ => None,
        }
    }

    /// Opens the page of this kind through the window with the options.
    fn open(&mut self, kind: ProcedureKind) {
        // Down to the last option, and from there up.
        let up = match kind {
            ProcedureKind::Departure => 0,
            ProcedureKind::Arrival => -1,
            ProcedureKind::Approach => -2,
        };
        self.work(&[Act::Procedures]);
        self.work(&[Act::LargeFms(5), Act::LargeFms(up), Act::Enter]);
        assert_eq!(self.loading().kind, kind);
    }

    /// The lines of the list that is open.
    fn list(&self) -> Vec<String> {
        let list = self.loading().list.expect("no list is open");
        assert_eq!(list.lines.iter().flatten().count(), list.all.min(10));
        list.lines.iter().flatten().map(words).collect()
    }

    /// Chooses the line with these words from the open list, and confirms it.
    fn pick(&mut self, line: &str) {
        let place = self.list().iter().position(|one| one == line).unwrap();
        let list = self.loading().list.unwrap();
        let line = list.above.saturating_add(place);
        let clicks = line.checked_signed_diff(list.selected);
        let clicks = i8::try_from(clicks.unwrap()).unwrap();
        self.work(&[Act::SmallFms(clicks), Act::Enter]);
    }

    /// Turns the large ring to this box.
    fn go_to(&mut self, cursor: Cursor) {
        for _ in 0..9 {
            if self.loading().cursor == cursor {
                return;
            }
            self.work(&[Act::LargeFms(1)]);
        }
        panic!("{cursor:?} cannot be reached");
    }

    /// What is chosen: the title, the runway and the transition.
    fn chosen(&self) -> [String; 3] {
        let own = self.loading().selection.expect("nothing is chosen");
        [
            Item::Title(own.titled),
            Item::Runway(own.runway),
            Item::Transition(own.transition),
        ]
        .map(|item| words(&item))
    }

    /// The legs of the plan as the list names them.
    fn legs(&self) -> Vec<String> {
        let plan = self.flight.deck.navigation().plan();
        plan.legs().iter().map(named).collect()
    }

    /// The names of what is loaded: the departure, the arrival and the approach.
    fn loaded(&self) -> [Option<String>; 3] {
        let plan = self.flight.deck.navigation().plan();
        [
            ProcedureKind::Departure,
            ProcedureKind::Arrival,
            ProcedureKind::Approach,
        ]
        .map(|kind| Some(plan.procedure(kind)?.title.as_str().to_owned()))
    }

    fn is_open(&self) -> bool {
        self.loading_on(self.on).is_some()
    }
}

fn words(item: &Item) -> String {
    match item {
        Item::Title(titled) => titled.title.as_str().to_owned(),
        Item::Runway(runway) => runway.map_or("ALL".to_owned(), |ident| ident.as_str().to_owned()),
        Item::Transition(name) => name.map_or("-".to_owned(), |name| name.as_str().to_owned()),
    }
}

fn named(leg: &PlanLeg) -> String {
    words_of(&LegName::of(leg))
}

fn words_of(name: &LegName) -> String {
    match name.end {
        LegEnd::Point(ident) => ident.as_str().to_owned(),
        LegEnd::Altitude(feet) => std::format!("{feet}ft"),
        LegEnd::ByHand => "MANSEQ".to_owned(),
        LegEnd::Nameless => "?".to_owned(),
    }
}

/// What the lines of the sequence are called, with their courses and distances.
fn sequence(page: &LoadingPage) -> Vec<(String, Option<u16>, Option<f64>)> {
    let lines = page.sequence.lines.iter().flatten();
    lines
        .map(|line| {
            let nm = line.distance_nm.map(|nm| (nm * 10.0).round() / 10.0);
            (words_of(&line.name), line.course, nm)
        })
        .collect()
}

/// The page opens on the display where the key was pressed, and that of the other is not touched. `CLR` closes it.
#[test]
fn each_display_has_its_own_page() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.open(ProcedureKind::Departure);
        let is_open = |crew: &Crew| BOTH.map(|one| crew.loading_on(one).is_some());
        assert_eq!(is_open(&crew), BOTH.map(|one| one == on));
        crew.work(&[Act::Clear]);
        assert_eq!(is_open(&crew), [false; 2]);
    }
}

/// With nothing loaded the window opens on the first of the options that can be used.
///
/// [2: PRC-103]
#[test]
fn the_window_leads_to_the_page_of_each_kind() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.work(&[Act::Procedures]);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.loading().kind, ProcedureKind::Approach);
        crew.work(&[Act::Clear]);
        for kind in [ProcedureKind::Departure, ProcedureKind::Arrival] {
            crew.open(kind);
            crew.work(&[Act::Clear]);
        }
        assert!(!crew.is_open());
    }
}

/// The departure begins where the plan does, the others at its end.
///
/// [2: PRC-004]
#[test]
fn the_page_begins_with_the_airport_that_fits_the_plan() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        for (kind, ident) in [
            (ProcedureKind::Departure, "AAAA"),
            (ProcedureKind::Arrival, "BBBB"),
            (ProcedureKind::Approach, "BBBB"),
        ] {
            crew.open(kind);
            let page = crew.loading();
            assert_eq!(page.airport.unwrap().waypoint.ident.as_str(), ident);
            assert_eq!((page.cursor, page.selection), (Cursor::Airport, None));
            crew.work(&[Act::Clear]);
        }
    }
}

/// The plan is empty, and the crew enters the airport. It comes into the plan with the procedure.
///
/// [2: PRC-003]
#[test]
fn a_procedure_is_loaded_into_an_empty_plan() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[]);
        crew.open(ProcedureKind::Approach);
        assert_eq!(crew.loading().airport, None);
        // B, and the rest of the name comes by itself.
        crew.work(&[Act::SmallFms(1)]);
        crew.work(&[Act::SmallFms(2)]);
        let ident = crew.loading().airport.unwrap().waypoint.ident;
        assert_eq!(ident.as_str(), "BBBB");
        crew.work(&[Act::Enter]);
        crew.pick("ILS 36");
        crew.pick("BEGIN");
        crew.go_to(Cursor::Load);
        crew.work(&[Act::Enter]);
        crew.work(&[Act::Enter]);
        assert!(!crew.is_open());
        assert_eq!(crew.loaded(), [None, None, Some("ILS 36".to_owned())]);
        let plan = crew.flight.deck.navigation().plan();
        assert_eq!(plan.destination().unwrap().airport.ident.as_str(), "BBBB");
    }
}

/// [2: PRC-020] [2: PRC-022]
#[test]
fn the_softkeys_lead_to_the_other_kinds_and_back() {
    let (mut crew, _) = crew(Display::MultiFunction, &[&two_points]);
    crew.open(ProcedureKind::Departure);
    let labels = |crew: &Crew| -> Vec<_> {
        let row = crew.page().softkeys;
        let keys = (1..).zip(row).filter_map(|(slot, key)| Some((slot, key?)));
        keys.map(|(slot, key)| (slot, key.label, key.bar)).collect()
    };
    let all = |departure, arrival, approach| {
        std::vec![
            (6, "DP", Some(departure)),
            (7, "STAR", Some(arrival)),
            (8, "APR", Some(approach)),
            (11, "Go Back", None),
            (12, "Checklist", None),
        ]
    };
    assert_eq!(labels(&crew), all(true, false, false));
    crew.work(&[Act::Softkey(7)]);
    assert_eq!(crew.loading().kind, ProcedureKind::Arrival);
    assert_eq!(labels(&crew), all(false, true, false));
    crew.work(&[Act::Softkey(8)]);
    assert_eq!(crew.loading().kind, ProcedureKind::Approach);
    assert_eq!(labels(&crew), all(false, false, true));
    // There is no checklist yet.
    assert_eq!(crew.page().softkeys[11].unwrap().look, Look::Subdued);
    crew.work(&[Act::Softkey(12)]);
    crew.work(&[Act::Softkey(6)]);
    assert_eq!(crew.loading().kind, ProcedureKind::Departure);
    // While a list is open there are none, and nothing happens under them.
    crew.work(&[Act::Enter]);
    assert_eq!(labels(&crew), []);
    crew.work(&[Act::Softkey(8)]);
    crew.work(&[Act::Softkey(11)]);
    assert_eq!(crew.list(), ["AWAY4", "WEST2"]);
    crew.work(&[Act::Clear]);
    crew.work(&[Act::Softkey(11)]);
    assert!(!crew.is_open());
    assert_ne!(crew.page().softkeys[5].map(|key| key.label), Some("DP"));
}
