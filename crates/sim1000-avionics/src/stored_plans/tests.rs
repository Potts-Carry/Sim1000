// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::boxed::Box;
use std::format;
use std::vec::Vec;

use avionics_base::navdata::{AltitudeLimit, EmptyNavDb};
use avionics_plan::{CrewAltitude, PlanRefusal};

use super::*;
use crate::flight_plan::FlightPlan;
use crate::flight_plan::tests::{Change, fix, two_points};
use crate::user_points::UserPoints;

/// An empty memory. It is made on a stack of its own, as a host makes it: that of a test has hardly the room.
pub(crate) fn memory() -> Box<StoredPlans> {
    let thread = std::thread::Builder::new().stack_size(8 * 1024 * 1024);
    let made = thread.spawn(Box::<StoredPlans>::default).unwrap();
    made.join().unwrap()
}

/// A plan of this deck with these changes.
pub(crate) fn plan(changes: &[Change<'_>]) -> FlightPlan {
    let mut plan = FlightPlan::default();
    for change in changes {
        plan.change(change).unwrap();
    }
    plan
}

/// A plan of one point, or of several, each a degree to the north of the one before, and the one after the ninetieth
/// on the equator again.
pub(crate) fn through(points: &[&str]) -> FlightPlan {
    let mut plan = FlightPlan::default();
    for (north, point) in (0..).zip(points) {
        let add = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
            plan.add(fix(point, f64::from(north % 90)), numbers)
        };
        plan.change(&add).unwrap();
    }
    plan
}

impl StoredPlans {
    pub(crate) fn keep(&mut self, plan: &FlightPlan) -> Result<usize, StoredFault> {
        self.store(plan)
    }

    /// The plan as it lies on the shelf.
    pub(crate) fn on_the_shelf(&self, place: usize) -> StoredPlan<LEGS> {
        let mut plan = StoredPlan::new();
        self.shelf.read(place, &mut plan).unwrap();
        plan
    }

    /// The names as they are when each place is read.
    fn read_names(&self) -> Vec<Option<PlanName>> {
        let plans = (0..PLANS).map(|place| self.on_the_shelf(place));
        plans
            .map(|plan| (!plan.is_empty()).then(|| PlanName::of(&plan)))
            .collect()
    }
}

/// So a host puts it behind a pointer, and makes it where there is room.
#[test]
fn the_memory_is_as_large_as_it_says() {
    let bytes = size_of::<StoredPlans>();
    assert!((1_300_000..1_500_000).contains(&bytes), "{bytes}");
}

/// [2: FPL-206 normal]
#[test]
fn ninety_nine_plans_of_a_hundred_points_have_room() {
    let mut stored = memory();
    let names: Vec<_> = (0..LEGS).map(|number| format!("P{number}")).collect();
    let points: Vec<_> = names.iter().map(std::string::String::as_str).collect();
    let long = through(&points);
    for place in 0..PLANS {
        assert_eq!(stored.keep(&long), Ok(place));
    }
    assert_eq!(stored.used(), 99);
    assert_eq!(stored.on_the_shelf(98).legs.len(), 100);
    assert_eq!(stored.keep(&long), Err(StoredFault::Full));
    let info = stored
        .info(98, Index::new(&UserPoints::NONE, &EmptyNavDb, None))
        .unwrap();
    let [from, to] = info.ends.map(|end| end.unwrap());
    assert_eq!((from.as_str(), to.as_str()), ("P0", "P99"));
}

/// The names are kept beside the plans, so that nobody reads all of these for the list.
#[test]
fn the_names_are_those_of_the_plans_on_the_shelf() {
    let mut stored = memory();
    stored.keep(&through(&["A", "B"])).unwrap();
    stored.keep(&through(&["C"])).unwrap();
    stored.keep(&plan(&[&two_points])).unwrap();
    assert_eq!(stored.names.to_vec(), stored.read_names());
    let ends = |place| {
        let ends = stored.name(place).unwrap().ends;
        ends.map(|end| end.map(|end| std::string::String::from(end.as_str())))
    };
    let some = |name: &str| Some(name.into());
    assert_eq!(ends(0), [some("A"), some("B")]);
    assert_eq!(ends(1), [some("C"), None]);
    assert_eq!(ends(2), [some("AAAA"), some("BBBB")]);
    stored.delete(1).unwrap();
    assert_eq!(stored.names.to_vec(), stored.read_names());
    assert_eq!(stored.used(), 2);
    assert_eq!(stored.delete(1), Err(StoredFault::Invalid));
    assert_eq!(stored.delete(PLANS), Err(StoredFault::Invalid));
    // The first free place is taken first.
    assert_eq!(stored.keep(&through(&["D", "E"])), Ok(1));
    stored.delete_all();
    assert_eq!(
        (stored.used(), stored.read_names()),
        (0, std::vec![None; PLANS])
    );
}

/// [2: VNV-035]
#[test]
fn the_altitudes_of_the_crew_are_not_stored() {
    let high = CrewAltitude::Own(AltitudeLimit::At(5_000.0));
    let climb = |plan: &mut Plan<LEGS>, _: &mut Numbers| -> Result<(), PlanRefusal> {
        let ids: Vec<_> = plan.legs().iter().map(avionics_plan::PlanLeg::id).collect();
        for id in &ids[1..] {
            plan.set_altitude(*id, high)?;
        }
        Ok(())
    };
    let with = plan(&[&two_points, &climb]);
    let mut stored = memory();
    stored.keep(&with).unwrap();
    let mut bare = StoredPlan::new();
    plan(&[&two_points]).navigation().plan().store(&mut bare);
    assert_eq!(stored.on_the_shelf(0), bare);
}
