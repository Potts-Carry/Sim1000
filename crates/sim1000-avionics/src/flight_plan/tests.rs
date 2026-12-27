// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::format;
use std::vec::Vec;

use avionics_base::earth::LatLon;
use avionics_base::memory::{Ident, Name};
use avionics_base::navdata::{
    ApproachGuidance, FixRole, NavPoint, PointKind, ProcedureKind, ProcedureLeg,
};
use avionics_plan::{EndRunway, LoadedProcedure, Numbers, Plan, PlanEnd, PlanRefusal};

use super::*;

type Change<'a> = &'a dyn Fn(&mut Plan<LEGS>, &mut Numbers) -> Result<(), PlanRefusal>;

impl FlightPlan {
    /// Changes the plan as nobody can yet.
    pub(crate) fn change(&mut self, change: Change<'_>) -> Result<(), PlanRefusal> {
        self.navigation.change(Here::default(), change)
    }

    pub(crate) fn command(&mut self, command: &PlanCommand) {
        self.command_at(command, Here::default());
    }

    pub(crate) fn command_at(&mut self, command: &PlanCommand, here: Here) {
        let _outcome = carry_out(&mut self.navigation, command, &here).unwrap();
    }
}

/// A point north of the equator that nobody has published.
fn point(ident: &str, kind: PointKind, north_deg: f64) -> NavPoint {
    NavPoint::new(
        Ident::new(ident).unwrap(),
        kind,
        LatLon::new(north_deg, 0.0),
    )
}

fn fix(ident: &str, north_deg: f64) -> NavPoint {
    point(ident, PointKind::Fix, north_deg)
}

fn airport(ident: &str, north_deg: f64) -> Option<PlanEnd> {
    Some(PlanEnd::at(point(ident, PointKind::Airport, north_deg)))
}

/// From AAAA over ONE and TWO to BBBB.
pub(crate) fn two_points(plan: &mut Plan<LEGS>, numbers: &mut Numbers) -> Result<(), PlanRefusal> {
    plan.set_origin(airport("AAAA", 0.0), numbers)?;
    plan.set_destination(airport("BBBB", 4.0), numbers)?;
    plan.add(fix("ONE", 1.0), numbers)?;
    plan.add(fix("TWO", 2.0), numbers)
}

/// From the runway of AAAA.
pub(crate) fn with_a_runway(
    plan: &mut Plan<LEGS>,
    numbers: &mut Numbers,
) -> Result<(), PlanRefusal> {
    let runway = EndRunway {
        ident: Ident::new("RW01").unwrap(),
        threshold: LatLon::new(0.01, 0.0),
        course_deg: 10.0,
        elevation_ft: 750.0,
    };
    let origin = airport("AAAA", 0.0).map(|origin| PlanEnd {
        runway: Some(runway),
        ..origin
    });
    plan.set_origin(origin, numbers)
}

fn load(
    kind: ProcedureKind,
    [airport, first, second]: [(&str, f64); 3],
) -> impl Fn(&mut Plan<LEGS>, &mut Numbers) -> Result<(), PlanRefusal> {
    let procedure = LoadedProcedure {
        airport: Ident::new(airport.0).unwrap(),
        key: Name::new("MADE1").unwrap(),
        title: Name::new("MADE1").unwrap(),
        kind,
        guidance: ApproachGuidance::Lpv,
        transition: None,
        runway: None,
        is_changed: false,
    };
    let legs =
        [first, second].map(|(ident, at)| ProcedureLeg::to(fix(ident, at), FixRole::Enroute));
    move |plan, numbers| plan.load(procedure, &legs, numbers)
}

