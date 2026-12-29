// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Departures and arrivals.

use avionics_plan::{EndRunway, PlanEnd};

use super::*;

impl Crew {
    /// Loads this departure, by the lines that are chosen one after the other.
    pub(super) fn load(&mut self, kind: ProcedureKind, lines: &[&str]) {
        self.open(kind);
        self.work(&[Act::Enter]);
        for line in lines {
            self.pick(line);
        }
        assert_eq!(self.loading().cursor, Cursor::Load);
        self.work(&[Act::Enter]);
        assert!(!self.is_open(), "{:?}", self.loading().over);
    }

    /// The names of the legs that are flown on a heading, as the page with the plan has them.
    fn headings_of_the_plan(&mut self) -> Vec<LegEnd> {
        if self.page().plan.is_none() {
            self.work_on(Display::MultiFunction, &[Act::FlightPlan]);
        }
        let lines = self.page().plan.unwrap().lines;
        let points = lines.into_iter().flatten().filter_map(|line| match line {
            Line::Point(point) => Some(point.name),
            _ => None,
        });
        let headings = points.filter(|name| name.is_heading);
        headings.map(|name| name.end).collect()
    }
}

/// [2: PRC-001] [2: PRC-015] [2: PRC-021]
#[test]
fn a_departure_is_chosen_with_its_runway_and_its_transition() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.open(ProcedureKind::Departure);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.loading().cursor, Cursor::Title);
        assert_eq!(crew.list(), ["AWAY4", "WEST2"]);
        // What is highlighted stands in all boxes at once.
        assert_eq!(crew.chosen(), ["AWAY4", "01", "EAST"]);
        crew.work(&[Act::SmallFms(1)]);
        assert_eq!(crew.chosen(), ["WEST2", "ALL", "-"]);
        crew.work(&[Act::LargeFms(-1), Act::Enter]);
        assert_eq!(crew.loading().cursor, Cursor::Runway);
        assert_eq!(crew.list(), ["01", "19"]);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.loading().cursor, Cursor::Transition);
        assert_eq!(crew.list(), ["EAST", "NORTH", "SOUTH"]);
        crew.pick("SOUTH");
        assert_eq!(crew.loading().cursor, Cursor::Load);
        assert_eq!(crew.loaded(), [None, None, None]);
        crew.work(&[Act::Enter]);
        assert!(!crew.is_open());
        assert_eq!(crew.loaded(), [Some("AWAY4".to_owned()), None, None]);
        assert_eq!(
            crew.legs(),
            [
                "RW01", "6368ft", "MANSEQ", "AWAY", "SOUTH", "ONE", "TWO", "BBBB"
            ]
        );
        let plan = crew.flight.deck.navigation().plan();
        let loaded = plan.procedure(ProcedureKind::Departure).unwrap();
        assert_eq!(loaded.runway.unwrap().as_str(), "01");
        assert_eq!(loaded.transition.unwrap().as_str(), "SOUTH");
    }
}

/// From the second runway there are two transitions, and the other departure leaves no choice.
///
/// [2: PRC-021 limit]
#[test]
fn a_box_without_a_choice_is_passed_over() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.open(ProcedureKind::Departure);
        crew.work(&[Act::Enter]);
        crew.pick("AWAY4");
        crew.pick("19");
        assert_eq!(crew.list(), ["EAST", "NORTH"]);
        crew.work(&[Act::Clear]);
        crew.work(&[Act::Clear]);
        crew.load(ProcedureKind::Departure, &["WEST2"]);
        assert_eq!(crew.loaded(), [Some("WEST2".to_owned()), None, None]);
    }
}

/// [2: PRC-014]
#[test]
fn a_new_departure_replaces_the_one_that_is_there() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.load(ProcedureKind::Departure, &["AWAY4", "01", "EAST"]);
        crew.load(ProcedureKind::Departure, &["WEST2"]);
        assert_eq!(crew.loaded(), [Some("WEST2".to_owned()), None, None]);
        let legs = crew.legs();
        assert!(!legs.contains(&"EAST".to_owned()), "{legs:?}");
        assert_eq!(legs[legs.len() - 3..], ["ONE", "TWO", "BBBB"]);
    }
}

/// Its boxes come in another order: the transition is chosen before the runway. From FAR there is one runway.
///
/// [2: PRC-026] [2: PRC-027]
#[test]
fn an_arrival_is_chosen_with_its_transition_and_its_runway() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.open(ProcedureKind::Arrival);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.list(), ["DOWN1", "INTO3"]);
        crew.pick("INTO3");
        assert_eq!(crew.loading().cursor, Cursor::Transition);
        assert_eq!(crew.list(), ["FAR", "NEAR"]);
        crew.work(&[Act::SmallFms(1)]);
        assert_eq!(crew.chosen(), ["INTO3", "18", "NEAR"]);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.loading().cursor, Cursor::Runway);
        assert_eq!(crew.list(), ["18", "36"]);
        crew.pick("36");
        assert_eq!(crew.loading().cursor, Cursor::Load);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.loaded(), [None, Some("INTO3".to_owned()), None]);
        assert_eq!(crew.legs(), ["AAAA", "ONE", "TWO", "NEAR", "INTO", "BBBB"]);
        crew.load(ProcedureKind::Arrival, &["INTO3", "FAR"]);
        assert_eq!(crew.legs(), ["AAAA", "ONE", "TWO", "FAR", "INTO", "BBBB"]);
        crew.load(ProcedureKind::Arrival, &["DOWN1"]);
        assert_eq!(crew.loaded(), [None, Some("DOWN1".to_owned()), None]);
        assert_eq!(crew.legs(), ["AAAA", "ONE", "TWO", "INTO", "BBBB"]);
    }
}

