// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! In which form the displays tell the time of day.
//!
//! It is that of the clock in the corner of the flight display and of the page itself. The page with the timers
//! names universal time beside its own.

use core::time::Duration;

use avionics_base::calendar::{DAY_S, Date};
use avionics_base::readings::Utc;
use serde::{Deserialize, Serialize};

use super::limits::offset;

/// The form.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum TimeFormat {
    /// Local time in two halves of a day.
    LocalTwelve,
    /// Local time.
    LocalTwentyFour,
    /// Universal time.
    #[default]
    Utc,
}

/// The form with what makes local time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TimeSetting {
    /// The form.
    pub format: TimeFormat,
    /// How many minutes local time is ahead of universal time. Behind it that is below zero.
    #[serde(deserialize_with = "offset")]
    pub offset_min: i16,
}

/// No place on the earth has a time further away from universal time: 14 hours. Basis: assumed.
const MOST_MIN: i16 = 14 * 60;

impl TimeSetting {
    /// Whether local time can be so many minutes ahead.
    pub(crate) fn is_offset(minutes: i16) -> bool {
        (-MOST_MIN..=MOST_MIN).contains(&minutes)
    }

    /// The same offset where local time is told, whatever form the displays have.
    pub(crate) const fn local(self) -> Self {
        Self {
            format: TimeFormat::LocalTwentyFour,
            ..self
        }
    }

    /// How many seconds the time that is told is ahead of universal time.
    fn ahead_s(self) -> f64 {
        match self.format {
            TimeFormat::Utc => 0.0,
            TimeFormat::LocalTwelve | TimeFormat::LocalTwentyFour => {
                f64::from(self.offset_min) * 60.0
            }
        }
    }

    /// The time since midnight that is told at this one in universal time.
    pub(crate) fn time_of_day(self, utc: Duration) -> Option<Duration> {
        of_day(utc.as_secs_f64() + self.ahead_s())
    }

    /// The time since midnight in universal time at which this one is told.
    pub(crate) fn universal(self, told: Duration) -> Option<Duration> {
        of_day(told.as_secs_f64() - self.ahead_s())
    }

    /// The instant at which this day is told with this time since midnight, in seconds since 1970.
    pub(crate) fn instant(self, day: Date, told: Duration) -> Option<f64> {
        Some(day.begins_s()? + told.as_secs_f64() - self.ahead_s())
    }

    /// The day that is told at this instant, and the time since midnight.
    pub(crate) fn told(self, unix_s: f64) -> (Date, Option<Duration>) {
        let told = unix_s + self.ahead_s();
        let day = Date::of(told);
        let of_day = day.begins_s().map(|begins| told - begins);
        let of_day = of_day.and_then(|seconds| Duration::try_from_secs_f64(seconds).ok());
        (day, of_day)
    }

    /// The date that is told at this time since midnight, by the last message of a receiver, whose day may
    /// have ended since.
    pub(crate) fn date(self, message: &Utc, utc: Duration) -> Option<Date> {
        let told = utc.as_secs_f64() + self.ahead_s();
        Some(Date::of(begins_s(message, utc)? + told))
    }
}

/// When the day in universal time began to which this time since midnight belongs, in seconds since 1970, by the last
/// message of a receiver, whose day may have ended since.
pub(crate) fn begins_s(message: &Utc, utc: Duration) -> Option<f64> {
    let begins = message.date.known()?.date().begins_s()?;
    let has_ended = utc.as_secs_f64() < message.time.valid()?.0;
    Some(begins + if has_ended { DAY_S } else { 0.0 })
}

/// The time since midnight of one that is less than a day before or behind this day.
fn of_day(seconds: f64) -> Option<Duration> {
    let of_day = if seconds < 0.0 {
        seconds + DAY_S
    } else if seconds >= DAY_S {
        seconds - DAY_S
    } else {
        seconds
    };
    Duration::try_from_secs_f64(of_day).ok()
}

#[cfg(test)]
mod tests;