fn with(changes: &[Change<'_>]) -> FlightPlan {
    let mut plan = FlightPlan::default();
    for change in changes {
        plan.change(change).unwrap();
    }
    plan
}

fn idents(plan: &FlightPlan) -> Vec<&str> {
    let legs = plan.navigation().plan().legs().iter();
    legs.map(|leg| leg.point().unwrap().ident.as_str())
        .collect()
}

fn departure() -> impl Fn(&mut Plan<LEGS>, &mut Numbers) -> Result<(), PlanRefusal> {
    load(
        ProcedureKind::Departure,
        [("AAAA", 0.0), ("DEPA", 0.2), ("DEPB", 0.4)],
    )
}

fn approach() -> impl Fn(&mut Plan<LEGS>, &mut Numbers) -> Result<(), PlanRefusal> {
    load(
        ProcedureKind::Approach,
        [("BBBB", 4.0), ("APPA", 3.6), ("APPB", 3.8)],
    )
}

/// [2: PRC-078]
#[test]
fn an_approach_follows_the_airport_that_is_flown_over() {
    let plan = with(&[&two_points, &approach()]);
    assert_eq!(
        idents(&plan),
        ["AAAA", "ONE", "TWO", "BBBB", "APPA", "APPB"]
    );
    let legs = plan.navigation().plan().legs();
    assert!(legs[3].leg().overfly);
}

/// [2: FPL-097]
#[test]
fn the_point_that_is_flown_to_stays_the_goal_when_it_is_removed() {
    let mut plan = with(&[&two_points]);
    let id = plan.navigation().plan().legs()[1].id();
    plan.command(&PlanCommand::Activate(id));
    plan.command(&PlanCommand::Remove(id));
    assert_eq!(idents(&plan), ["AAAA", "TWO", "BBBB"]);
    let active = plan.navigation().active().unwrap();
    assert_eq!(active.leg().point().unwrap().ident.as_str(), "ONE");
    assert!(active.direct().is_some());
    assert_eq!(plan.navigation().active_place(), None);
}

/// [2: FPL-082]
#[test]
fn a_procedure_holds_the_airport_at_its_end() {
    let mut plan = with(&[&two_points, &departure(), &approach()]);
    let before = plan.clone();
    let origin = plan.change(&|plan, numbers| plan.set_origin(airport("CCCC", 0.1), numbers));
    let destination =
        plan.change(&|plan, numbers| plan.set_destination(airport("CCCC", 4.1), numbers));
    assert_eq!([origin, destination], [Err(PlanRefusal::HasProcedure); 2]);
    assert_eq!(idents(&plan), idents(&before));
}

#[test]
fn a_plan_that_is_turned_round_has_no_procedures() {
    let mut plan = with(&[&two_points, &departure(), &approach()]);
    plan.command(&PlanCommand::Invert);
    assert_eq!(idents(&plan), ["BBBB", "TWO", "ONE", "AAAA"]);
}

/// [2: FPL-086]
#[test]
fn a_hundred_points_go_into_a_plan() {
    let mut plan = with(&[&two_points]);
    let add = |number: usize| {
        move |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
            let north = 2.0 + number as f64 / 100.0;
            plan.add(fix(&format!("P{number}"), north), numbers)
        }
    };
    for number in 5..=100 {
        plan.change(&add(number)).unwrap();
    }
    assert_eq!(plan.navigation().plan().legs().len(), 100);
    assert_eq!(plan.change(&add(101)), Err(PlanRefusal::Full));
}

/// What a host copies when it takes a flight back.
#[test]
fn the_deck_is_as_large_as_it_says() {
    let bytes = size_of::<crate::deck::Deck>();
    assert!((140_000..145_000).contains(&bytes), "{bytes}");
}

#[test]
fn sizes_for_a_look() {
    use avionics_base::legs::Flown;
    let all = [
        ("deck", size_of::<crate::deck::Deck>()),
        ("plan", size_of::<FlightPlan>()),
        ("legs", size_of::<Plan<LEGS>>()),
        ("leg", size_of::<avionics_plan::PlanLeg>()),
        ("flown", size_of::<Option<Flown>>()),
        ("active", size_of::<avionics_plan::ActiveLeg>()),
        ("points", size_of::<crate::user_points::UserPoints>()),
        ("mfd", size_of::<crate::multi_function_unit::MultiFunctionUnit>()),
        ("mfd shown", size_of::<crate::multi_function_display::MultiFunctionDisplay>()),
        ("pfd shown", size_of::<crate::flight_display::FlightDisplay>()),
    ];
    panic!("SIZES {all:?}");
}
