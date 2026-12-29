// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The altimeter setting flashes where it is to be changed to the standard pressure or from it.
//!
//! It begins when the aircraft climbs past 200 feet below the transition altitude, or descends past 200 feet
//! above the transition level, and it ends when the setting is changed or the alert is not wanted any more. It
//! goes on when the aircraft turns back before that.
//!
//! Assumed: nothing flashes when the setting is already the one that it is to become. The altitude counts as the
//! altimeter shows it, and the level by the standard pressure.

use avionics_base::readings::AltimeterSetting;

use crate::setup::Transition;

/// So far before the transition it begins, in feet.
const BEFORE_FT: f64 = 200.0;

/// Where the aircraft is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Height {
    /// The altitude by the setting, in feet above the sea.
    pub(crate) altitude_ft: f64,
    /// That by the standard pressure.
    pub(crate) pressure_ft: f64,
}

/// Which of the two it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Flashes {
    /// On the way up.
    Altitude,
    /// On the way down.
    Level,
}

/// What is remembered of the last step.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Watch {
    /// Where the aircraft was when that was known last, and by which setting.
    last: Option<(Height, AltimeterSetting)>,
    flashes: Option<Flashes>,
}

impl Watch {
    /// Goes on to where the aircraft is now. While that is not known the last place stays, so that a transition
    /// that was passed meanwhile is not missed.
    pub(crate) fn step(
        &mut self,
        height: Option<Height>,
        setting: AltimeterSetting,
        wanted: Transition,
    ) {
        let Transition { altitude, level } = wanted;
        let is_wanted = |flashes: &Flashes| match flashes {
            Flashes::Altitude => altitude.is_on,
            Flashes::Level => level.is_on,
        };
        // Another setting moves the altitude that is shown without a climb.
        let before = self.last.filter(|(_, by)| *by == setting);
        if self.last.is_some() && before.is_none() {
            self.flashes = None;
        }
        self.flashes = self.flashes.filter(is_wanted);
        let Some(now) = height else {
            if before.is_none() {
                self.last = None;
            }
            return;
        };
        self.last = Some((now, setting));
        let Some((before, _)) = before else {
            return;
        };
        let is_standard = setting == AltimeterSetting::Standard;
        let begins_ft = f64::from(altitude.at) - BEFORE_FT;
        let climbs = before.altitude_ft < begins_ft && now.altitude_ft >= begins_ft;
        if altitude.is_on && !is_standard && climbs {
            self.flashes = Some(Flashes::Altitude);
        }
        let begins_ft = f64::from(level.at) * 100.0 + BEFORE_FT;
        let descends = before.pressure_ft > begins_ft && now.pressure_ft <= begins_ft;
        if level.is_on && is_standard && descends {
            self.flashes = Some(Flashes::Level);
        }
    }

    /// Whether the setting flashes.
    pub(crate) const fn flashes(&self) -> bool {
        self.flashes.is_some()
    }

    /// Forgets the flight before.
    pub(crate) fn new_flight(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests;
