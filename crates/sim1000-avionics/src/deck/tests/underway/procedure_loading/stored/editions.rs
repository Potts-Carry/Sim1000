// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What another edition of the database, or none, makes of a stored plan with procedures.

use avionics_base::navdata::ApproachGuidance;
use avionics_plan::LoadedProcedure;

use super::*;

/// The new edition guides on the approach more coarsely, calls it otherwise and lets it serve another runway: so it is
/// flown, and so it is shown when it is opened.
///
/// [2: PRC-117]
#[test]
fn a_procedure_is_what_the_database_makes_of_it_now() {
    let (mut crew, world) = opened();
    crew.work(&[Act::Softkey(8), Act::Enter]);
    crew.pick("RNAV Y 36");
    crew.pick("BEGIN");
    crew.go_to(Cursor::Load);
    crew.load_the_first();
    let of = |approach: Option<&LoadedProcedure>| {
        let approach = approach.unwrap();
        let runway = approach.runway.unwrap().as_str().to_owned();
        let title = approach.title.as_str().to_owned();
        (title, approach.guidance, runway)
    };
    let before = (
        "RNAV Y 36".to_owned(),
        ApproachGuidance::Lpv,
        "36".to_owned(),
    );
    let stored = crew.flight.stored.on_the_shelf(0);
    assert_eq!(of(stored.procedure(ProcedureKind::Approach)), before);
    for row in world.0.rows.borrow_mut().iter_mut() {
        if row.key == "R36" {
            (row.title, row.guidance) = ("RNAV Z 36L", ApproachGuidance::Lnav);
            row.runway = Some("36L");
        }
    }
    let after = (
        "RNAV Z 36L".to_owned(),
        ApproachGuidance::Lnav,
        "36L".to_owned(),
    );
    crew.fly_it();
    let flown = crew.flight.deck.navigation().plan();
    assert_eq!(of(flown.procedure(ProcedureKind::Approach)), after);
    crew.open_again();
    let shown = crew.page().plan.unwrap();
    assert_eq!(of(shown.procedure(ProcedureKind::Approach)), after);
}

/// The database fails and returns, or has another edition, while the cursor stands still on the plan.
///
/// [2: PRC-117 limit]
#[test]
fn the_list_goes_with_the_database_without_a_hand() {
    let (mut crew, world) = with(&[8, 7]);
    crew.close_it();
    crew.work(&[]);
    let nm = |crew: &Crew| crew.page().catalogue.unwrap().info.unwrap().nm;
    let whole = nm(&crew);
    assert!(whole.is_some());
    for fails in [Fails::Legs, Fails::All, Fails::Elsewhere] {
        world.0.fails.set(fails);
        crew.wait();
        assert_eq!(nm(&crew), None);
        world.0.fails.set(Fails::Nothing);
        crew.wait();
        assert_eq!(nm(&crew), whole);
    }
    world.0.moved_deg.set(1.0);
    crew.wait();
    assert_ne!(nm(&crew), whole);
}

/// The same on the page that works out a trip along it.
///
/// [2: PRC-117 limit]
#[test]
fn the_trip_goes_with_the_database_without_a_hand() {
    let (mut crew, world) = with(&[8, 7]);
    crew.close_it();
    crew.work(&[Act::FlightPlan]);
    crew.work(&[Act::LargeFms(3), Act::SmallFms(-1)]);
    crew.work(&[Act::PushFms, Act::SmallFms(1)]);
    crew.wait();
    let nm = |crew: &Crew| {
        let page = crew.page().trip.unwrap();
        assert_eq!(page.plan, 1);
        page.trip.distance
    };
    let whole = nm(&crew);
    assert!(whole.is_some());
    world.0.fails.set(Fails::All);
    crew.wait();
    assert_eq!(nm(&crew), None);
    world.0.fails.set(Fails::Nothing);
    crew.wait();
    assert_eq!(nm(&crew), whole);
    world.0.moved_deg.set(1.0);
    crew.wait();
    assert_ne!(nm(&crew), whole);
}

/// The new edition has more legs than the plan has room for behind its many waypoints, or more than any plan has. It is
/// neither flown nor opened, and the crew is told why.
///
/// [2: PRC-117 limit]
#[test]
fn a_stored_plan_that_has_no_room_for_its_procedures_says_so() {
    let nearly_full = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.set_origin(airport("AAAA", 0.0), numbers)?;
        for place in 0..LEGS - 10 {
            let north = 1.0 + place as f64 * 0.001;
            plan.add(fix(&std::format!("P{place}"), north), numbers)?;
        }
        Ok(())
    };
    for more in [20, 200] {
        let (mut crew, world) = stored_as(&[&nearly_full]);
        crew.work(&[Act::Softkey(6)]);
        crew.load_the_first();
        let stored = crew.on_the_shelf(ProcedureKind::Departure);
        assert!(stored.is_some());
        world.0.more_legs.set(more);
        let fault = |crew: &Crew| crew.page().catalogue.unwrap().fault;
        crew.fly_it();
        assert_eq!(fault(&crew), Some(StoredFault::NoRoom));
        assert_eq!(crew.loaded(), [None, None, None]);
        crew.work(&[Act::Enter]);
        crew.work(&[EDIT]);
        assert_eq!(crew.page().title, "Flight Plan Catalog");
        assert_eq!(fault(&crew), Some(StoredFault::NoRoom));
        assert_eq!(crew.on_the_shelf(ProcedureKind::Departure), stored);
        // With the edition before it is as it was.
        world.0.more_legs.set(0);
        crew.work(&[Act::Enter]);
        crew.fly_it();
        assert_eq!((fault(&crew), crew.loaded()[0].clone()), (None, stored));
    }
}

impl Crew {
    /// Lets a second pass without a hand.
    fn wait(&mut self) {
        for _ in 0..=50 {
            self.work(&[]);
        }
    }
}
