// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! An approach of the plan begins to be flown.

use super::*;

impl Crew {
    /// To what is flown, whether straight there, and from which point.
    fn flown(&self) -> Option<(&str, bool, Option<String>)> {
        let active = self.flight.deck.navigation().active()?;
        let from = active.from_ident().map(|ident| ident.as_str().to_owned());
        Some((self.flight.goal(), active.direct().is_some(), from))
    }

    pub(in super::super) fn fly(&mut self, ident: &str) {
        let legs = self.flight.deck.navigation().plan().legs();
        let is_it = |leg: &&PlanLeg| leg.point().is_some_and(|point| *point.ident == *ident);
        let id = legs.iter().find(is_it).unwrap().id();
        let here = Here { at: self.flight.at };
        let plan = &mut self.flight.deck.counted.plan;
        plan.carry_out(&PlanCommand::Activate(id), here).unwrap();
    }

    fn over(&self) -> Option<Over> {
        self.procedures().unwrap().over
    }
}

fn from(ident: &str) -> Option<String> {
    Some(ident.to_owned())
}

/// It is flown straight to its first waypoint, and the plan goes on behind that.
///
/// [2: PRC-084]
#[test]
fn with_an_approach_the_window_opens_on_it_and_the_next_key_flies_it() {
    for on in BOTH {
        let mut crew = Crew::with(on, &[&two_points, &approach]);
        crew.fly("ONE");
        crew.work(&[Act::Procedures]);
        assert_eq!(crew.highlighted(), Some("Activate Approach"));
        crew.work(&[Act::Enter]);
        assert_eq!(crew.procedures(), None);
        assert_eq!(crew.flown(), Some(("BEGIN", true, None)));
        let navigation = crew.flight.deck.navigation();
        let next = navigation.next_place().unwrap();
        let next = navigation.plan().legs()[next].point().unwrap();
        assert_eq!(next.ident.as_str(), "FINAL");
    }
}

/// [2: PRC-076]
#[test]
fn after_vectors_the_course_that_leads_in_to_the_final_fix_is_flown() {
    for on in BOTH {
        let mut crew = Crew::with(on, &[&two_points, &approach]);
        crew.fly("ONE");
        crew.work(&[Act::Procedures, Act::LargeFms(-1)]);
        assert_eq!(crew.highlighted(), Some("Activate Vector-to-Final"));
        crew.work(&[Act::Enter]);
        assert_eq!(crew.procedures(), None);
        assert_eq!(crew.flown(), Some(("FINAL", false, from("BEGIN"))));
    }
}

/// [2: ADD-304]
#[test]
fn an_approach_that_is_flown_is_begun_anew_once_that_is_confirmed() {
    for on in BOTH {
        let mut crew = Crew::with(on, &[&two_points, &approach]);
        crew.fly("FINAL");
        let asks = |is_yes| Some(Over::Discontinue { is_yes });
        crew.work(&[Act::Procedures, Act::Enter]);
        assert_eq!(crew.over(), asks(true));
        crew.work(&[Act::LargeFms(1)]);
        assert_eq!(crew.over(), asks(false));
        crew.work(&[Act::Enter]);
        assert_eq!(crew.over(), None);
        assert_eq!(crew.flown(), Some(("FINAL", false, from("BEGIN"))));
        // The key that takes back leaves the window.
        crew.work(&[Act::Enter]);
        crew.work(&[Act::Clear]);
        assert_eq!(crew.over(), None);
        crew.work(&[Act::Enter]);
        crew.work(&[Act::SmallFms(1), Act::SmallFms(-1), Act::Enter]);
        assert_eq!(crew.procedures(), None);
        assert_eq!(crew.flown(), Some(("BEGIN", true, None)));
    }
}

/// [2: ADD-305]
#[test]
fn after_the_missed_approach_it_is_flown_again_without_a_question() {
    for on in BOTH {
        let mut crew = Crew::with(on, &[&two_points, &approach]);
        crew.fly("GOING");
        crew.work(&[Act::Procedures]);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.procedures(), None);
        assert_eq!(crew.flown(), Some(("BEGIN", true, None)));
    }
}

/// Nobody knows from where it would be flown.
#[test]
fn without_a_place_it_is_said_why_no_approach_begins() {
    for on in BOTH {
        let mut crew = Crew::with(on, &[&two_points, &approach]);
        crew.flight.at = None;
        crew.work(&[Act::Procedures, Act::Enter]);
        assert_eq!(crew.over(), Some(Over::Fault(PlanFault::NoPosition)));
        assert_eq!(crew.flown(), None);
        crew.work(&[Act::LargeFms(1)]);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.over(), None);
        assert_eq!(crew.highlighted(), Some("Activate Approach"));
    }
}

