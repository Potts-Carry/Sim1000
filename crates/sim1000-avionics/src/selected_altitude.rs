// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The altitude that the crew selects, with the steps of this deck. The altitude itself and the alerter
//! that watches how far away it is are those of the core.

use avionics_base::readings::Feet;
use avionics_base::time::Time;
use avionics_systems::selected::{self, KeptAltitude};

pub use avionics_systems::selected::Stage;

use crate::engine_strip::is_dark;
use crate::flight_display::HeightUnit;

/// How many small steps a click of the large ring and one of the small ring adds. A small step is 100 feet
/// or 50 meters.
pub(crate) const LARGE: i32 = 10;
pub(crate) const SMALL: i32 = 1;
/// What can be selected, in feet, both ends among it. Basis: assumed.
const SELECTABLE: [i32; 2] = [-1_000, 50_000];
/// An aircraft that flies level at a mark goes to and fro over it. The tone sounds there again only once the
/// aircraft has been so many feet back. Basis: assumed.
const BACK_FT: f64 = 50.0;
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
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Alerter {
    core: selected::SelectedAltitude,
    /// Its tone sounds in the last step.
    sounds: bool,
    /// So many feet from the altitude it sounded for a thousand feet, until the aircraft has been back.
    came_at: Option<f64>,
    /// The same for the aircraft that left the altitude.
    left_at: Option<f64>,
}

impl Alerter {
    /// Selects another altitude, so many clicks of so many small steps away, which starts the alerter anew.
    /// The steps are those of the `unit` of the tape, which the guide calls the metric mode when it is meters;
    /// that these two are one is derived. A `minimum` altitude that is not on them lies between.
    pub(crate) fn turn(
        &mut self,
        clicks: i8,
        step: i32,
        unit: HeightUnit,
        altitude: Option<Feet>,
        minimum: Option<i32>,
    ) {
        if clicks == 0 {
            return;
        }
        // The core counts the first click from the next whole hundred feet, whatever the unit.
        let mut core = self.core;
        core.turn(by(0), ANY, altitude);
        let core = core.feet().unwrap_or_default();
        let scale = Scale::of(unit);
        let seen = altitude.map_or(core, |altitude| scale.nearest(altitude));
        let from = self.core.feet().unwrap_or(seen);
        let one = i32::from(clicks.signum()).saturating_mul(step);
        let to = (0..clicks.unsigned_abs()).fold(from, |from, _| scale.next(from, one, minimum));
        let by = by(to.saturating_sub(core));
        self.reselect(by, scale.selectable(), altitude);
    }

    fn reselect(&mut self, by: selected::Clicks, between: [i32; 2], altitude: Option<Feet>) {
        let before = self.core.feet();
        self.core.turn(by, between, altitude);
        if self.core.feet() != before {
            [self.came_at, self.left_at] = [None; 2];
        }
    }

    /// Selects this altitude in feet, which starts the alerter anew when it is another one. One that cannot
    /// be selected changes nothing. Basis: assumed, as the guide knows only the knob.
    pub(crate) fn select(&mut self, feet: i32) {
        let [least, greatest] = SELECTABLE;
        if (least..=greatest).contains(&feet) {
            // Without an altitude the core counts from zero.
            let from = self.core.feet().unwrap_or_default();
            self.reselect(by(feet.saturating_sub(from)), SELECTABLE, None);
        }
    }

