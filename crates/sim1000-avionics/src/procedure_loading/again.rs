// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A procedure of which only the name was kept, as in a stored flight plan.

use avionics_base::navdata::{ApproachGuidance, NavDb};
use avionics_plan::LoadedProcedure;

use super::Trouble;
use super::choices::Choices;
use super::sequence::Legs;

/// The one that was `stored` as the `database` has it now, with all its legs. A visual approach that is not there is made
/// from its runway, as when the crew chooses it.
pub(crate) fn again(
    stored: &LoadedProcedure,
    database: &dyn NavDb,
) -> Result<(LoadedProcedure, Legs), Trouble> {
    let choices = Choices {
        database,
        airport: stored.airport,
        kind: stored.kind,
    };
    let found = match choices.keyed(stored)? {
        Some(published) => (published, true),
        None if stored.guidance == ApproachGuidance::Visual => {
            let own = LoadedProcedure {
                is_changed: false,
                ..*stored
            };
            (own, false)
        }
        None => return Err(Trouble::Changed),
    };
    let legs = choices.legs(&found)?;
    Ok((found.0, legs))
}