/// The crew confirms only what it has seen, also when the other display has changed the plan since.
#[test]
fn an_approach_that_has_gone_is_not_flown() {
    for on in BOTH {
        let mut crew = Crew::with(on, &[&two_points, &approach]);
        crew.fly("ONE");
        crew.work(&[Act::Procedures]);
        let part = PlanCommand::RemovePart(avionics_plan::Part::Approach);
        let plan = &mut crew.flight.deck.counted.plan;
        plan.carry_out(&part, Here::default()).unwrap();
        crew.work(&[Act::Enter]);
        assert_eq!(crew.over(), None);
        assert_eq!(crew.highlighted(), Some("Select Approach"));
        assert_eq!(crew.flown(), Some(("ONE", false, from("AAAA"))));
    }
}

/// An approach that is loaded for vectors begins with the course to the final fix, and any other with the way
/// straight to its first waypoint.
///
/// [2: PRC-104]
#[test]
fn one_that_begins_with_a_course_is_flown_along_it() {
    use avionics_base::navdata::ApproachGuidance;
    let vectors = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        let last = fix("FINAL", 3.8);
        let at = Fix {
            ident: last.ident,
            at: last.at,
        };
        let mut leg = Leg::course(at, 10.0);
        leg.role = FixRole::Final;
        let point = Some(last);
        let legs = [
            ProcedureLeg { leg, point },
            ProcedureLeg::to(fix("RW36", 3.98), FixRole::MissedApproachPoint),
        ];
        let ils = LoadedProcedure {
            guidance: ApproachGuidance::Ils,
            ..made(ProcedureKind::Approach, "BBBB")
        };
        plan.load(ils, &legs, numbers)
    };
    for on in BOTH {
        for turned in [0, -1] {
            let mut crew = Crew::with(on, &[&two_points, &vectors]);
            crew.fly("ONE");
            crew.work(&[Act::Procedures, Act::LargeFms(turned), Act::Enter]);
            assert_eq!(crew.flown(), Some(("FINAL", false, None)));
            let course = crew.flight.deck.navigation().active().unwrap().figures();
            assert_eq!(course.course_deg, Some(10.0));
        }
        let mut crew = Crew::with(on, &[&two_points, &approach]);
        crew.fly("FINAL");
        crew.work(&[Act::Procedures, Act::Enter]);
        assert_eq!(crew.over(), Some(Over::Discontinue { is_yes: true }));
        crew.work(&[Act::Enter]);
        assert_eq!(crew.flown(), Some(("BEGIN", true, None)));
        let straight = crew.flight.deck.navigation().active().unwrap();
        assert_eq!(straight.from(), crew.flight.at);
    }
}

/// An approach by sight or one for circling can be without a final fix: nothing leads in to it after vectors.
///
/// [2: PRC-018 limit]
#[test]
fn an_approach_without_a_final_fix_has_no_vectors() {
    let short = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        let legs = [
            ProcedureLeg::to(fix("BEGIN", 3.6), FixRole::Initial),
            ProcedureLeg::to(fix("RW36", 3.98), FixRole::MissedApproachPoint),
        ];
        plan.load(made(ProcedureKind::Approach, "BBBB"), &legs, numbers)
    };
    for on in BOTH {
        let mut crew = Crew::with(on, &[&two_points, &short]);
        crew.fly("ONE");
        crew.work(&[Act::Procedures]);
        let offered = crew.offered();
        assert!(offered.contains(&"Activate Approach"));
        assert!(!offered.contains(&"Activate Vector-to-Final"));
        crew.work(&[Act::LargeFms(-1), Act::Enter]);
        assert_eq!(crew.flown(), Some(("BEGIN", true, None)));
    }
}

/// The other display deletes the plan, before the key that confirms or in the same step.
///
/// [2: PRC-104 limit]
#[test]
fn a_question_lapses_when_the_other_display_has_changed_the_plan() {
    let [flight, multi_function] = BOTH;
    for (on, other) in [(flight, multi_function), (multi_function, flight)] {
        for is_at_once in [false, true] {
            let mut crew = Crew::with(on, &[&two_points, &approach]);
            crew.fly("FINAL");
            crew.work(&[Act::Procedures, Act::Enter]);
            crew.work_on(other, &[Act::FlightPlan]);
            assert!(crew.flight.choose(other, "Delete Flight Plan"));
            let asked = Some(Over::Discontinue { is_yes: true });
            assert_eq!(crew.over(), asked);
            let enter = |on| Hand {
                on,
                act: Act::Enter,
            };
            let hands = [enter(other), enter(on)];
            crew.hands(if is_at_once { &hands } else { &hands[..1] });
            assert_eq!(crew.over(), Some(Over::Modified));
            assert_eq!(crew.flown(), None);
            // The next key closes what is said, and the approach has gone.
            crew.work(&[Act::Enter]);
            assert_eq!(crew.over(), None);
            assert!(!crew.offered().contains(&"Activate Approach"));
        }
    }
}

