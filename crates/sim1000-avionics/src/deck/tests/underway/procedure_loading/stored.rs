// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A departure, an arrival and an approach are loaded into a stored plan, come back with it, and go out of it again.
//! The plan that is flown stays as it is.

use super::*;
use crate::menu::Menu;
use crate::plan_list::Line;
use crate::plan_work::{PlanOption, PlanQuestion};
use crate::stored_plans::StoredFault;
use crate::stored_plans::tests::plan;

mod editions;

/// The softkey and the option of the menu that lead to the page of each kind, and the option that takes it out.
const WAYS: [(ProcedureKind, u8, [&str; 2]); 3] = [
    (
        ProcedureKind::Departure,
        6,
        ["Load Departure", "Remove Departure"],
    ),
    (
        ProcedureKind::Arrival,
        7,
        ["Load Arrival", "Remove Arrival"],
    ),
    (
        ProcedureKind::Approach,
        8,
        ["Load Approach", "Remove Approach"],
    ),
];

/// The softkeys of the page with all stored plans.
const EDIT: Act = Act::Softkey(7);
const ACTIVATE: Act = Act::Softkey(5);

/// With a plan from AAAA to BBBB in the memory, which is open on the page, while another one is flown.
fn opened() -> (Crew, Shared) {
    stored_as(&[&two_points])
}

