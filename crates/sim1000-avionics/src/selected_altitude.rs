// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The altitude that the crew has selected, and the alerter that watches how far away it is.
//!
//! Not here yet: the tones of the alerter, and steps in meters.

use core::time::Duration;

use avionics_base::time::Time;

use crate::engine_strip::is_dark;

/// What a click of the large ring and one of the small ring adds, in feet.
pub(crate) const LARGE: i32 = 1_000;
pub(crate) const SMALL: i32 = 100;
/// What can be selected, in feet, both ends among it. Basis: assumed.
const SELECTABLE: [i32; 2] = [-1_000, 50_000];

/// The alerter calls when this many feet are left, and again when no more than the second are. From there
/// on it calls when they are exceeded.
const APPROACHING_FT: f64 = 1_000.0;
const BAND_FT: f64 = 200.0;
/// How long it flashes each time.
const FLASHING: Duration = Duration::from_secs(5);

/// How the aircraft stands to the selected altitude.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Stage {
    /// It is far from there, or nobody knows.
    #[default]
    Far,
    /// It comes near.
    Approaching,
    /// It is there.
    Reached,
    /// It was there and has left again.
    Left,
}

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
pub(crate) struct Alerter {
    feet: Option<i32>,
    /// None until the altitude has been seen once since the last change.
    stage: Option<Stage>,
    /// When it began to flash.
    called: Option<Time>,
}

impl Alerter {
    /// Selects another altitude, so many clicks of so many feet away, which starts the alerter anew. The
    /// first one is counted from the hundred next to `altitude`, or from zero when that is not known.
    /// Basis of that: assumed. A `minimum` altitude that is no whole hundred lies between the steps.
    pub(crate) fn turn(
        &mut self,
        clicks: i8,
        step: i32,
        altitude: Option<f64>,
        minimum: Option<i32>,
    ) {
        if clicks == 0 {
            return;
        }
        let from = self.feet.unwrap_or_else(|| {
            let hundreds = altitude.unwrap_or_default() / f64::from(SMALL);
            let up = if hundreds < 0.0 { -0.5 } else { 0.5 };
            ((hundreds + up) as i32).saturating_mul(SMALL)
        });
        let [least, greatest] = SELECTABLE;
        let one = i32::from(clicks.signum()).saturating_mul(step);
        let to = (0..clicks.unsigned_abs()).fold(from, |from, _| next(from, one, minimum));
        let to = Some(to.clamp(least, greatest));
        if self.feet != to {
            *self = Self {
                feet: to,
                ..Self::default()
            };
        }
    }

    /// Goes on to the `altitude` in feet at `now`. Without one the alerter starts anew.
    ///
    /// It flashes when the aircraft passes one of its marks, and not for where the aircraft was already
    /// when the altitude was selected. Basis of that: assumed.
    pub(crate) fn step(&mut self, now: Time, altitude: Option<f64>) {
        let (Some(feet), Some(altitude)) = (self.feet, altitude) else {
            self.stage = None;
            self.called = None;
            return;
        };
        let away = (altitude - f64::from(feet)).abs();
        let stage = match self.stage {
            _ if away <= BAND_FT => Stage::Reached,
            Some(Stage::Reached | Stage::Left) => Stage::Left,
            _ if away <= APPROACHING_FT => Stage::Approaching,
            _ => Stage::Far,
        };
        if self.stage.is_some_and(|before| before != stage) {
            self.called = (stage != Stage::Far).then_some(now);
        }
        self.stage = Some(stage);
        // When the clock was set back the time begins anew.
        self.called = self
            .called
            .map(|called| called.min(now))
            .filter(|called| now.since(*called).unwrap_or_default() < FLASHING);
    }

    /// What is shown of it at `now`.
    pub(crate) fn shown(&self, now: Time) -> SelectedAltitude {
        SelectedAltitude {
            feet: self.feet,
            stage: self.stage.unwrap_or_default(),
            is_dark: self.called.is_some() && is_dark(now),
        }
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
