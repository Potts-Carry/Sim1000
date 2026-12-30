// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The active flight plan as it was last, which the memory keeps while the displays have no power.

use core::time::Duration;

use avionics_base::earth::LatLon;
use avionics_base::memory::Name;
use avionics_base::navdata::PointKind;
use avionics_plan::{Numbers, Plan, StoredPlan};

use super::{PlanComment, StoredFault, StoredPlans};
use crate::flight_plan::{FlightPlan, LEGS, STORED_NUMBERS};
use crate::waypoint::Index;

/// It, with the altitudes of the crew.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Active {
    /// There is nothing in it where no plan was active.
    plan: StoredPlan<LEGS>,
    /// How long ago the crew has changed it last.
    age: Duration,
    /// How often something else has come here.
    changes: u32,
}

impl Active {
    pub(super) const NONE: Self = Self {
        plan: StoredPlan::new(),
        age: Duration::ZERO,
        changes: 0,
    };
}

impl StoredPlans {
    /// The active plan as it was last, and how long ago it was changed, for a host that writes it to a file. None:
    /// nothing was in it.
    #[must_use]
    pub fn active(&self) -> Option<(&StoredPlan<LEGS>, Duration)> {
        let Active { plan, age, .. } = &self.active;
        (!plan.is_empty()).then_some((plan, *age))
    }

    /// How often that has become another one, for a host that keeps it only then. It begins again after the last number.
    #[must_use]
    pub const fn active_changes(&self) -> u32 {
        self.active.changes
    }

    /// Puts back what a host has read from a file, changed so long ago, for the time before the first step. Whether it
    /// becomes the active plan again the deck decides once it knows where the aircraft is.
    ///
    /// # Errors
    ///
    /// It is no plan, or something that no crew could have entered.
    pub fn put_back_active(
        &mut self,
        kept: &StoredPlan<LEGS>,
        age: Duration,
    ) -> Result<(), StoredFault> {
        self.plan
            .restore(kept, &mut STORED_NUMBERS.clone())
            .map_err(|_| StoredFault::Invalid)?;
        self.active.plan.clone_from(kept);
        self.active.age = age;
        self.active.changes = self.active.changes.wrapping_add(1);
        Ok(())
    }

    /// Time goes by, whether the displays have power or not.
    pub(crate) const fn grow_older(&mut self, by: Duration) {
        self.active.age = self.active.age.saturating_add(by);
    }

    /// Keeps the active `plan`, which the crew has just changed.
    pub(crate) fn keep_active(&mut self, plan: &FlightPlan) {
        plan.navigation().plan().store(&mut self.active.plan);
        // A comment is shorter than a name can be.
        self.active.plan.name = Name::new(plan.comment()).unwrap_or_default();
        self.active.age = Duration::ZERO;
        self.active.changes = self.active.changes.wrapping_add(1);
    }

    /// Nothing is kept of it any more.
    pub(crate) fn forget_active(&mut self) {
        if self.active.plan.is_empty() {
            return;
        }
        self.active.plan.clear();
        self.active.changes = self.active.changes.wrapping_add(1);
    }

    /// The airport where it begins, or its first waypoint when that is an airport and no departure was loaded.
    pub(crate) fn active_origin(&self) -> Option<LatLon> {
        let origin = self
            .active
            .plan
            .origin
            .as_ref()
            .map(|origin| origin.airport.at);
        let first = self
            .active
            .plan
            .legs
            .items()
            .first()
            .map(|leg| &leg.point)
            .filter(|point| point.kind == PointKind::Airport)
            .map(|point| point.at);
        origin.or(first)
    }

    /// The plan with its procedures as the database has them, and what the crew has written about it. Its legs get
    /// these `numbers`.
    pub(crate) fn take_out_active(
        &mut self,
        numbers: &mut Numbers,
        index: Index<'_>,
    ) -> Result<(&Plan<LEGS>, PlanComment), StoredFault> {
        self.lent.clone_from(&self.active.plan);
        self.plan
            .restore(&self.lent, numbers)
            .map_err(|_| StoredFault::Invalid)?;
        let comment = PlanComment::new(&self.lent.name).unwrap_or_default();
        match self.complete(numbers, index)? {
            Some(lacks) => Err(lacks),
            None => Ok((&self.plan, comment)),
        }
    }
}