/// `Activate Missed Approach` is offered only at or after the FAF with GPS active and missed legs
/// ahead; switching away from GPS while it is highlighted refuses activation.
///
/// [2: PRC-092, PRC-093]
#[test]
fn activate_missed_approach_requires_faf_and_gps() {
    let missed = "Activate Missed Approach";
    let no_missed = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        let legs = [
            ProcedureLeg::to(fix("BEGIN", 3.6), FixRole::Initial),
            ProcedureLeg::to(fix("FINAL", 3.8), FixRole::Final),
            ProcedureLeg::to(fix("RW36", 3.98), FixRole::MissedApproachPoint),
        ];
        plan.load(made(ProcedureKind::Approach, "BBBB"), &legs, numbers)
    };
    for leg in ["ONE", "BEGIN", "GOING"] {
        let mut crew = Crew::with(Display::Flight, &[&two_points, &approach]);
        crew.fly(leg);
        crew.work(&[Act::Procedures]);
        assert!(!crew.offered().contains(&missed), "{leg}");
    }
    let mut crew = Crew::with(Display::Flight, &[&two_points, &no_missed]);
    crew.fly("FINAL");
    crew.work(&[Act::Procedures]);
    assert!(!crew.offered().contains(&missed));

    // With NAV1 selected instead of GPS, the option is subdued.
    let mut crew = Crew::with(Display::Flight, &[&two_points, &approach]);
    crew.fly("FINAL");
    crew.work_on(Display::Flight, &[Act::Softkey(6)]);
    crew.work(&[Act::Procedures]);
    assert!(!crew.offered().contains(&missed));

    // Highlight on GPS, switch CDI to NAV1 from the other display, then press ENT: refused.
    let mut crew = Crew::with(Display::MultiFunction, &[&two_points, &approach]);
    crew.fly("FINAL");
    crew.work(&[Act::Procedures, Act::LargeFms(1)]);
    assert_eq!(crew.highlighted(), Some(missed));
    crew.work_on(Display::Flight, &[Act::Softkey(6)]);
    crew.work(&[Act::Enter]);
    assert!(!crew.flight.deck.navigation().goes_missed());
    assert!(crew.procedures().is_some());
    assert_ne!(crew.highlighted(), Some(missed));
}

/// Selecting `Activate Missed Approach` before the MAP arms the missed approach (`PRC-088`); once
/// suspended at the MAP (`Waits::AtMissedPoint`), it advances directly onto the missed leg.
///
/// [2: PRC-092, PRC-093]
#[test]
fn activate_missed_approach_from_procedures_on_both_displays() {
    let missed = "Activate Missed Approach";
    for on in BOTH {
        let mut crew = Crew::with(on, &[&two_points, &approach]);
        crew.fly("FINAL");
        crew.work(&[Act::Procedures]);
        assert!(crew.offered().contains(&missed));
        crew.work(&[Act::LargeFms(1)]);
        assert_eq!(crew.highlighted(), Some(missed));
        crew.work(&[Act::Enter]);
        assert_eq!(crew.procedures(), None);
        assert!(crew.flight.deck.navigation().goes_missed());
        assert_eq!(crew.flight.goal(), "FINAL");

        let mut crew = Crew::with(on, &[&two_points, &approach]);
        crew.fly("RW36");
        let map = crew
            .flight
            .deck
            .navigation()
            .active()
            .unwrap()
            .leg()
            .known_end()
            .unwrap();
        crew.flight.at = Some(map.moved(0.0, -0.5));
        crew.flight.step();
        crew.flight.at = Some(map.moved(0.0, 0.5));
        crew.flight.step();
        assert_eq!(
            crew.flight.deck.navigation().waits(),
            Some(avionics_plan::Waits::AtMissedPoint)
        );
        crew.work(&[Act::Procedures, Act::LargeFms(1)]);
        assert_eq!(crew.highlighted(), Some(missed));
        crew.work(&[Act::Enter]);
        assert_eq!(crew.procedures(), None);
        assert_eq!(crew.flight.goal(), "GOING");
    }
}
