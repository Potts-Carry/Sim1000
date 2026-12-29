// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Dead reckoning: where the aircraft is while no satellites tell it.
//!
//! The place goes on from the last one that was measured, with the nose and the airspeed of the aircraft and
//! the wind that was known last. When it may be reckoned at all is for the flight plan to say.

use core::time::Duration;

use avionics_base::earth::{LatLon, wrap_360};
use avionics_base::laws;
use avionics_base::readings::{Bearing, Knots};
use avionics_base::time::Time;

/// So long after the last measured place a reckoned one still guides along a course: 02177-03b#s5-8-dead-reckoning.
const GUIDES: Duration = Duration::from_secs(20 * 60);

/// What goes by the place of the aircraft, with how that was found. Whoever takes the value sees which of the
/// two it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placed<T> {
    /// By the satellites, or without any place.
    Measured(T),
    /// By a place that is only reckoned.
    Reckoned(T),
}

impl<T: Default> Default for Placed<T> {
    fn default() -> Self {
        Self::Measured(T::default())
    }
}

impl<T> Placed<T> {
    /// What `work` makes of it, found in the same way.
    pub fn map<U>(self, work: impl FnOnce(T) -> U) -> Placed<U> {
        match self {
            Self::Measured(value) => Placed::Measured(work(value)),
            Self::Reckoned(value) => Placed::Reckoned(work(value)),
        }
    }

    /// The same of what it holds.
    pub const fn as_ref(&self) -> Placed<&T> {
        match self {
            Self::Measured(value) => Placed::Measured(value),
            Self::Reckoned(value) => Placed::Reckoned(value),
        }
    }

    /// Whether the place is only reckoned.
    #[must_use]
    pub const fn is_reckoned(&self) -> bool {
        matches!(self, Self::Reckoned(_))
    }

    /// The value, however the place was found.
    #[must_use]
    pub fn either(self) -> T {
        let (Self::Measured(value) | Self::Reckoned(value)) = self;
        value
    }

    /// The value, unless the place is only reckoned.
    #[must_use]
    pub fn measured(self) -> Option<T> {
        match self {
            Self::Measured(value) => Some(value),
            Self::Reckoned(_) => None,
        }
    }
}

impl<T> Placed<Option<T>> {
    /// What is known, found in the same way.
    pub fn transpose(self) -> Option<Placed<T>> {
        match self {
            Self::Measured(value) => value.map(Placed::Measured),
            Self::Reckoned(value) => value.map(Placed::Reckoned),
        }
    }
}

/// A motion in a direction from true north: that of the aircraft over the ground or through the air, or that
/// of the wind.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Motion {
    /// Where it goes.
    pub(crate) to: Bearing,
    /// How fast.
    pub(crate) speed: Knots,
}

impl Motion {
    const fn back(self) -> Self {
        Self {
            to: Bearing(self.to.0 + 180.0),
            ..self
        }
    }

    /// What has to be added to `other` for this one. None when one of them is no number.
    fn less(self, other: Self) -> Option<Self> {
        // The wind is what the way over the ground has more than the one through the air, and the core tells
        // from where it comes.
        let (from, speed) = laws::wind(other.to, other.speed, self.to, self.speed)?;
        let to = Bearing(wrap_360(from.0 + 180.0));
        Some(Self { to, speed })
    }
}

/// How an aircraft moves over the ground that moves so through the `air`, with the `wind` that was known last.
/// Without a wind the air is taken to be calm. While its motion through the air is not known it goes straight on
/// as it did `before`. Basis: that the last wind is used is assumed, as is the rest where a value is missing.
fn over_ground(
    air: Option<Motion>,
    wind: Option<Motion>,
    before: Option<Motion>,
) -> Option<Motion> {
    let Some(air) = air else {
        return before;
    };
    wind.map_or(Some(air), |wind| wind.less(air.back()))
}

/// Where the aircraft was last, and how it moved there.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Last {
    at: LatLon,
    /// When it was there. None once the clock was set, which leaves it open how long ago that is.
    when: Option<Time>,
    /// Over the ground.
    motion: Option<Motion>,
}

/// The place of the aircraft from step to step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DeadReckoning {
    /// None until a place is measured, and after it was forgotten.
    last: Option<Last>,
    wind: Option<Motion>,
    /// How long ago the last measured place was. None while the place is not reckoned.
    lasts: Option<Duration>,
}

impl DeadReckoning {
    /// It knows no place.
    pub(crate) const NONE: Self = Self {
        last: None,
        wind: None,
        lasts: None,
    };

    /// Takes over the place that was measured at the instant `when`, with the motion there over the `ground` and
    /// through the `air`.
    pub(crate) fn measure(&mut self, when: Time, at: LatLon, [ground, air]: [Option<Motion>; 2]) {
        let was_measured = self.lasts.take().is_none();
        // Until the receiver tells more, its track is older than the nose, and the difference is no wind.
        if was_measured && self.last.is_some_and(|last| last.when == Some(when)) {
            return;
        }
        self.last = Some(Last {
            at,
            when: Some(when),
            motion: ground,
        });
        let wind = ground.zip(air).and_then(|(ground, air)| ground.less(air));
        self.wind = wind.or(self.wind);
    }

    /// Goes on to `now` without a measured place, in one step however long that is, for an aircraft that moves
    /// so through the `air`. Without any motion the place is lost.
    pub(crate) fn go_on(&mut self, now: Time, air: Option<Motion>) {
        let Some(last) = self.last else {
            return;
        };
        let Some(motion) = over_ground(air, self.wind, last.motion) else {
            self.forget();
            return;
        };
        let since = last.when.and_then(|when| now.since(when));
        let since = since.unwrap_or_default();
        let hours = since.as_secs_f64() / 3_600.0;
        self.last = Some(Last {
            at: last.at.moved(motion.to.0, motion.speed.0 * hours),
            when: Some(now),
            motion: Some(motion),
        });
        self.lasts = Some(self.lasts.unwrap_or_default().saturating_add(since));
    }

    /// Forgets the place: it takes a measured one to begin again.
    pub(crate) const fn forget(&mut self) {
        *self = Self::NONE;
    }

    /// Hears that the clock was set. How long ago the last step was it does not know any more.
    pub(crate) const fn hear_clock_set(&mut self) {
        if let Some(last) = &mut self.last {
            last.when = None;
        }
    }

    /// Where the aircraft was last, measured or reckoned.
    pub(crate) fn last_at(&self) -> Option<LatLon> {
        self.last.map(|last| last.at)
    }

    /// Where the aircraft is and how it moves over the ground. None unless that is reckoned.
    pub(crate) fn reckoned(&self) -> Option<(LatLon, Motion)> {
        let last = self.last.filter(|_| self.lasts.is_some())?;
        Some((last.at, last.motion?))
    }

    /// Whether the wind is not known. The place goes on through calm air then, which nobody has measured.
    pub(crate) const fn is_calm(&self) -> bool {
        self.wind.is_none()
    }

    /// Whether the place still guides along a course.
    pub(crate) fn guides(&self) -> bool {
        self.lasts.is_none_or(|lasts| lasts < GUIDES)
    }
}

#[cfg(test)]
mod tests;