/// A second one of each kind goes into the place of the first, and the others stay.
///
/// [2: PRC-005]
#[test]
fn the_plan_has_one_of_each_kind() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.load(ProcedureKind::Departure, &["WEST2"]);
        crew.load(ProcedureKind::Arrival, &["DOWN1"]);
        crew.load_approach("RNAV 18", "BEGIN", Cursor::Load);
        let all = |titles: [&str; 3]| titles.map(|title| Some(title.to_owned()));
        assert_eq!(crew.loaded(), all(["WEST2", "DOWN1", "RNAV 18"]));
        crew.load(ProcedureKind::Departure, &["AWAY4", "19", "EAST"]);
        assert_eq!(crew.loaded(), all(["AWAY4", "DOWN1", "RNAV 18"]));
        crew.load(ProcedureKind::Arrival, &["INTO3", "FAR"]);
        assert_eq!(crew.loaded(), all(["AWAY4", "INTO3", "RNAV 18"]));
        crew.load_approach("RNAV Y 36", "OTHER", Cursor::Load);
        assert_eq!(crew.loaded(), all(["AWAY4", "INTO3", "RNAV Y 36"]));
    }
}

/// The leg that is flown stays the one that is flown when something is loaded before or behind it.
#[test]
fn loading_does_not_change_what_is_flown() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.flight.activate(2);
        for (kind, lines) in [
            (ProcedureKind::Departure, &["AWAY4", "01", "EAST"][..]),
            (ProcedureKind::Arrival, &["INTO3", "FAR"]),
        ] {
            let changes = crew.flight.deck.counted.plan.changes();
            crew.load(kind, lines);
            assert_eq!(crew.flight.goal(), "TWO");
            assert_eq!(crew.flight.deck.counted.plan.changes(), changes + 1);
        }
    }
}

/// On the page and in the plan: the altitude stands as a name, a heading is told from a course, and a leg that ends
/// by hand has the name that the guide gives it. The variation is ten degrees to the east.
///
/// [2: PRC-008] [2: PRC-009]
#[test]
fn legs_without_a_waypoint_have_names() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.open(ProcedureKind::Departure);
        crew.work(&[Act::Enter]);
        let page = crew.loading();
        assert_eq!(page.sequence.all, 5);
        let lines = sequence(&page);
        let words: Vec<_> = lines
            .iter()
            .map(|(word, course, _)| (word.as_str(), *course))
            .collect();
        assert_eq!(words[1..3], [("6368ft", Some(8)), ("MANSEQ", Some(8))]);
        let headings = page.sequence.lines.iter().flatten();
        let headings: Vec<_> = headings.map(|line| line.name.is_heading).collect();
        assert_eq!(headings, [false, true, true, false, false]);
        crew.pick("AWAY4");
        crew.pick("01");
        crew.pick("EAST");
        crew.work(&[Act::Enter]);
        let ends = crew.headings_of_the_plan();
        assert_eq!(ends, [LegEnd::Altitude(6_368), LegEnd::ByHand]);
    }
}

/// The aircraft climbs through the altitude, and the next leg begins.
///
/// [2: PRC-007]
#[test]
fn a_leg_to_an_altitude_ends_when_it_is_exceeded() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.load(ProcedureKind::Departure, &["AWAY4", "01", "EAST"]);
        crew.flight.says.altitude_ft = Some(6_300.0);
        crew.flight.activate(1);
        crew.work(&[]);
        assert_eq!(named_active(&crew), "6368ft");
        crew.flight.says.altitude_ft = Some(6_367.0);
        crew.work(&[]);
        assert_eq!(named_active(&crew), "6368ft");
        crew.flight.says.altitude_ft = Some(6_369.0);
        crew.work(&[]);
        crew.work(&[]);
        assert_eq!(named_active(&crew), "MANSEQ");
    }
}

fn named_active(crew: &Crew) -> String {
    named(crew.flight.deck.navigation().active().unwrap().leg())
}

