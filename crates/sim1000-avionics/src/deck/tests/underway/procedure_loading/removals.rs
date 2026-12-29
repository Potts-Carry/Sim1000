// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A departure, an arrival and an approach go out of the plan again, from the line above their points and by the menu.

use avionics_plan::LoadedProcedure;

use super::*;
use crate::flight_plan::{Approach, Phase};
use crate::menu::Menu;
use crate::plan_list::{Line, PlanList};
use crate::plan_work::{PlanOption, PlanQuestion};

const KINDS: [(ProcedureKind, &str); 3] = [
    (ProcedureKind::Departure, "Remove Departure"),
    (ProcedureKind::Arrival, "Remove Arrival"),
    (ProcedureKind::Approach, "Remove Approach"),
];

/// What the list of the plan has on a display.
struct List {
    /// The line on which the cursor stands.
    at: Option<Line>,
    window: Option<PlanWindow>,
    menu: Option<Menu>,
}

impl List {
    fn of<const LINES: usize>(list: &PlanList<LINES>) -> Self {
        let line = list
            .cursor
            .map(|cursor| cursor.line.checked_sub(list.above).unwrap());
        Self {
            at: line.and_then(|line| list.lines[line]),
            window: list.window,
            menu: list.menu,
        }
    }
}

impl Crew {
    /// The list on the display on which the crew works.
    fn plan_here(&self) -> List {
        match self.on {
            Display::Flight => {
                let unit = self.flight.deck.flight_display().unwrap().unit;
                List::of(unit.shown().plan().unwrap())
            }
            Display::MultiFunction => {
                let page = self.page();
                let list = List::of(&page.plan.unwrap());
                let menu = page.menu;
                List { menu, ..list }
            }
        }
    }

    /// The name of the point on whose line the cursor stands.
    fn point_here(&self) -> String {
        match self.plan_here().at {
            Some(Line::Point(point)) => words_of(&point.name),
            line => panic!("{line:?}"),
        }
    }

    fn procedure(&self, kind: ProcedureKind) -> Option<LoadedProcedure> {
        let plan = self.flight.deck.navigation().plan();
        plan.procedure(kind).copied()
    }

    /// What is asked over the list, and whether the answer that does it is highlighted.
    fn asked(&self) -> Option<(PlanQuestion, bool)> {
        match self.plan_here().window? {
            PlanWindow::Question { what, is_yes } => Some((what, is_yes)),
            _ => None,
        }
    }

    /// Takes the cursor to the line above the points of this procedure.
    fn go_to_heading(&mut self, kind: ProcedureKind) {
        self.work(&[Act::LargeFms(-40)]);
        for _ in 0..40 {
            if self.plan_here().at == Some(Line::Procedure(kind)) {
                return;
            }
            self.work(&[Act::LargeFms(1)]);
        }
        panic!("the cursor does not reach {kind:?}");
    }

    /// Chooses this option of the menu.
    fn choose(&mut self, label: &str) {
        self.work(&[Act::Menu]);
        for _ in 0..20 {
            if self.plan_here().menu.unwrap().chosen() == Some(label) {
                self.work(&[Act::Enter]);
                return;
            }
            self.work(&[Act::SmallFms(1)]);
        }
        panic!("{label} cannot be chosen");
    }
}

/// A crew with one procedure of each kind in its plan, the last of which it has just loaded.
fn with_all(on: Display) -> Crew {
    let (mut crew, _) = crew(on, &[&two_points]);
    crew.load(ProcedureKind::Departure, &["WEST2"]);
    crew.load(ProcedureKind::Arrival, &["DOWN1"]);
    crew.load_approach("RNAV 18", "BEGIN", Cursor::Load);
    crew
}