    /// Goes on to the `altitude` at `now`. Without one the alerter starts anew.
    pub(crate) fn step(&mut self, now: Time, altitude: Option<Feet>) {
        let before = KeptAltitude::from(self.core).stage;
        self.core.step(now, altitude);
        let after = KeptAltitude::from(self.core).stage;
        self.sounds = false;
        let (Some(altitude), Some(feet)) = (altitude, self.core.feet()) else {
            [self.came_at, self.left_at] = [None; 2];
            return;
        };
        let away = (altitude.0 - f64::from(feet)).abs();
        self.came_at = self.came_at.filter(|at| away - at < BACK_FT);
        self.left_at = self.left_at.filter(|at| at - away < BACK_FT);
        // Where the aircraft was already when the altitude was selected is no news. One that comes past both
        // marks in one step has passed the first.
        let sounded_at = match (before, after) {
            (Some(Stage::Far), Some(Stage::Approaching | Stage::Reached)) => &mut self.came_at,
            (Some(Stage::Approaching | Stage::Reached), Some(Stage::Left)) => &mut self.left_at,
            _ => return,
        };
        if sounded_at.is_none() {
            *sounded_at = Some(away);
            self.sounds = true;
        }
    }

    /// Whether its tone sounds in the last step.
    pub(crate) const fn sounds(&self) -> bool {
        self.sounds
    }

    /// Resets the alerter state when a new flight begins; the selected altitude stays.
    pub(crate) fn new_flight(&mut self) {
        self.step(Time::START, None);
    }

    /// What is shown of it at `now`.
    pub(crate) fn shown(&self, now: Time) -> SelectedAltitude {
        SelectedAltitude {
            feet: self.core.feet(),
            stage: self.core.stage(),
            is_dark: self.core.flashes() && is_dark(now),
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

/// The altitudes at which the rings stop, all of them small steps from zero. Each is told in the whole feet
/// next to it, from which its meters come back when they are rounded.
#[derive(Clone, Copy)]
struct Scale {
    /// A small step is so many feet, a fraction that is exact.
    feet: i64,
    of: i64,
}

impl Scale {
    const fn of(unit: HeightUnit) -> Self {
        match unit {
            HeightUnit::Feet => Self { feet: 100, of: 1 },
            // 50 / 0.3048
            HeightUnit::Meters => Self {
                feet: 62_500,
                of: 381,
            },
        }
    }

    /// The altitude so many small steps from zero, in whole feet.
    fn at(self, steps: i32) -> i32 {
        let twice = i64::from(steps).saturating_mul(2).saturating_mul(self.feet);
        let feet = twice
            .saturating_add(self.of)
            .div_euclid(self.of.saturating_mul(2));
        i32::try_from(feet).unwrap_or(if steps < 0 { i32::MIN } else { i32::MAX })
    }

    /// How many small steps the last of these altitudes has that is not above `feet`.
    fn below(self, feet: i32) -> i32 {
        let twice = i64::from(feet).saturating_mul(2).saturating_add(1);
        let steps = twice
            .saturating_mul(self.of)
            .div_euclid(self.feet.saturating_mul(2));
        // A small step has more than one foot.
        i32::try_from(steps).unwrap_or_default()
    }

    /// The same for the first that is not below it.
    fn above(self, feet: i32) -> i32 {
        let below = self.below(feet);
        if self.at(below) == feet {
            below
        } else {
            below.saturating_add(1)
        }
    }

    /// The altitude next to the one that the crew sees.
    fn nearest(self, altitude: Feet) -> i32 {
        let steps = altitude.0 * self.of as f64 / self.feet as f64;
        let up = if steps < 0.0 { -0.5 } else { 0.5 };
        self.at((steps + up) as i32)
    }

    /// The least and the greatest of them that can be selected.
    fn selectable(self) -> [i32; 2] {
        let [least, greatest] = SELECTABLE;
        [self.at(self.above(least)), self.at(self.below(greatest))]
    }

    /// One click on from here, up or down. It stops at the `minimum` on its way when that is none of these
    /// altitudes.
    fn next(self, from: i32, steps: i32, minimum: Option<i32>) -> i32 {
        let whole = if steps < 0 {
            self.above(from)
        } else {
            self.below(from)
        };
        let to = self.at(whole.saturating_add(steps));
        let between = |altitude: &i32| from.min(to) < *altitude && *altitude < from.max(to);
        minimum
            .filter(|altitude| self.at(self.below(*altitude)) != *altitude)
            .filter(between)
            .unwrap_or(to)
    }
}

#[cfg(test)]
mod tests;