impl Crew {
    /// The list of the plan on the display on which the crew works, with the lines above the points in capitals.
    fn list_of_the_plan(&self) -> Vec<String> {
        let list: Vec<_> = match self.on {
            Display::Flight => {
                let unit = self.flight.deck.flight_display().unwrap().unit;
                unit.shown().plan().unwrap().lines.to_vec()
            }
            Display::MultiFunction => self.page().plan.unwrap().lines.to_vec(),
        };
        let line = |line: Line| match line {
            Line::Heading {
                name,
                airport,
                runway,
            } => {
                let more = [airport, runway].into_iter().flatten();
                let words = more.map(|ident| std::format!(" {}", ident.as_str()));
                let words: String = words.collect();
                std::format!("{}{words}", name.to_uppercase())
            }
            Line::Enroute => "ENROUTE".to_owned(),
            Line::Procedure(kind) => std::format!("{kind:?}").to_uppercase(),
            Line::Room => "room".to_owned(),
            Line::Point(point) => words_of(&point.name),
        };
        list.into_iter().flatten().map(line).collect()
    }
}

/// From AAAA over ONE to BBBB.
fn short(plan: &mut Plan<LEGS>, numbers: &mut Numbers) -> Result<(), PlanRefusal> {
    plan.set_origin(airport("AAAA", 0.0), numbers)?;
    plan.set_destination(airport("BBBB", 4.0), numbers)?;
    plan.add(fix("ONE", 1.0), numbers)
}

/// The page or the window with the plan comes when something is loaded, and has it under a line of its own. The enroute
/// part goes on being flown.
///
/// [2: PRC-006] [2: PRC-105] [2: ADD-285]
#[test]
fn the_plan_comes_with_the_procedure_under_its_own_heading() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&short]);
        crew.flight.activate(1);
        // The other display has its cursor in the plan, and is told of the change. This one is not.
        let other = BOTH.into_iter().find(|one| *one != on).unwrap();
        crew.work_on(Display::MultiFunction, &[Act::FlightPlan, Act::PushFms]);
        crew.work_on(other, &[]);
        crew.load(ProcedureKind::Departure, &["WEST2"]);
        let said = |page: Option<PlanWindow>| page.map(|window| window == PlanWindow::Modified);
        let page = crew.page().plan.unwrap();
        assert_eq!(said(page.window), (on == Display::Flight).then_some(true));
        crew.work_on(Display::MultiFunction, &[Act::Clear]);
        assert_eq!(crew.flight.goal(), "ONE");
        let all = "DEPARTURE AAAA 6368ft MANSEQ AWAY ENROUTE ONE room DESTINATION BBBB BBBB";
        let seen = crew.list_of_the_plan().join(" ");
        assert!(seen.starts_with("DEPARTURE AAAA 6368ft MANSEQ"), "{seen}");
        assert!(all.starts_with(&seen), "{seen}");
        crew.work(&[Act::LargeFms(5)]);
        let seen = crew.list_of_the_plan().join(" ");
        assert!(seen.contains("AWAY ENROUTE ONE"), "{seen}");
        assert!(all.contains(&seen), "{seen}");
    }
}

/// The airport is there already with a runway that the crew has chosen, which an arrival for every runway leaves.
#[test]
fn an_arrival_leaves_the_runway_of_the_destination() {
    let to_a_runway = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        let runway = EndRunway {
            ident: Ident::new("36").unwrap(),
            threshold: LatLon::new(3.98, 0.0),
            course_deg: 0.0,
            elevation_ft: 600.0,
        };
        let end = airport("BBBB", 4.0).map(|end| PlanEnd {
            runway: Some(runway),
            ..end
        });
        plan.set_destination(end, numbers)
    };
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&to_a_runway]);
        crew.load(ProcedureKind::Arrival, &["DOWN1"]);
        let plan = crew.flight.deck.navigation().plan();
        let runway = plan.destination().unwrap().runway.unwrap();
        assert_eq!(runway.ident.as_str(), "36");
    }
}

/// Where the plan ends stands behind the arrival and the approach, with the runway of that. No leg leads there from
/// the approach. Where it begins there is the departure.
///
/// [2: PRC-106]
#[test]
fn the_end_of_the_plan_stands_behind_its_procedures() {
    let to_the_end = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.set_destination(airport("BBBB", 4.0), numbers)
    };
    let (mut crew, _) = crew(Display::MultiFunction, &[&to_the_end]);
    let end = "APPROACH BEGIN FINAL RW18 GOING DESTINATION BBBB RW18";
    crew.load_approach("RNAV 18", "BEGIN", Cursor::Load);
    crew.work(&[Act::LargeFms(20)]);
    assert_eq!(
        crew.list_of_the_plan().join(" "),
        std::format!("room ENROUTE room BBBB {end}")
    );
    crew.load(ProcedureKind::Arrival, &["DOWN1"]);
    crew.work(&[Act::LargeFms(20)]);
    assert_eq!(
        crew.list_of_the_plan().join(" "),
        std::format!("ENROUTE room ARRIVAL INTO {end}")
    );
    crew.open(ProcedureKind::Departure);
    crew.work(&[Act::SmallFms(1)]);
    crew.work(&[Act::SmallFms(1), Act::Enter]);
    crew.pick("AWAY4");
    crew.pick("01");
    crew.pick("EAST");
    crew.work(&[Act::Enter]);
    crew.flight.activate(1);
    crew.work(&[Act::PushFms]);
    let begins = crew.list_of_the_plan().join(" ");
    assert!(
        begins.starts_with("DEPARTURE RW01 6368ft MANSEQ"),
        "{begins}"
    );
}
