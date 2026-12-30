// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The flight plans that the crew has stored and the active one, in the file `flight_plans.json` of a folder.
//!
//! Without a folder they end with the program. Each stands there under the number that the crew knows it by. One that
//! cannot be read is lost alone, the crew is told of it, and the file is put aside: requirement FPL-249. The active one
//! has the time of its last change beside it, by the clock of the computer: requirement FPL-250. Only one program
//! should use a folder at a time: without file locking the last writer replaces what another has written.

use std::collections::BTreeMap;
use std::error::Error;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use avionics_memory::{MemoryError, MemoryFile, Remembered};
use avionics_plan::StoredPlan;
use serde::{Deserialize, Serialize};
use sim1000_avionics::flight_plan::LEGS;
use sim1000_avionics::stored_plans::{PLANS, StoredPlans};
use tracing::warn;

const NAME: &str = "flight_plans";

/// What stands in the file.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
struct Plans {
    /// From one on.
    plans: BTreeMap<usize, StoredPlan<LEGS>>,
    active: Option<Active>,
}

/// The active plan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Active {
    plan: StoredPlan<LEGS>,
    /// When the crew has changed it last, in whole seconds since 1970.
    changed_utc_s: u64,
}

/// What the clock of the computer tells since 1970. One that is set before that has no time.
fn clock() -> Duration {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.unwrap_or_default()
}

impl Plans {
    fn of(stored: &mut StoredPlans) -> Self {
        let active = stored.active().map(|(plan, age)| Active {
            plan: plan.clone(),
            changed_utc_s: clock().saturating_sub(age).as_secs(),
        });
        let plans = (1..=PLANS).zip(0..);
        let plans = plans.filter_map(|(number, place)| Some((number, stored.kept(place)?.clone())));
        Self {
            plans: plans.collect(),
            active,
        }
    }

    /// How often one of them was changed.
    const fn changes(stored: &StoredPlans) -> [u32; 2] {
        [stored.changes(), stored.active_changes()]
    }
}

impl Active {
    /// How long ago it was changed. A clock that was set back since then tells nothing, and it counts as new.
    fn age(&self) -> Duration {
        let changed = Duration::from_secs(self.changed_utc_s);
        clock().saturating_sub(changed)
    }
}

/// The file that keeps them, if there is one.
#[derive(Debug, Default)]
pub struct KeptPlans {
    file: Option<MemoryFile<Plans>>,
    /// How often something had been changed among them when the file was as they are. None: it is not.
    written: Option<[u32; 2]>,
    is_lost: bool,
}

impl KeptPlans {
    /// Puts what the file in `folder` has into `stored`, where nothing is yet. The folder is there, if it can be.
    pub fn read_blocking(folder: Option<&Path>, stored: Option<&mut StoredPlans>) -> Self {
        let mut kept = Self {
            file: folder.map(|folder| MemoryFile::in_folder(folder, NAME)),
            written: None,
            is_lost: false,
        };
        let (Some(file), Some(stored)) = (&mut kept.file, stored) else {
            return kept;
        };
        let Some(Remembered {
            memory,
            lost,
            damage,
        }) = file.read_blocking()
        else {
            return kept;
        };
        if let Some(error) = damage {
            let error = &error as &dyn Error;
            warn!(
                error,
                ?lost,
                "flight plans that the crew had stored are lost"
            );
            kept.is_lost = true;
        }
        for (number, plan) in &memory.plans {
            let place = number.checked_sub(1);
            if !place.is_some_and(|place| stored.put_back(place, plan).is_ok()) {
                warn!(number, "a flight plan that the crew had stored is none");
                kept.is_lost = true;
            }
        }
        if let Some(active) = &memory.active
            && stored.put_back_active(&active.plan, active.age()).is_err()
        {
            warn!("the flight plan that was active is none");
            kept.is_lost = true;
        }
        if !kept.is_lost {
            kept.written = Some(Plans::changes(stored));
        } else if let Err(error) = file.put_aside_blocking() {
            warn!(
                error = &error as &dyn Error,
                "the file with them stays where it is"
            );
        }
        kept
    }

    /// Whether there was one that could not be read.
    pub const fn is_lost(&self) -> bool {
        self.is_lost
    }

    /// Keeps what is `stored` now and then, if it has changed.
    pub fn go_on_blocking(&mut self, now: Instant, stored: Option<&mut StoredPlans>) {
        self.write_blocking(stored, |file, plans| file.step_blocking(now, plans));
    }

    /// Keeps what is `stored` at the end.
    pub fn keep_blocking(&mut self, stored: Option<&mut StoredPlans>) {
        self.write_blocking(stored, |file, plans| file.keep_blocking(plans()));
    }

    fn write_blocking(
        &mut self,
        stored: Option<&mut StoredPlans>,
        write: impl FnOnce(&mut MemoryFile<Plans>, &mut dyn FnMut() -> Plans) -> Result<(), MemoryError>,
    ) {
        let (Some(file), Some(stored)) = (&mut self.file, stored) else {
            return;
        };
        let changes = Plans::changes(stored);
        if self.written == Some(changes) {
            return;
        }
        let mut was_due = false;
        let done = write(file, &mut || {
            was_due = true;
            Plans::of(stored)
        });
        match done {
            Ok(()) if was_due => self.written = Some(changes),
            Ok(()) => {}
            // A disk that is full does not end a flight: it is tried again.
            Err(error) => {
                warn!(
                    error = &error as &dyn Error,
                    "the stored flight plans are not kept"
                );
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