/// The same with the plan that these `changes` make in the memory.
fn stored_as(changes: &[Change<'_>]) -> (Crew, Shared) {
    let (mut crew, world) = crew(Display::MultiFunction, &[&two_points]);
    crew.flight.activate(1);
    crew.flight.stored.keep(&plan(changes)).unwrap();
    crew.work(&[Act::FlightPlan, Act::SmallFms(2)]);
    crew.work(&[Act::PushFms, EDIT]);
    assert_eq!(crew.page().title, "Stored Flight Plan");
    (crew, world)
}

impl Crew {
    /// The points of the stored plan that is open, as the page has them, with the lines of the procedures in capitals.
    fn stored_lines(&self) -> String {
        let plan = self.page().plan.unwrap();
        let line = |line: Line| match line {
            Line::Procedure(kind) => Some(std::format!("{kind:?}").to_uppercase()),
            Line::Point(point) => Some(words_of(&point.name)),
            Line::Heading { .. } | Line::Enroute | Line::Room => None,
        };
        let lines: Vec<_> = plan.lines.into_iter().flatten().filter_map(line).collect();
        lines.join(" ")
    }

    /// The name of the procedure of this kind in the plan as it is stored.
    fn on_the_shelf(&self, kind: ProcedureKind) -> Option<String> {
        let plan = self.flight.stored.on_the_shelf(0);
        Some(plan.procedure(kind)?.title.as_str().to_owned())
    }

    /// Chooses what this kind has first in its lists, and loads it.
    fn load_the_first(&mut self) {
        for _ in 0..9 {
            self.work(&[Act::Enter]);
            if !self.is_open() {
                return;
            }
        }
        panic!("{:?}", self.loading().cursor);
    }

    fn choose_from_the_menu(&mut self, label: &str) {
        self.work(&[Act::Menu]);
        for _ in 0..20 {
            if self.page().menu.as_ref().and_then(Menu::chosen) == Some(label) {
                self.work(&[Act::Enter]);
                return;
            }
            self.work(&[Act::SmallFms(1)]);
        }
        panic!("{label} cannot be chosen");
    }

    /// Pushes the knob until the list of all plans is there. The first push takes the cursor away.
    fn close_it(&mut self) {
        for _ in 0..3 {
            if self.page().title == "Flight Plan Catalog" {
                return;
            }
            self.work(&[Act::PushFms]);
        }
        panic!("{} does not close", self.page().title);
    }

    /// Leaves the page, and opens the plan again.
    fn open_again(&mut self) {
        self.close_it();
        self.work(&[EDIT]);
    }

    /// Leaves the page, and flies the plan.
    fn fly_it(&mut self) {
        self.close_it();
        self.work(&[ACTIVATE]);
        self.work(&[Act::Enter]);
    }

    /// How long the way along the plan is, in the list of all plans and on the page that works out a trip. The list is
    /// there again behind it.
    fn way_along_it(&mut self) -> [Option<f64>; 2] {
        self.close_it();
        self.work(&[Act::SmallFms(1)]);
        self.work(&[Act::SmallFms(-1)]);
        let in_the_list = self.page().catalogue.unwrap().info.unwrap().nm;
        // The key leads back to the page from which the crew came.
        self.work(&[Act::FlightPlan]);
        if self.page().trip.is_none() {
            self.work(&[Act::LargeFms(3), Act::SmallFms(-1)]);
            self.work(&[Act::PushFms, Act::SmallFms(1)]);
        }
        let page = self.page().trip.unwrap();
        assert_eq!(page.plan, 1);
        self.work(&[Act::FlightPlan]);
        self.work(&[Act::SmallFms(2)]);
        self.work(&[Act::PushFms]);
        [in_the_list, page.trip.distance]
    }

    fn said(&self) -> Option<PlanWindow> {
        self.page().plan.unwrap().window
    }
}

/// It is stored at once. Of an approach there is no minimum altitude and no `Activate?`: nobody flies it. The page of
/// the plan comes again, with the cursor on the line of what is new.
///
/// [2: PRC-024] [2: PRC-083]
#[test]
fn a_procedure_is_loaded_into_a_stored_plan() {
    for (kind, slot, [label, _]) in WAYS {
        for by_menu in [false, true] {
            let (mut crew, _) = opened();
            if by_menu {
                crew.choose_from_the_menu(label);
            } else {
                // Over another one, which is for the same plan.
                crew.work(&[Act::Softkey(8)]);
                crew.work(&[Act::Softkey(slot)]);
            }
            let page = crew.loading();
            assert_eq!((page.kind, page.minimum), (kind, None));
            let ident = page.airport.unwrap().waypoint.ident;
            let ends = [("AAAA", ProcedureKind::Departure)].contains(&(ident.as_str(), kind));
            assert!(ends || ident.as_str() == "BBBB");
            crew.work(&[Act::Enter]);
            crew.work(&[Act::Clear]);
            // Around all boxes and buttons.
            for _ in 0..12 {
                let cursor = crew.loading().cursor;
                assert!(![Cursor::Minimum, Cursor::Activate].contains(&cursor));
                crew.work(&[Act::LargeFms(1)]);
            }
            crew.go_to(Cursor::Load);
            crew.load_the_first();
            assert_eq!(crew.page().title, "Stored Flight Plan");
            let plan = crew.page().plan.unwrap();
            let line = plan.cursor.unwrap().line.checked_sub(plan.above).unwrap();
            assert_eq!(plan.lines[line], Some(Line::Procedure(kind)));
            assert_eq!(plan.window, None);
            assert!(crew.on_the_shelf(kind).is_some());
            assert_eq!(crew.legs(), ["AAAA", "ONE", "TWO", "BBBB"]);
            assert_eq!(crew.loaded(), [None, None, None]);
        }
    }
}

/// With one of each kind. The legs of the departure begin at the first line of the page.
fn with_all() -> (Crew, Shared) {
    with(&[8, 7, 6])
}

/// The same with those to which these softkeys lead.
fn with(slots: &[u8]) -> (Crew, Shared) {
    let (mut crew, world) = opened();
    for slot in slots.iter().copied() {
        crew.work(&[Act::Softkey(slot)]);
        crew.load_the_first();
    }
    (crew, world)
}

const LOADED: &str = "DEPARTURE RW01 6368ft MANSEQ AWAY EAST ONE TWO";

/// What is on the page is there again when it is opened another time, and is flown when the plan is. It comes from the
/// database as that has it then.
#[test]
fn a_stored_plan_comes_back_with_its_procedures() {
    let (mut crew, world) = with_all();
    let seen = crew.stored_lines();
    assert!(seen.starts_with(LOADED), "{seen}");
    crew.open_again();
    assert_eq!(crew.stored_lines(), seen);
    crew.fly_it();
    assert_eq!(
        crew.loaded(),
        ["AWAY4", "DOWN1", "ILS 36"].map(|name| Some(name.to_owned()))
    );
    let last = |crew: &Crew| {
        let plan = crew.flight.deck.navigation().plan();
        let leg = plan.legs().iter().find(|leg| named(leg) == "FINAL");
        leg.unwrap().ends_at().unwrap().at
    };
    let before = last(&crew);
    world.0.moved_deg.set(0.5);
    crew.work(&[ACTIVATE]);
    crew.work(&[Act::Enter]);
    assert!((last(&crew).lat_deg - before.lat_deg).abs() > 0.1);
}

/// Only once the plan is flown, and then as for an approach that is loaded: nobody has activated that yet.
///
/// [2: CNS-204 normal]
#[test]
fn an_approach_in_a_stored_plan_tunes_the_radios_when_that_is_flown() {
    let [[first, _], [second, _]] = tuned::HAD;
    for (presses, asked) in [
        (0, [tuned::active(first), tuned::active(second)]),
        (1, [tuned::STANDBY, tuned::active(second)]),
    ] {
        let (mut crew, _) = opened();
        crew.navigates_by(presses, tuned::HAD);
        crew.work(&[Act::Softkey(8)]);
        for _ in 0..9 {
            if crew.is_open() {
                crew.work(&[Act::Enter]);
                assert_eq!(crew.tunes(), [tuned::NOTHING; 2]);
            }
        }
        assert!(crew.on_the_shelf(ProcedureKind::Approach).is_some());
        crew.fly_it();
        assert_eq!(crew.loaded()[2].as_deref(), Some("ILS 36"));
        assert_eq!(crew.tunes(), asked, "{presses}");
        crew.asks_no_more();
    }
}

/// The database does not have it: it is made from the runway again.
#[test]
fn a_visual_approach_comes_back_too() {
    let (mut crew, _) = opened();
    crew.work(&[Act::Softkey(8)]);
    crew.work(&[Act::Enter]);
    crew.pick("VISUAL 36");
    crew.pick("STRAIGHT");
    crew.go_to(Cursor::Load);
    crew.load_the_first();
    crew.open_again();
    let seen = crew.stored_lines();
    assert!(seen.contains("APPROACH STRGHT FINAL"), "{seen}");
    crew.fly_it();
    assert_eq!(crew.loaded()[2].as_deref(), Some("VISUAL 36"));
}

/// By the line above its points and by the menu, from the plan that is stored and from no other.
#[test]
fn a_procedure_goes_out_of_a_stored_plan() {
    for (kind, _, [_, label]) in WAYS {
        for by_menu in [false, true] {
            let (mut crew, _) = with_all();
            let procedure = *crew.flight.stored.on_the_shelf(0).procedure(kind).unwrap();
            if by_menu {
                crew.choose_from_the_menu(label);
            } else {
                crew.work(&[Act::LargeFms(-40)]);
                for _ in 0..40 {
                    let plan = crew.page().plan.unwrap();
                    let line = plan
                        .cursor
                        .and_then(|cursor| cursor.line.checked_sub(plan.above));
                    if line.and_then(|line| plan.lines[line]) == Some(Line::Procedure(kind)) {
                        break;
                    }
                    crew.work(&[Act::LargeFms(1)]);
                }
                crew.work(&[Act::Clear]);
            }
            let what = PlanQuestion::Chosen(PlanOption::Remove(procedure));
            let is_yes = true;
            assert_eq!(crew.said(), Some(PlanWindow::Question { what, is_yes }));
            crew.work(&[Act::Enter]);
            for (one, ..) in WAYS {
                assert_eq!(crew.on_the_shelf(one).is_some(), one != kind);
            }
            assert_eq!(crew.legs(), ["AAAA", "ONE", "TWO", "BBBB"]);
        }
    }
}

/// The menu asks while the cursor is on the number of the plan too, and the rings are for the answers then.
#[test]
fn the_menu_asks_without_a_cursor_in_the_list() {
    let (mut crew, _) = with_all();
    crew.open_again();
    crew.choose_from_the_menu("Remove Arrival");
    crew.work(&[Act::LargeFms(1)]);
    assert!(matches!(
        crew.said(),
        Some(PlanWindow::Question { is_yes: false, .. })
    ));
    crew.work(&[Act::Enter]);
    assert_eq!(crew.said(), None);
    assert!(crew.on_the_shelf(ProcedureKind::Arrival).is_some());
}

/// It is not flown, and nobody tells how long the way along it is. When the crew opens it, it is told that the
/// procedure has gone, and the plan can be flown then. Nobody tells the length either where one leg has none that is
/// known.
///
/// [2: PRC-117]
#[test]
fn a_procedure_that_the_database_has_no_more_goes_out_of_a_stored_plan() {
    let (mut crew, world) = with(&[8, 7]);
    assert!(crew.way_along_it().iter().all(Option::is_some));
    world.0.rows.borrow_mut().retain(|row| row.title != "DOWN1");
    crew.fly_it();
    let fault = |crew: &Crew| crew.page().catalogue.unwrap().fault;
    assert_eq!(fault(&crew), Some(StoredFault::NoProcedure));
    assert_eq!(crew.loaded(), [None, None, None]);
    crew.work(&[Act::Enter]);
    assert_eq!(crew.way_along_it(), [None; 2]);
    assert!(crew.on_the_shelf(ProcedureKind::Arrival).is_some());
    crew.work(&[EDIT]);
    assert_eq!(crew.said(), Some(PlanWindow::Fault(PlanFault::NoProcedure)));
    assert_eq!(crew.on_the_shelf(ProcedureKind::Arrival), None);
    crew.work(&[Act::Enter]);
    assert_eq!(crew.said(), None);
    assert!(crew.on_the_shelf(ProcedureKind::Approach).is_some());
    assert!(crew.way_along_it().iter().all(Option::is_some));
    // This one climbs first, and then goes on until the crew says something else.
    crew.work(&[EDIT]);
    crew.work(&[Act::Softkey(6)]);
    crew.load_the_first();
    assert_eq!(crew.way_along_it(), [None; 2]);
    crew.fly_it();
    assert_eq!(fault(&crew), None);
    let [departure, arrival, approach] = crew.loaded();
    assert_eq!((arrival, approach.as_deref()), (None, Some("ILS 36")));
    assert!(departure.is_some());
}

/// Then it is neither flown nor opened, and stays as it is stored. The same goes for a database that knows nothing of
/// the airport.
///
/// [2: PRC-117 failure]
#[test]
fn a_stored_plan_waits_for_a_database_that_can_be_read() {
    for fails in [Fails::Legs, Fails::All, Fails::Elsewhere] {
        let (mut crew, world) = with(&[8, 7]);
        let nm = crew.way_along_it();
        assert!(nm.iter().all(Option::is_some));
        let fault = |crew: &Crew| crew.page().catalogue.unwrap().fault;
        world.0.fails.set(fails);
        crew.fly_it();
        assert_eq!(fault(&crew), Some(StoredFault::Unreadable));
        crew.work(&[Act::Enter]);
        crew.work(&[EDIT]);
        assert_eq!(crew.page().title, "Flight Plan Catalog");
        assert_eq!(fault(&crew), Some(StoredFault::Unreadable));
        assert_eq!(crew.loaded(), [None, None, None]);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.way_along_it(), [None; 2]);
        world.0.fails.set(Fails::Nothing);
        assert_eq!(crew.way_along_it(), nm);
        crew.work(&[EDIT]);
        let lines = crew.stored_lines();
        assert!(
            lines.contains("ARRIVAL") && lines.contains("APPROACH"),
            "{lines}"
        );
    }
}

