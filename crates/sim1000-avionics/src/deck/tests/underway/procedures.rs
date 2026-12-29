// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew does with procedures, from either display.

use avionics_base::memory::Name;
use avionics_plan::{LoadedProcedure, PlanLeg};

use super::direct_to::{BOTH, Crew};
use super::*;
use crate::flight_display::Window;
use crate::plan_work::PlanFault;
use crate::procedures::{Over, ProceduresWindow};
use crate::softkeys::levels::Row;

mod activated;

const OPTIONS: [&str; 6] = [
    "Activate Vector-to-Final",
    "Activate Approach",
    "Activate Missed Approach",
    "Select Approach",
    "Select Arrival",
    "Select Departure",
];

/// The procedure `title` of an airport.
fn titled(kind: ProcedureKind, airport: &str, title: &str) -> LoadedProcedure {
    LoadedProcedure {
        title: Name::new(title).unwrap(),
        ..made(kind, airport)
    }
}

/// The approach to BBBB: an initial fix, the final fix, the point where it is missed and one behind that.
fn approach(plan: &mut Plan<LEGS>, numbers: &mut Numbers) -> Result<(), PlanRefusal> {
    let points = [
        ("BEGIN", 3.6, FixRole::Initial),
        ("FINAL", 3.8, FixRole::Final),
        ("RW36", 3.98, FixRole::MissedApproachPoint),
        ("GOING", 4.4, FixRole::Missed),
    ];
    let legs = points.map(|(ident, north, role)| ProcedureLeg::to(fix(ident, north), role));
    let ils = titled(ProcedureKind::Approach, "BBBB", "ILS 36");
    plan.load(ils, &legs, numbers)
}

impl Crew {
    /// The window on one of the displays.
    fn procedures_on(&self, display: Display) -> Option<ProceduresWindow> {
        match display {
            Display::Flight => {
                let unit = self.flight.deck.flight_display().unwrap().unit;
                match unit.shown().window {
                    Some(Window::Procedures(window)) => Some(window),
                    _ => None,
                }
            }
            Display::MultiFunction => self.page().procedures,
        }
    }

    fn procedures(&self) -> Option<ProceduresWindow> {
        self.procedures_on(self.on)
    }

    fn highlighted(&self) -> Option<&'static str> {
        self.procedures().unwrap().options.chosen()
    }

    /// The options that can be chosen.
    fn offered(&self) -> Vec<&'static str> {
        let options = self.procedures().unwrap().options;
        let there = options.options().filter(|option| option.is_available);
        there.map(|option| option.label).collect()
    }

    fn softkeys(&self) -> Row {
        self.page().softkeys
    }
}

/// Pressed again it closes the window, as the foot of that says.
#[test]
fn its_key_opens_the_window_on_the_display_where_it_is_pressed() {
    for on in BOTH {
        let mut crew = Crew::with(on, &[&two_points]);
        crew.work(&[Act::Procedures]);
        let is_open = |crew: &Crew| BOTH.map(|one| crew.procedures_on(one).is_some());
        assert_eq!(is_open(&crew), BOTH.map(|one| one == on));
        crew.work(&[Act::Procedures]);
        assert_eq!(is_open(&crew), [false; 2]);
        crew.work(&[Act::Procedures]);
        crew.work(&[Act::Clear]);
        assert_eq!(is_open(&crew), [false; 2]);
    }
}

/// [2: PRC-016] [2: PRC-018]
#[test]
fn it_has_six_options_and_those_that_cannot_be_used_are_subdued() {
    for on in BOTH {
        let mut crew = Crew::with(on, &[&two_points]);
        crew.work(&[Act::Procedures]);
        let options = crew.procedures().unwrap().options;
        let labels: Vec<_> = options.options().map(|option| option.label).collect();
        assert_eq!(labels, OPTIONS);
        assert_eq!(crew.offered(), Vec::<&str>::new());
        assert_eq!(crew.highlighted(), None);
        // Nothing can be turned to or confirmed.
        crew.work(&[Act::LargeFms(1), Act::SmallFms(-1), Act::Enter]);
        assert_eq!(crew.highlighted(), None);

        let mut crew = Crew::with(on, &[&two_points, &approach]);
        crew.work(&[Act::Procedures]);
        assert_eq!(crew.offered(), OPTIONS[..2]);
    }
}

