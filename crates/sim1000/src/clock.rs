// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The time of day in the form that the crew has chosen. No source shows the two forms of local time: their
//! letters, and where they stand, are assumed.

use std::time::Duration;

use avionics_base::calendar::Date;
use sim1000_avionics::setup::TimeFormat;
use sim1000_avionics::utility::figures;

const HALF_A_DAY: Duration = Duration::from_secs(12 * 3_600);
const HOUR: Duration = Duration::from_secs(3_600);

const MONTHS: [&str; 12] = [
    "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
];

/// The day, the month and the year of a date, or lines for one that is not known. Lines are between them.
pub(crate) fn date(date: Option<Date>) -> [String; 3] {
    let Some(date) = date else {
        return ["__", "___", "__"].map(String::from);
    };
    let month = usize::from(date.month).checked_sub(1);
    let month = month.and_then(|month| MONTHS.get(month));
    [
        format!("{:02}", date.day),
        String::from(*month.unwrap_or(&"___")),
        format!("{:02}", date.year.rem_euclid(100)),
    ]
}

/// What time it is that is told.
pub(crate) const fn name(format: TimeFormat) -> &'static str {
    match format {
        TimeFormat::LocalTwelve | TimeFormat::LocalTwentyFour => "LCL",
        TimeFormat::Utc => "UTC",
    }
}

/// The same without the seconds.
pub(crate) fn minutes(time: Duration, format: TimeFormat) -> (String, &'static str) {
    let (mut figures, half) = written(time, format);
    figures.truncate("00:00".len());
    (figures, half)
}

/// The figures of this time since midnight, and the half of the day where they do not tell it.
pub(crate) fn written(time: Duration, format: TimeFormat) -> (String, &'static str) {
    let (time, half) = match format {
        TimeFormat::Utc | TimeFormat::LocalTwentyFour => (time, ""),
        TimeFormat::LocalTwelve => {
            let after_noon = time.checked_sub(HALF_A_DAY);
            let hours = after_noon.unwrap_or(time);
            // The first hour of each half is the twelfth.
            let hours = if hours < HOUR {
                hours + HALF_A_DAY
            } else {
                hours
            };
            (hours, if after_noon.is_some() { "PM" } else { "AM" })
        }
    };
    let [a, b, c, d, e, f] = figures(time);
    (format!("{a}{b}:{c}{d}:{e}{f}"), half)
}
