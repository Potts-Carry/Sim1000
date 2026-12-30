// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The active flight plan that was there before the displays had power again.

use core::time::Duration;

use avionics_base::readings::Readings;
use avionics_base::time::Time;
use avionics_plan::Here;

use super::FlightPlan;
use crate::deck::Given;
use crate::engine_strip::Counted;
use crate::stored_plans::{StoredFault, StoredPlans, is_fresh};
use crate::waypoint::Index;

/// How far from the airport where it begins the aircraft can stand.
const NEAR_NM: f64 = 5.0;

/// How long ago it can have been changed.
const LONGEST: Duration = Duration::from_secs(12 * 60 * 60);

/// What the memory has to do with the active plan.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) enum Retained {
    /// Nothing. The displays have no power.
    #[default]
    Rests,
    /// The displays have come on. It has the plan of before, for as long as nobody knows whether that counts.
    Waits {
        /// How often the active plan had been changed when the displays came on.
        since: u32,
        /// When the database could not be read last.
        asked: Option<Time>,
    },
    /// It has the active plan, as it was after so many changes.
    Follows(u32),
}

/// Whether the plan that was active before is so again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Counts {
    Yes,
    No,
    /// That cannot be told yet.
    Unknown,
}

impl FlightPlan {
    /// Keeps the active plan in the memory as often as the crew changes it, once the displays `have_power`. The one of
    /// before comes back if the aircraft stands near the airport where it begins and it is not too old: requirements
    /// FPL-204 and FPL-205.
    pub(crate) fn retain(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        have_power: bool,
        (stored, index): (&mut StoredPlans, Index<'_>),
    ) {
        let before = self.changes;
        self.retained = match self.retained {
            _ if !have_power => Retained::Rests,
            Retained::Rests => self.look_back(now, readings, None, (stored, index)),
            // The crew has begun with another one meanwhile.
            Retained::Waits { since, .. } if since != before => Retained::Follows(since),
            Retained::Waits { asked, .. } => self.look_back(now, readings, asked, (stored, index)),
            Retained::Follows(its) => Retained::Follows(its),
        };
        // The one of before that has just come back is no change by the crew.
        let changes = self.changes;
        if self.retained == Retained::Follows(changes) {
            return;
        }
        if let Retained::Follows(its) = &mut self.retained {
            *its = changes;
            stored.keep_active(self);
        }
    }

    /// After a rewind the shared memory still holds the later plan; the next step writes this deck's active plan back.
    pub(crate) const fn hear_rewind(&mut self) {
        if let Retained::Follows(its) = &mut self.retained {
            *its = self.changes.wrapping_sub(1);
        }
    }

    /// Takes up the plan of before if it counts.
    fn look_back(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        asked: Option<Time>,
        (stored, index): (&mut StoredPlans, Index<'_>),
    ) -> Retained {
        let since = self.changes;
        if asked.is_some_and(|then| is_fresh(then, now)) {
            return Retained::Waits { since, asked };
        }
        let ground = self.whereabouts(now, readings).measured();
        let at = ground.and_then(|ground| ground.at);
        let taken = match counts(now, readings, Here { at }, stored) {
            Counts::Unknown => return Retained::Waits { since, asked: None },
            Counts::No => Err(StoredFault::Invalid),
            Counts::Yes => {
                stored
                    .take_out_active(&mut self.numbers, index)
                    .and_then(|(plan, comment)| {
                        self.fly(plan, comment, Here { at })?;
                        // Restoring at power-up must not retune radios that the crew may have set.
                        self.event = None;
                        Ok(())
                    })
            }
        };
        match taken {
            Ok(()) => {}
            // It is asked again: a computer may need some time to open its database.
            Err(StoredFault::Unreadable) => {
                let asked = Some(now);
                return Retained::Waits { since, asked };
            }
            Err(_) => stored.forget_active(),
        }
        // As it is it stands in the memory, with the time of its last change.
        Retained::Follows(self.changes)
    }
}

impl Counted {
    /// Keeps the active plan in the memory where there is one. Time goes by there since the `last` step also without
    /// power.
    pub(crate) fn retain(
        &mut self,
        given: Given<'_>,
        last: Time,
        have_power: bool,
        stored: Option<&mut StoredPlans>,
    ) {
        let Some(stored) = stored else {
            return;
        };
        stored.grow_older(given.now.since(last).unwrap_or_default());
        let index = given.index(&self.points, &self.plan);
        self.plan
            .retain(given.now, given.readings, have_power, (stored, index));
    }
}

fn counts(now: Time, readings: &Readings<'_>, here: Here, stored: &StoredPlans) -> Counts {
    let Some((_, age)) = stored.active() else {
        return Counts::No;
    };
    let Some(origin) = stored.active_origin().filter(|_| age <= LONGEST) else {
        return Counts::No;
    };
    let airframe = readings.airframe.map(|told| told.read_at(now));
    let stands = airframe.unwrap_or_default().on_ground.known();
    let is_near = here.at.map(|at| at.distance_nm(origin) <= NEAR_NM);
    match (stands, is_near) {
        (Some(false), _) | (_, Some(false)) => Counts::No,
        (Some(true), Some(true)) => Counts::Yes,
        _ => Counts::Unknown,
    }
}