/// What is left of its plan when this goes.
fn legs_without(kind: ProcedureKind) -> Vec<&'static str> {
    const DEPARTURE: [&str; 3] = ["6368ft", "MANSEQ", "AWAY"];
    const APPROACH: [&str; 4] = ["BEGIN", "FINAL", "RW18", "GOING"];
    let [departure, arrival, approach]: [&[&str]; 3] = match kind {
        ProcedureKind::Departure => [&[], &["INTO"], &APPROACH],
        ProcedureKind::Arrival => [&DEPARTURE, &["BBBB"], &APPROACH],
        ProcedureKind::Approach => [&DEPARTURE, &["INTO", "BBBB"], &[]],
    };
    [&["AAAA"], departure, &["ONE", "TWO"], arrival, approach].concat()
}

/// Asked is by name, and only that one goes, with its legs and no others. The airport is flown to again where an arrival
/// or an approach had stood for it.
///
/// [2: PRC-025] [2: PRC-029] [2: PRC-086]
#[test]
fn a_procedure_goes_by_its_line_and_by_the_menu() {
    for on in BOTH {
        for (kind, label) in KINDS {
            for by_menu in [false, true] {
                let mut crew = with_all(on);
                let procedure = crew.procedure(kind).unwrap();
                if by_menu {
                    crew.choose(label);
                } else {
                    crew.go_to_heading(kind);
                    crew.work(&[Act::Clear]);
                }
                let question = PlanQuestion::Chosen(PlanOption::Remove(procedure));
                assert_eq!(crew.asked(), Some((question, true)));
                crew.work(&[Act::Enter]);
                assert_eq!(crew.asked(), None);
                let left = KINDS.map(|(one, _)| crew.procedure(one).is_some());
                assert_eq!(left, KINDS.map(|(one, _)| one != kind));
                assert_eq!(crew.legs(), legs_without(kind));
                // The cursor stays on the line of the approach while that is there. Nothing is flown, so that it
                // goes to the first line then, which is that of the departure where there is one.
                let at = crew.plan_here().at;
                let kept = |kind| at == Some(Line::Procedure(kind));
                assert!(match (kind, by_menu) {
                    (ProcedureKind::Approach, _) | (ProcedureKind::Arrival, false) => {
                        kept(ProcedureKind::Departure)
                    }
                    (ProcedureKind::Departure, false) => crew.point_here() == "AAAA",
                    (_, true) => kept(ProcedureKind::Approach),
                });
                // It cannot go a second time.
                crew.work(&[Act::Menu]);
                let menu = crew.plan_here().menu.unwrap();
                let mut there = menu.options().filter(|option| option.is_available);
                assert!(!there.any(|option| option.label == label));
            }
        }
    }
}

/// With the other answer, and with the key that takes back.
///
/// [2: PRC-115]
#[test]
fn it_stays_when_the_crew_does_not_confirm() {
    for on in BOTH {
        for (kind, _) in KINDS {
            let mut crew = with_all(on);
            crew.go_to_heading(kind);
            for hands in [&[Act::LargeFms(1), Act::Enter][..], &[Act::Clear]] {
                crew.work(&[Act::Clear]);
                assert!(crew.asked().is_some());
                crew.work(hands);
                assert_eq!(crew.asked(), None);
                assert!(crew.procedure(kind).is_some());
                // The cursor is where it was.
                assert_eq!(crew.plan_here().at, Some(Line::Procedure(kind)));
            }
        }
    }
}

