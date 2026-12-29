// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the menu does with the flight plan.

use avionics_base::command::Decide;
use avionics_base::navdata::ProcedureKind;
use avionics_plan::{Here, LegId, LoadedProcedure, PlanCommand, Progress};

use super::Spot;
use crate::flight_plan::Navigation;

/// The option of the menu that flies the leg at the cursor.
pub(crate) const ACTIVATE: &str = "Activate Leg";

/// What the menu does with the plan.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlanOption {
    /// This leg is flown from now on.
    Activate(LegId),
    /// It is flown the other way.
    Invert,
    /// Everything goes out of it, and no leg is flown any more.
    Delete,
    /// It is stored too, and flown on.
    Store,
    /// This procedure goes out of it with all its legs.
    Remove(LoadedProcedure),
}

impl PlanOption {
    /// What the option with this label does with the plan while the cursor is at `spot`. None: nothing there, or
    /// nothing yet.
    pub(crate) fn of(label: &str, navigation: &Navigation, spot: Option<Spot>) -> Option<Self> {
        let removed = |kind| navigation.plan().procedure(kind).copied().map(Self::Remove);
        match label {
            ACTIVATE => match spot? {
                Spot::Leg(id) | Spot::Altitude(id) => Some(Self::Activate(id)),
                Spot::Procedure(_) | Spot::Room | Spot::Comment => None,
            },
            "Remove Departure" => removed(ProcedureKind::Departure),
            "Remove Arrival" => removed(ProcedureKind::Arrival),
            "Remove Approach" => removed(ProcedureKind::Approach),
            "Invert Flight Plan" => Some(Self::Invert),
            "Delete Flight Plan" => Some(Self::Delete),
            "Store Flight Plan" => Some(Self::Store),
            _ => None,
        }
    }

    /// Whether the plan allows it now, on a deck that `can_store` plans or cannot.
    pub(crate) fn is_available(self, navigation: &Navigation, can_store: bool) -> bool {
        let command = match self {
            Self::Activate(id) if can_come(navigation, id) => PlanCommand::Activate(id),
            Self::Activate(_) => return false,
            Self::Invert => PlanCommand::Invert,
            Self::Delete => PlanCommand::Clear,
            Self::Store => return can_store && !navigation.plan().legs().is_empty(),
            Self::Remove(procedure) => PlanCommand::RemovePart(procedure.kind.into()),
        };
        navigation.decide(&command, &Here::default()).is_ok()
    }
}

/// Whether this leg can be the next one to be flown: it lies behind the active one, or nothing of the plan is
/// flown. That the active leg can be activated too while its point is flown direct to is assumed.
fn can_come(navigation: &Navigation, id: LegId) -> bool {
    let mut legs = navigation.plan().legs().iter();
    let place = legs.position(|leg| leg.id() == id);
    match place.and_then(|place| navigation.progress(place)) {
        None | Some(Progress::Next | Progress::Ahead) => true,
        Some(Progress::Active) => {
            let active = navigation.active();
            active.is_some_and(|active| active.direct().is_some())
        }
        Some(Progress::Behind) => false,
    }
}