/// The way along it goes by its procedures.
#[test]
fn the_way_along_a_stored_plan_goes_by_its_procedures() {
    let (mut crew, _) = opened();
    let straight = crew.way_along_it();
    crew.work(&[EDIT]);
    crew.work(&[Act::Softkey(8)]);
    crew.load_the_first();
    for (nm, straight) in crew.way_along_it().into_iter().zip(straight) {
        let (nm, straight) = (nm.unwrap(), straight.unwrap());
        assert!((nm - straight).abs() > 1.0, "{nm} {straight}");
    }
}

/// The page on which something is loaded into it closes with the next step, and nothing goes into the plan that is open
/// then.
#[test]
fn a_page_for_a_plan_that_is_not_open_any_more_closes() {
    for hands in [&[][..], &[Act::Enter]] {
        let (mut crew, _) = opened();
        crew.flight.stored.keep(&plan(&[&two_points])).unwrap();
        crew.work(&[Act::Softkey(7)]);
        crew.work(&[Act::Enter]);
        crew.pick("DOWN1");
        crew.go_to(Cursor::Load);
        // Somebody takes the flight back after another plan was opened.
        let mut before = Box::<Deck>::default();
        before.copy_from(&crew.flight.deck);
        crew.work(&[Act::Clear]);
        crew.close_it();
        crew.work(&[Act::SmallFms(1)]);
        crew.work(&[EDIT]);
        crew.flight.deck.copy_from(&before);
        crew.work(hands);
        assert!(!crew.is_open());
        assert_eq!(crew.page().title, "Flight Plan Catalog");
        for place in [0, 1] {
            let plan = crew.flight.stored.on_the_shelf(place);
            assert_eq!(plan.procedure(ProcedureKind::Arrival), None);
        }
    }
}
