// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What is flown once a procedure has come into the plan, where the crew has not asked for its first leg, or has asked
//! for that of another one.

use avionics_plan::Part;

use super::*;
use crate::procedures::Over as Asked;

impl Crew {
    /// The leg that is flown.
    fn flown_leg(&self) -> Option<String> {
        let active = self.flight.deck.navigation().active();
        active.map(|active| named(active.leg()))
    }

    /// The names by which the plan is called on the display on which the crew works.
    fn ends_of_the_plan(&self) -> [Option<Ident>; 2] {
        match self.on {
            Display::Flight => {
                let unit = self.flight.deck.flight_display().unwrap().unit;
                unit.shown().plan().unwrap().name.ends
            }
            Display::MultiFunction => self.page().plan.unwrap().name.ends,
        }
    }

    /// What the window with the options asks or says on this display. None: it is closed.
    fn over_on(&self, on: Display) -> Option<Option<Asked>> {
        let window = match on {
            Display::Flight => {
                let unit = self.flight.deck.flight_display().unwrap().unit;
                match unit.shown().window {
                    Some(Window::Procedures(window)) => window,
                    _ => return None,
                }
            }
            Display::MultiFunction => *self.page().procedures()?,
        };
        Some(window.over)
    }
}

/// Into a plan without a leg: the one behind the runway is flown. The plan is called by the last waypoint, as it has no
/// other end. Another departure is only loaded.
///
/// [2: PRC-119]
#[test]
fn the_first_leg_of_a_departure_is_flown_when_there_was_none() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[]);
        crew.open(ProcedureKind::Departure);
        crew.work(&[Act::SmallFms(1)]);
        crew.work(&[Act::SmallFms(1), Act::Enter]);
        crew.pick("AWAY4");
        crew.pick("01");
        crew.pick("EAST");
        crew.work(&[Act::Enter]);
        assert_eq!(crew.legs(), ["RW01", "6368ft", "MANSEQ", "AWAY", "EAST"]);
        assert_eq!(crew.flown_leg().as_deref(), Some("6368ft"));
        let [from, to] = crew.ends_of_the_plan().map(Option::unwrap);
        assert_eq!([from.as_str(), to.as_str()], ["AAAA", "EAST"]);
        crew.flight.activate(3);
        crew.load(ProcedureKind::Departure, &["AWAY4", "01", "SOUTH"]);
        assert_eq!(crew.legs(), ["RW01", "6368ft", "MANSEQ", "AWAY", "SOUTH"]);
        assert_eq!(crew.flown_leg().as_deref(), Some("AWAY"));
    }
}

/// A plan that has nothing but its end, an approach there too, is not said to begin at that end.
///
/// [2: PRC-119 limit]
#[test]
fn a_plan_without_a_beginning_has_no_name_for_that() {
    let to_the_end = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.set_destination(airport("BBBB", 4.0), numbers)
    };
    for (on, has_end) in BOTH.into_iter().flat_map(|on| [(on, true), (on, false)]) {
        let changes: &[Change<'_>] = if has_end { &[&to_the_end] } else { &[] };
        let (mut crew, _) = crew(on, changes);
        crew.open(ProcedureKind::Approach);
        if !has_end {
            crew.work(&[Act::SmallFms(1)]);
            crew.work(&[Act::SmallFms(2)]);
        }
        crew.work(&[Act::Enter]);
        crew.pick("RNAV 18");
        crew.pick("BEGIN");
        crew.go_to(Cursor::Load);
        crew.work(&[Act::Enter]);
        assert!(!crew.is_open());
        let ends = crew.ends_of_the_plan();
        let ends = ends.map(|end| end.map(|end| end.as_str().to_owned()));
        assert_eq!(ends, [None, Some("BBBB".to_owned())]);
    }
}