/// The other display has loaded another approach since it was asked: what the crew has read is not in the plan any
/// more, the one that is there stays, and the crew is told that the plan has changed.
///
/// [2: PRC-115 failure]
#[test]
fn a_question_goes_with_the_procedure_that_it_names() {
    for (on, other) in [(BOTH[0], BOTH[1]), (BOTH[1], BOTH[0])] {
        for in_one_step in [true, false] {
            let mut crew = with_all(on);
            crew.go_to_heading(ProcedureKind::Approach);
            crew.work(&[Act::Clear]);
            assert!(crew.asked().is_some());
            crew.on = other;
            crew.choose_approach("RNAV Y 36", "BEGIN", Cursor::Load);
            let act = Act::Enter;
            let [loads, removes] = [other, on].map(|on| Hand { on, act });
            if in_one_step {
                crew.hands(&[loads, removes]);
            } else {
                crew.hands(&[loads]);
                crew.hands(&[removes]);
            }
            crew.on = on;
            let window = crew.plan_here().window;
            assert_eq!(window, in_one_step.then_some(PlanWindow::Modified));
            crew.work(&[Act::Enter]);
            assert_eq!(crew.plan_here().window, None);
            let title = |crew: &Crew| crew.loaded()[2].clone();
            assert_eq!(title(&crew).as_deref(), Some("RNAV Y 36"));
        }
    }
}

/// The waypoint to which it had led is flown to direct, and the needle has the scale of no approach any more.
///
/// [2: PRC-086 limit]
#[test]
fn an_approach_that_is_flown_can_go_too() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.load_approach("RNAV Y 36", "BEGIN", Cursor::Activate);
        let phase = |crew: &Crew| {
            let unit = crew.flight.deck.flight_display().unwrap().unit;
            unit.shown().course.either().phase
        };
        for step in 0..45 {
            crew.flight.at = Some(LatLon::new(3.4 + 0.01 * f64::from(step), 0.0));
            crew.work(&[]);
        }
        assert_eq!(phase(&crew), Some(Phase::Approach(Approach::Lpv)));
        let goal = crew.flight.goal().to_owned();
        crew.go_to_heading(ProcedureKind::Approach);
        crew.work(&[Act::Clear]);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.procedure(ProcedureKind::Approach), None);
        let active = crew.flight.deck.navigation().active().unwrap();
        assert_eq!(
            (crew.flight.goal(), active.direct().is_some()),
            (&*goal, true)
        );
        assert!(!matches!(phase(&crew), Some(Phase::Approach(_)) | None));
    }
}

/// After loading the cursor stands on the line above the points of what is new. With a leg of its own under way it
/// stands on that.
///
/// [2: PRC-114]
#[test]
fn the_cursor_comes_to_what_was_loaded() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.load(ProcedureKind::Departure, &["WEST2"]);
        let at = |crew: &Crew| crew.plan_here().at;
        assert_eq!(at(&crew), Some(Line::Procedure(ProcedureKind::Departure)));
        crew.load(ProcedureKind::Arrival, &["DOWN1"]);
        assert_eq!(at(&crew), Some(Line::Procedure(ProcedureKind::Arrival)));
        crew.load_approach("RNAV 18", "BEGIN", Cursor::Load);
        assert_eq!(at(&crew), Some(Line::Procedure(ProcedureKind::Approach)));
        crew.load_approach("RNAV Y 36", "BEGIN", Cursor::Activate);
        assert_eq!(crew.point_here(), "BEGIN");
    }
}

/// A waypoint that is entered there goes before the first one of the procedure, and is none of its own.
///
/// [2: PRC-116]
#[test]
fn a_waypoint_can_be_entered_before_a_procedure() {
    for on in BOTH {
        for (kind, before) in [
            (ProcedureKind::Departure, 1),
            (ProcedureKind::Arrival, 6),
            (ProcedureKind::Approach, 7),
        ] {
            let mut crew = with_all(on);
            crew.go_to_heading(kind);
            let count = crew.legs().len();
            // The first click opens the entry, and two more lead to C.
            crew.work(&[Act::SmallFms(1)]);
            crew.work(&[Act::SmallFms(3), Act::Enter]);
            let plan = crew.flight.deck.navigation().plan();
            assert_eq!(plan.legs().len(), count + 1, "{:?}", crew.legs());
            let place = crew.legs().iter().position(|leg| leg == "CCCC").unwrap();
            assert_eq!((kind, place), (kind, before), "{:?}", crew.legs());
        }
    }
}
