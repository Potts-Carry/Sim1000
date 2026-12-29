// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const fn local(offset_min: i16) -> TimeSetting {
    TimeSetting {
        format: TimeFormat::LocalTwentyFour,
        offset_min,
    }
}

const fn hours(hours: u64) -> Duration {
    Duration::from_secs(hours.saturating_mul(3_600))
}

/// The end of February in a leap year, in the hour that the receiver tells.
fn message(hour: f64) -> Utc {
    let begins = Date {
        year: 2024,
        month: 2,
        day: 29,
    };
    Utc::of(begins.begins_s().unwrap() + hour * 3_600.0)
}

#[test]
fn local_time_is_ahead_or_behind_and_goes_round_at_midnight() {
    let told = |setting: TimeSetting, utc| setting.time_of_day(hours(utc)).unwrap();
    assert_eq!(told(local(120), 10), hours(12));
    assert_eq!(told(local(120), 23), hours(1));
    assert_eq!(told(local(-300), 3), hours(22));
    assert_eq!(told(local(-300), 5), hours(0));
    assert_eq!(told(local(330), 0), Duration::from_secs(5 * 3_600 + 1_800));
    // Universal time stays what it is, whatever was entered before.
    let utc = TimeSetting {
        format: TimeFormat::Utc,
        offset_min: 120,
    };
    assert_eq!(told(utc, 23), hours(23));
}

#[test]
fn the_date_is_that_of_the_time_that_is_told() {
    let day = |setting: TimeSetting, message: &Utc, utc| {
        let date = setting.date(message, hours(utc)).unwrap();
        (date.year, date.month, date.day)
    };
    assert_eq!(day(local(0), &message(12.0), 12), (2024, 2, 29));
    assert_eq!(day(local(120), &message(23.0), 23), (2024, 3, 1));
    assert_eq!(day(local(-300), &message(3.0), 3), (2024, 2, 28));
    // Midnight has passed since the message.
    assert_eq!(day(local(0), &message(23.9), 0), (2024, 3, 1));
}

#[test]
fn without_a_date_from_the_receiver_there_is_none() {
    let nothing = Utc::default();
    assert_eq!(local(0).date(&nothing, hours(1)), None);
    let no_year = Utc {
        time: message(1.0).time,
        ..nothing
    };
    assert_eq!(local(0).date(&no_year, hours(1)), None);
}

#[test]
fn local_time_is_no_more_than_fourteen_hours_off() {
    assert!(TimeSetting::is_offset(840) && TimeSetting::is_offset(-840));
    assert!(!TimeSetting::is_offset(841) && !TimeSetting::is_offset(-841));
}