/// The runway from which a departure has begun stays when that is taken out, and is no waypoint to which the plan leads.
/// A plan that comes back to its airport ends there.
///
/// [2: PRC-119 limit]
#[test]
fn the_origin_is_not_the_end_of_a_plan() {
    let there_and_back = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.set_origin(airport("AAAA", 0.0), numbers)?;
        for (name, kind, north) in [
            ("ONE", PointKind::Fix, 0.1),
            ("AAAA", PointKind::Airport, 0.0),
        ] {
            let at = LatLon::new(north, 0.0);
            plan.add(NavPoint::new(Ident::new(name).unwrap(), kind, at), numbers)?;
        }
        Ok(())
    };
    let named = |crew: &Crew| {
        let ends = crew.ends_of_the_plan();
        ends.map(|end| end.map_or(String::new(), |end| end.as_str().to_owned()))
    };
    for on in BOTH {
        let (mut crew, _) = crew(on, &[]);
        crew.open(ProcedureKind::Departure);
        crew.work(&[Act::SmallFms(1)]);
        crew.work(&[Act::SmallFms(1), Act::Enter]);
        crew.pick("AWAY4");
        crew.pick("01");
        crew.pick("EAST");
        crew.work(&[Act::Enter]);
        let plan = &mut crew.flight.deck.counted.plan;
        plan.command(&PlanCommand::RemovePart(Part::Departure));
        crew.work(&[]);
        assert_eq!(crew.legs(), ["RW01"]);
        assert_eq!(named(&crew), ["AAAA", ""]);
    }
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&there_and_back]);
        crew.work(&[Act::FlightPlan]);
        assert_eq!(named(&crew), ["AAAA", "AAAA"]);
    }
}

/// With other legs in the plan none is flown before the crew chooses one.
///
/// [2: PRC-119 invalid]
#[test]
fn a_departure_before_other_legs_is_only_loaded() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        assert_eq!(crew.flown_leg(), None);
        crew.load(ProcedureKind::Departure, &["AWAY4", "01", "EAST"]);
        assert_eq!(crew.flown_leg(), None);
    }
}

/// The new approach is only loaded, and has not got the waypoint to which the aircraft flies: it flies on to that.
///
/// [2: PRC-121]
#[test]
fn the_waypoint_of_an_approach_that_is_replaced_is_flown_to_direct() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.load_approach("RNAV Y 36", "OTHER", Cursor::Activate);
        crew.work(&[]);
        crew.load_approach("RNAV 18", "BEGIN", Cursor::Load);
        crew.work(&[]);
        let some = |word: &str| Some(word.to_owned());
        assert_eq!(crew.flown_leg(), some("OTHER"));
        assert_eq!(crew.loaded()[2], some("RNAV 18"));
        assert!(!crew.legs().contains(&"OTHER".to_owned()));
        let navigation = crew.flight.deck.navigation();
        assert!(navigation.active().unwrap().direct().is_some());
        assert_eq!(navigation.active_place(), None);
        // Until the crew activates another leg, or the approach.
        if on == Display::Flight {
            crew.fly("TWO");
            assert_eq!(crew.flown_leg(), some("TWO"));
        } else {
            crew.work(&[Act::Procedures]);
            crew.work(&[Act::Enter]);
            assert_eq!(crew.flown_leg(), some("BEGIN"));
        }
    }
}

/// The other display loads another approach while the crew is asked whether to begin the one that is flown anew, before
/// or in the same step. The question was not about that one.
///
/// [2: PRC-104 limit]
#[test]
fn another_approach_is_not_begun_by_a_question_about_the_first() {
    for (on, is_at_once) in BOTH.into_iter().flat_map(|on| [(on, false), (on, true)]) {
        let (mut crew, _) = crew(on, &[&two_points]);
        let other = BOTH.into_iter().find(|one| *one != on).unwrap();
        crew.load_approach("RNAV Y 36", "BEGIN", Cursor::Activate);
        crew.fly("FINAL");
        crew.on = other;
        crew.choose_approach("RNAV 18", "BEGIN", Cursor::Activate);
        crew.work_on(on, &[Act::Procedures]);
        crew.work_on(on, &[Act::Enter]);
        let asked = Some(Some(Asked::Discontinue { is_yes: true }));
        assert_eq!(crew.over_on(on), asked);
        let hand = |on| Hand {
            on,
            act: Act::Enter,
        };
        if is_at_once {
            crew.hands(&[hand(other), hand(on)]);
        } else {
            crew.hands(&[hand(other)]);
            crew.fly("FINAL");
        }
        assert_eq!(crew.over_on(on), Some(Some(Asked::Modified)));
        assert_eq!(crew.loaded()[2].as_deref(), Some("RNAV 18"));
        let goal = if is_at_once { "BEGIN" } else { "FINAL" };
        assert_eq!(crew.flight.goal(), goal);
        // The next key closes what is said, and the one after it is for what there is now.
        crew.work_on(on, &[Act::Enter]);
        assert_eq!(crew.over_on(on), Some(None));
        assert_eq!(crew.flight.goal(), goal);
        crew.work_on(on, &[Act::Enter]);
        assert_eq!(crew.over_on(on), asked);
        crew.work_on(on, &[Act::Enter]);
        assert_eq!(crew.over_on(on), None);
        assert_eq!(crew.flight.goal(), "BEGIN");
    }
}