#[test]
fn it_has_what_is_in_the_plan_of_each_kind() {
    let departure = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        let legs = [ProcedureLeg::to(fix("OUT", 0.4), FixRole::Enroute)];
        let made = titled(ProcedureKind::Departure, "AAAA", "OUT1");
        plan.load(made, &legs, numbers)
    };
    let arrival = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        let legs = [ProcedureLeg::to(fix("IN", 3.4), FixRole::Enroute)];
        plan.load(
            titled(ProcedureKind::Arrival, "BBBB", "IN2"),
            &legs,
            numbers,
        )
    };
    for on in BOTH {
        let titles = |changes: &[Change<'_>]| {
            let mut crew = Crew::with(on, changes);
            crew.work(&[Act::Procedures]);
            let loaded = crew.procedures().unwrap().loaded;
            loaded.map(|loaded| loaded.map(|loaded| loaded.title.as_str().to_owned()))
        };
        assert_eq!(titles(&[&two_points]), [None, None, None]);
        let all = titles(&[&two_points, &approach, &departure, &arrival]);
        assert_eq!(
            all,
            ["ILS 36", "IN2", "OUT1"].map(|title| Some(title.to_owned()))
        );
        let one = titles(&[&two_points, &departure]);
        assert_eq!(one, [None, None, Some("OUT1".to_owned())]);
    }
}

/// One window is open at a time, and the last key that was pressed opens it.
#[test]
fn it_and_the_other_windows_take_the_place_of_each_other() {
    for on in BOTH {
        let mut crew = Crew::with(on, &[&two_points]);
        let direct = |crew: &Crew| match on {
            Display::Flight => {
                let unit = crew.flight.deck.flight_display().unwrap().unit;
                unit.shown().direct().is_some()
            }
            Display::MultiFunction => crew.page().direct.is_some(),
        };
        crew.work(&[Act::DirectTo]);
        crew.work(&[Act::Procedures]);
        assert!(crew.procedures().is_some() && !direct(&crew));
        crew.work(&[Act::DirectTo]);
        assert!(crew.procedures().is_none() && direct(&crew));
        crew.work(&[Act::DirectTo, Act::Procedures, Act::FlightPlan]);
        assert!(crew.procedures().is_none() && !direct(&crew));
    }
    // The softkeys of the flight display that open the references, the nearest airports and the messages.
    let mut crew = Crew::with(Display::Flight, &[&two_points]);
    for slot in 10..=12 {
        crew.work(&[Act::Procedures]);
        assert!(crew.procedures().is_some(), "{slot}");
        crew.work(&[Act::Softkey(slot)]);
        assert!(crew.procedures().is_none(), "{slot}");
        let unit = crew.flight.deck.flight_display().unwrap().unit;
        assert!(unit.shown().window.is_some(), "{slot}");
    }
}

/// The page has its menu and its softkeys again when the window is closed.
#[test]
fn over_a_page_it_has_the_keys_for_itself() {
    let mut crew = Crew::with(Display::MultiFunction, &[&two_points]);
    crew.work(&[Act::FlightPlan]);
    crew.work(&[Act::Menu]);
    let row = crew.softkeys();
    assert!(crew.page().menu.is_some() && row != Row::default());
    crew.work(&[Act::Procedures]);
    assert!(crew.page().menu.is_none());
    assert_eq!(crew.softkeys(), Row::default());
    let before = crew.page().title;
    crew.work(&[Act::Menu, Act::LargeFms(1), Act::PushFms]);
    crew.work(&(1..=12).map(Act::Softkey).collect::<Vec<_>>());
    let page = crew.page();
    assert!(page.menu.is_none() && page.window.is_none() && page.procedures.is_some());
    assert_eq!(page.title, before);
    crew.work(&[Act::Procedures]);
    assert_eq!(crew.softkeys(), row);
    assert_eq!(crew.page().title, before);
}
