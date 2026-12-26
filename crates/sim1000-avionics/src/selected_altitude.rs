// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The altitude that the crew selects, with the steps of this deck. The altitude itself and the alerter
//! that watches how far away it is are those of the core.
//!
//! Not here yet: the tones of the alerter, and steps in meters.

use avionics_base::readings::Feet;
use avionics_base::time::Time;
use avionics_systems::selected;

pub use avionics_systems::selected::Stage;

use crate::engine_strip::is_dark;

/// What a click of the large ring and one of the small ring adds, in feet.
pub(crate) const LARGE: i32 = 1_000;
pub(crate) const SMALL: i32 = 100;
/// What can be selected, in feet, both ends among it. Basis: assumed.
const SELECTABLE: [i32; 2] = [-1_000, 50_000];
/// Every altitude that can be written.
const ANY: [i32; 2] = [i32::MIN, i32::MAX];

/// The selected altitude as it is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SelectedAltitude {
    /// In feet. There is none at first.
    pub feet: Option<i32>,
    /// What the alerter says.
    pub stage: Stage,
    /// The figures flash, and this is the half in which they are not there.
    pub is_dark: bool,
}

/// The selected altitude with its alerter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Alerter(selected::SelectedAltitude);

impl Alerter {
    /// Selects another altitude, so many clicks of so many feet away, which starts the alerter anew. A
    /// `minimum` altitude that is no whole hundred lies between the steps.
    pub(crate) fn turn(
        &mut self,
        clicks: i8,
        step: i32,
        altitude: Option<Feet>,
        minimum: Option<i32>,
    ) {
        if clicks == 0 {
            return;
        }
        // Where the core counts the first click from.
        let mut from = self.0;
        from.turn(by(0), ANY, altitude);
        let from = from.feet().unwrap_or_default();
        let one = i32::from(clicks.signum()).saturating_mul(step);
        let to = (0..clicks.unsigned_abs()).fold(from, |from, _| next(from, one, minimum));
        self.0
            .turn(by(to.saturating_sub(from)), SELECTABLE, altitude);
    }

    /// Goes on to the `altitude` at `now`. Without one the alerter starts anew.
    pub(crate) fn step(&mut self, now: Time, altitude: Option<Feet>) {
        self.0.step(now, altitude);
    }

    /// What is shown of it at `now`.
    pub(crate) fn shown(&self, now: Time) -> SelectedAltitude {
        SelectedAltitude {
            feet: self.0.feet(),
            stage: self.0.stage(),
            is_dark: self.0.flashes() && is_dark(now),
        }
    }
}

/// All clicks of a hand together, which add so many feet.
const fn by(feet: i32) -> selected::Clicks {
    selected::Clicks {
        clicks: 1,
        each_ft: feet,
    }
}

/// One step on from here, up or down. The steps go by whole hundreds, and stop at the `minimum` on their way
/// when it is none.
fn next(from: i32, step: i32, minimum: Option<i32>) -> i32 {
    let beyond = from.rem_euclid(SMALL);
    let mut whole = from.saturating_sub(beyond);
    if step < 0 && beyond > 0 {
        whole = whole.saturating_add(SMALL);
    }
    let to = whole.saturating_add(step);
    let between = |altitude: &i32| from.min(to) < *altitude && *altitude < from.max(to);
    minimum
        .filter(|altitude| altitude.rem_euclid(SMALL) != 0)
        .filter(between)
        .unwrap_or(to)
}

#[cfg(test)]
mod tests;
