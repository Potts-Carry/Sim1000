// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A waypoint of the crew in the active flight plan, or flown to.

use avionics_plan::PlanLeg;

use super::edited::PRESENT;
use super::*;
use crate::flight_plan::Destination;
use crate::user_page::Form;
use crate::waypoint::Waypoint;

impl Crew {
    /// Puts the waypoint of the page at the end of a flight plan.
    fn plan_it(&mut self) {
        let point = Waypoint::of_the_crew(&self.point()).point();
        let here = Here { at: self.flight.at };
        let plan = &mut self.flight.deck.counted.plan;
        plan.change(&two_points).unwrap();
        plan.command_at(
            &PlanCommand::Insert {
                point,
                before: None,
            },
            here,
        );
        assert!(plan.has_own(Ident::new("A").unwrap()));
    }

    /// Flies direct to it, without a flight plan.
    fn fly_to_it(&mut self) {
        let point = Waypoint::of_the_crew(&self.point()).point();
        let here = Here { at: self.flight.at };
        let to = Destination { leg: None, point };
        let plan = &mut self.flight.deck.counted.plan;
        assert!(plan.fly_direct(to, (None, North::Magnetic), here));
        assert!(plan.navigation().plan().legs().is_empty());
    }

    fn legs(&self) -> Vec<PlanLeg> {
        let navigation = self.flight.deck.counted.plan.navigation();
        let flown = navigation.active().map(|active| active.leg());
        navigation
            .plan()
            .legs()
            .iter()
            .chain(flown)
            .cloned()
            .collect()
    }

    /// The notice is there, and goes with the key that confirms.
    fn is_refused(&mut self) {
        assert_eq!(self.own().fault, Some(UserFault::Flown));
        assert_eq!(self.own().question, None);
        self.work(&[Act::Enter]);
        assert_eq!(self.own().fault, None);
    }
}

/// [2: WPT-135]
#[test]
fn a_waypoint_that_is_flown_to_is_neither_moved_nor_renamed() {
    for begin in [Crew::plan_it, Crew::fly_to_it] {
        let mut crew = Crew::with_own("A");
        begin(&mut crew);
        // In the plan of a deck that has gone on a step.
        crew.work(&[]);
        let (had, legs) = (crew.point(), crew.legs());
        crew.go_to(Field::Radial(0));
        crew.figures("0705");
        crew.is_refused();
        assert_eq!(crew.own().form, Some(Form::of(&had)));
        crew.press("Rename");
        crew.is_refused();
        crew.flight.at = Some(LatLon::new(0.5, 0.0));
        crew.choose_option(PRESENT);
        crew.is_refused();
        assert_eq!((crew.point(), crew.legs()), (had, legs));
    }
}

/// [2: WPT-135]
#[test]
fn what_does_not_move_a_waypoint_can_be_changed_in_flight() {
    let mut crew = Crew::with_own("A");
    crew.plan_it();
    let at = crew.point().at;
    crew.go_to(Field::Comment);
    crew.work(&[Act::SmallFms(1), Act::Enter]);
    assert_eq!(crew.point().comment.as_str(), "UOP160 / 60");
    crew.go_to(Field::Temporary);
    crew.work(&[Act::Enter]);
    assert!(crew.point().is_temporary);
    crew.go_to(Field::Kind);
    crew.work(&[Act::SmallFms(1), Act::Enter]);
    assert_eq!(
        (crew.point().reference, crew.point().at),
        (Reference::Place, at)
    );
    assert_eq!(crew.own().fault, None);
}

/// Another one is changed as ever, and this one as soon as it is out of the flight plan. A fix of the same name is no
/// waypoint of the crew.
///
/// [2: WPT-135]
#[test]
fn a_waypoint_outside_the_flight_plan_is_moved_and_renamed() {
    let mut crew = Crew::with_own("A");
    crew.plan_it();
    crew.make("B");
    crew.press("Rename");
    crew.work(&[Act::SmallFms(1), Act::Enter]);
    // The other display puts it in the plan while the question stands.
    let point = |crew: &Crew| Waypoint::of_the_crew(&crew.point()).point();
    let insert = PlanCommand::Insert {
        point: point(&crew),
        before: None,
    };
    let here = Here { at: crew.flight.at };
    crew.flight.deck.counted.plan.command_at(&insert, here);
    crew.work(&[Act::Enter]);
    crew.is_refused();
    assert_eq!(crew.point().ident, *"B");
    crew.flight.deck.counted.plan.clear();
    let fix = fix("B", 3.0);
    let insert = PlanCommand::Insert {
        point: fix,
        before: None,
    };
    crew.flight.deck.counted.plan.command_at(&insert, here);
    crew.press("Rename");
    crew.work(&[Act::SmallFms(1), Act::Enter]);
    crew.work(&[Act::Enter]);
    assert_eq!(
        (crew.point().ident, crew.own().fault),
        (Ident::new("C").unwrap(), None)
    );
}

/// The active flight plan keeps a waypoint that the crew has deleted, and its name with it.
///
/// [2: WPT-137]
#[test]
fn a_name_that_is_flown_to_is_not_given_again() {
    for begin in [Crew::plan_it, Crew::fly_to_it] {
        let mut crew = Crew::with_own("A");
        begin(&mut crew);
        crew.press("Delete");
        crew.work(&[Act::Enter]);
        let names = |crew: &Crew| -> Vec<String> {
            let all = crew.flight.deck.user_points().all().iter();
            all.map(|point| point.ident.as_str().to_owned()).collect()
        };
        let is_refused = |crew: &mut Crew, has: &[&str]| {
            assert_eq!(crew.own().fault, Some(UserFault::NameFlown));
            crew.work(&[Act::Enter]);
            assert_eq!(names(crew), has);
        };
        crew.press("New");
        crew.work(&[Act::SmallFms(1), Act::Enter]);
        is_refused(&mut crew, &[]);
        crew.press("New");
        crew.work(&[Act::SmallFms(2), Act::Enter]);
        crew.press("Rename");
        crew.work(&[Act::SmallFms(-1), Act::Enter, Act::Enter]);
        is_refused(&mut crew, &["B"]);
        let plan = &mut crew.flight.deck.counted.plan;
        let is_outside = plan.navigation().plan().legs().is_empty();
        plan.command(if is_outside {
            &PlanCommand::CancelDirect
        } else {
            &PlanCommand::Clear
        });
        crew.press("Rename");
        crew.work(&[Act::SmallFms(-1), Act::Enter, Act::Enter]);
        assert_eq!(
            (crew.own().fault, &names(&crew)[..]),
            (None, &["A".to_owned()][..])
        );
    }
}
