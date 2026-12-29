// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Another approach than the one that was flown, at the same airport and at another one.

use super::*;

impl Crew {
    /// Where the active leg leads, and what the active approach is called.
    fn flies(&self) -> (Option<String>, Option<String>) {
        let navigation = self.flight.deck.navigation();
        let goal = navigation.active().map(|active| named(active.leg()));
        (goal, self.loaded()[2].clone())
    }
}

/// After the missed approach, without a question whether to end it: the new approach takes the place of the other.
///
/// [2: ADD-306]
#[test]
fn another_approach_of_the_same_airport_is_flown_after_the_missed_one() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.choose_approach("RNAV Y 36", "BEGIN", Cursor::Activate);
        crew.work(&[Act::Enter]);
        crew.fly("GOING");
        crew.choose_approach("RNAV 18", "BEGIN", Cursor::Activate);
        assert_eq!(
            crew.loading().airport.unwrap().waypoint.ident.as_str(),
            "BBBB"
        );
        crew.work(&[Act::Enter]);
        assert!(!crew.is_open());
        let some = |word: &str| Some(word.to_owned());
        assert_eq!(crew.flies(), (some("BEGIN"), some("RNAV 18")));
        let plan = crew.flight.deck.navigation().plan();
        assert_eq!(crew.legs().iter().filter(|leg| *leg == "BEGIN").count(), 1);
        assert_eq!(plan.destination().unwrap().airport.ident.as_str(), "BBBB");
    }
}

/// The plan leads to another airport until the approach is loaded.
///
/// [2: ADD-307]
#[test]
fn an_approach_at_another_airport_is_flown_after_a_direct_course_to_it() {
    let third = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.set_destination(airport("CCCC", 6.0), numbers)
    };
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points, &third]);
        crew.fly("TWO");
        crew.work(&[Act::DirectTo]);
        crew.work(&[Act::SmallFms(1)]);
        crew.work(&[Act::SmallFms(2)]);
        crew.work(&[Act::Enter]);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.flies(), (Some("BBBB".to_owned()), None));
        crew.open(ProcedureKind::Approach);
        crew.work(&[Act::SmallFms(1)]);
        crew.work(&[Act::SmallFms(2)]);
        crew.work(&[Act::Enter]);
        crew.pick("RNAV Y 36");
        crew.pick("BEGIN");
        crew.go_to(Cursor::Activate);
        crew.work(&[Act::Enter]);
        assert!(!crew.is_open());
        let some = |word: &str| Some(word.to_owned());
        assert_eq!(crew.flies(), (some("BEGIN"), some("RNAV Y 36")));
        let plan = crew.flight.deck.navigation().plan();
        assert_eq!(plan.destination().unwrap().airport.ident.as_str(), "BBBB");
    }
}
