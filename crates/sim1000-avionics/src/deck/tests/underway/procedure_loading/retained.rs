// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The active plan of before comes back with the approach in it, as the database has that now.

use super::*;
use crate::stored_plans::is_fresh;

/// The airplane stands at AAAA with an approach at the other end of the plan, and the deck has just been started again
/// with a database that cannot read this.
fn started_again(fails: Fails) -> (Crew, Shared) {
    let (mut crew, world) = crew(Display::Flight, &[&two_points]);
    crew.flight.says.on_ground = Some(true);
    crew.load_approach("RNAV Y 36", "BEGIN", Cursor::Load);
    crew.work(&[]);
    assert!(crew.flight.stored.active().is_some());
    world.0.fails.set(fails);
    crew.flight.deck = Box::default();
    crew.work(&[]);
    (crew, world)
}

impl Crew {
    fn approach_in_it(&self) -> Option<&str> {
        let plan = self.flight.deck.navigation().plan();
        Some(plan.procedure(ProcedureKind::Approach)?.title.as_str())
    }
}

/// [2: FPL-204 normal] [2: FPL-250]
#[test]
fn an_approach_comes_back_from_the_database() {
    let (crew, _world) = started_again(Fails::Nothing);
    assert_eq!(crew.approach_in_it(), Some("RNAV Y 36"));
}

/// A computer needs some time to open its database. It is asked again once a second.
///
/// [2: FPL-250 failure]
#[test]
fn it_waits_for_a_database_that_cannot_be_read_yet() {
    let (mut crew, world) = started_again(Fails::All);
    let since = crew.flight.now;
    assert!(crew.flight.deck.navigation().plan().legs().is_empty());
    world.0.fails.set(Fails::Nothing);
    while is_fresh(since, crew.flight.now) {
        assert_eq!(crew.approach_in_it(), None);
        crew.work(&[]);
    }
    crew.work(&[]);
    assert_eq!(crew.approach_in_it(), Some("RNAV Y 36"));
}

/// A plan that lacks its approach would lead elsewhere than the crew has seen.
///
/// [2: FPL-250 invalid]
#[test]
fn it_does_not_come_back_without_its_approach() {
    let (mut crew, world) = started_again(Fails::All);
    world.0.rows.borrow_mut().clear();
    world.0.fails.set(Fails::Nothing);
    for _ in 0..120 {
        crew.work(&[]);
    }
    assert!(crew.flight.deck.navigation().plan().legs().is_empty());
    assert!(crew.flight.stored.active().is_none());
}
