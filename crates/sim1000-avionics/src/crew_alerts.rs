// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The crew alerts that are there: what causes each, how heavy it is, since when, and whether the crew has
//! acknowledged it. Their words, colours and sounds are not known here.
//!
//! Not here yet: the causes of optional gear, of the stability protection and of the aileron trim. Nothing
//! tells them.

pub(crate) mod causes;

use avionics_base::time::Time;

/// How heavy an alert is, the lightest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    /// The crew should be aware of it.
    Safe,
    /// It informs.
    Advisory,
    /// The crew may have to act.
    Caution,
    /// The crew has to act at once.
    Warning,
}

/// What causes an alert. One that can come at two levels is one cause.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cause {
    /// Too much carbon monoxide in the cabin.
    CarbonMonoxide,
    /// The voltage of the main bus is too high.
    HighVolts,
    /// The voltage of the main bus is too low.
    LowVolts,
    /// The oil pressure is out of its limits.
    OilPressure,
    /// The protection against flying too slowly works.
    UnderspeedProtection,
    /// Little fuel in the left tank.
    LowFuelLeft,
    /// Little fuel in the right tank.
    LowFuelRight,
    /// Too little suction for the gyro.
    LowVacuum,
    /// The heating of the propeller.
    PropellerHeat,
    /// The standby battery feeds the aircraft.
    StandbyBattery,
    /// The autopilot has lost the aileron trim.
    AileronTrim,
    /// The stability protection is not set up rightly.
    ProtectionMisconfigured,
    /// The stability protection is set up rightly.
    ProtectionConfigured,
    /// The part of the stability protection that goes by airspeed does not work.
    ProtectionDegraded,
    /// The stability protection does not work.
    ProtectionFailed,
    /// The stability protection was switched off.
    ProtectionOff,
}

impl Cause {
    /// Every cause, in the order of the table of alerts. Of two that come at the same moment at the same
    /// level the first stands above. Basis of that: assumed.
    pub const ALL: [Self; 16] = [
        Self::CarbonMonoxide,
        Self::HighVolts,
        Self::LowVolts,
        Self::OilPressure,
        Self::UnderspeedProtection,
        Self::LowFuelLeft,
        Self::LowFuelRight,
        Self::LowVacuum,
        Self::PropellerHeat,
        Self::StandbyBattery,
        Self::AileronTrim,
        Self::ProtectionMisconfigured,
        Self::ProtectionConfigured,
        Self::ProtectionDegraded,
        Self::ProtectionFailed,
        Self::ProtectionOff,
    ];
}

/// The most that can be there at a time: each cause once. So there is always room for one more.
pub const MOST: usize = Cause::ALL.len();

/// An alert that is there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CrewAlert {
    /// What causes it.
    pub cause: Cause,
    /// How heavy it is.
    pub level: Level,
    /// When it came to this level.
    pub since: Time,
    /// The crew has acknowledged it, or need not.
    pub is_acknowledged: bool,
    /// It was there at a lower level before it came to this one.
    pub has_risen: bool,
}

/// A cause that holds at this moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Holds {
    pub(crate) cause: Cause,
    pub(crate) level: Level,
    /// It held already when the system got its power.
    pub(crate) was_there: bool,
}

/// All alerts that are there. The default has none.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CrewAlerts {
    /// From the top: the heaviest first, and of one level the latest first. Behind the last one is nothing.
    /// The order is kept and not worked out from the instants, which go back when the clock is set.
    alerts: [Option<CrewAlert>; MOST],
    /// The heaviest that came with the last step and waits for the crew.
    came: Option<Level>,
}

impl CrewAlerts {
    /// The alerts from the top.
    pub fn all(&self) -> impl Iterator<Item = CrewAlert> + use<> {
        self.alerts.into_iter().flatten()
    }

    /// Whether one of this level waits for the crew to acknowledge it.
    #[must_use]
    pub fn waits(&self, level: Level) -> bool {
        self.all()
            .any(|alert| alert.level == level && !alert.is_acknowledged)
    }

    /// The heaviest level at which an alert came with the last step that waits for the crew.
    #[must_use]
    pub const fn came(&self) -> Option<Level> {
        self.came
    }

    /// The crew acknowledges every alert of this level.
    pub fn acknowledge(&mut self, level: Level) {
        for alert in self.alerts.iter_mut().flatten() {
            alert.is_acknowledged |= alert.level == level;
        }
    }

    /// Forgets that anything came with the last step.
    pub(crate) const fn forget(&mut self) {
        self.came = None;
    }

    /// Goes on to `now`, when these causes hold and no other. A cause that is told at two levels holds at
    /// the higher one.
    pub(crate) fn follow(&mut self, now: Time, holds: &[Option<Holds>]) {
        self.came = None;
        let heaviest = |cause| {
            let its = holds.iter().flatten().filter(|held| held.cause == cause);
            its.copied().max_by_key(|held| held.level)
        };
        let left = self.all().filter(|alert| heaviest(alert.cause).is_some());
        self.alerts = in_places(left);
        for held in Cause::ALL.into_iter().rev().filter_map(heaviest) {
            self.take(now, held);
        }
    }

    /// Puts an alert that is new, or new at its level, on top of those of that level.
    fn take(&mut self, now: Time, held: Holds) {
        let Holds {
            cause,
            level,
            was_there,
        } = held;
        let before = self.all().find(|alert| alert.cause == cause);
        if before.is_some_and(|alert| alert.level == level) {
            return;
        }
        let is_acknowledged = match before {
            Some(alert) => alert.is_acknowledged && level < alert.level,
            None => was_there,
        };
        // Nothing asks the crew to acknowledge what is safe.
        let is_acknowledged = is_acknowledged || level == Level::Safe;
        let has_risen = before.is_some_and(|alert| alert.level < level);
        if !is_acknowledged && (before.is_none() || has_risen) {
            self.came = self.came.max(Some(level));
        }
        let new = CrewAlert {
            cause,
            level,
            since: now,
            is_acknowledged,
            has_risen,
        };
        let others = || self.all().filter(|alert| alert.cause != cause);
        let above = others().filter(|alert| alert.level > level);
        let below = others().filter(|alert| alert.level <= level);
        let all = in_places(above.chain([new]).chain(below));
        self.alerts = all;
    }
}

/// The first `N` of these. Behind the last one is nothing.
pub(crate) fn in_places<T, const N: usize>(mut all: impl Iterator<Item = T>) -> [Option<T>; N] {
    // bounded: it fills an array.
    core::array::from_fn(|_| all.next())
}

#[cfg(test)]
mod tests;
