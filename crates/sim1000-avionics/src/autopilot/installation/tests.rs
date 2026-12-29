// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::format;
use std::string::String;

use avionics_afcs::installation::Fault;

use super::*;

/// The lines of the table that have a value.
fn lines() -> impl Iterator<Item = &'static str> {
    let all = OF_172S.lines();
    all.filter(|line| !line.starts_with('#') && !line.starts_with("row"))
}

/// The table with the numbers 1, 2, 3 and so on for its values, so that each is seen where it goes.
fn numbered() -> Installation {
    let mut text = COLUMNS.join("\t");
    for (place, line) in lines().enumerate() {
        let (before, _) = line.rsplit_once('\t').unwrap();
        text = format!("{text}\n{before}\t{}", place.saturating_add(1));
    }
    read(&text).unwrap()
}

const fn seconds(number: u64) -> Duration {
    Duration::from_secs(number)
}

const fn range(least: f64, greatest: f64, step: f64) -> Range {
    Range {
        least,
        greatest,
        step,
    }
}

const fn push(from: f64, full: f64, until: f64) -> PushLimit {
    PushLimit { from, full, until }
}

/// [2: AFC-087, AFC-090, AFC-091, AFC-121, AFC-122, AFC-127, AFC-129]
#[test]
fn what_the_modes_keep_goes_where_it_belongs() {
    let is = numbered();
    assert_eq!(is.ranges.pitch_deg, range(1.0, 2.0, 3.0));
    assert_eq!(is.ranges.vertical_speed_fpm, range(4.0, 5.0, 6.0));
    assert_eq!(is.ranges.airspeed_kt, range(7.0, 8.0, 9.0));
    assert_eq!((is.steepest.pitch_deg, is.steepest.bank_deg), (10.0, 11.0));
    let hold = RollHold {
        from_deg: 13.0,
        to_deg: 14.0,
    };
    let banks = BankLimits {
        greatest_deg: 12.0,
        roll_hold: hold,
        to_heading: TurnBank::Most(15.0),
        onto_course: TurnBank::Most(16.0),
        along_course: TurnBank::Most(17.0),
        by_navigator_deg: Some(18.0),
    };
    assert_eq!(is.banks, banks);
    let met = DescentMet {
        after: Some(seconds(19)),
        beyond_ft: 20.0,
        within_ft: 21.0,
    };
    let descent = is.rules.descent;
    assert_eq!(descent.met_again, met);
    let lost = [descent.jump_ft, descent.lost_when_fast_ft];
    assert_eq!(lost, [Some(22.0), Some(23.0)]);
    assert_eq!(is.rules.go_around.pitch_deg, 24.0);
}

/// [2: AFC-199, AFC-200]
#[test]
fn what_the_crew_is_told_and_the_airspeeds_go_where_they_belong() {
    let is = numbered();
    let alerts = AlertTimes {
        flash: seconds(25),
        tone: Some(seconds(26)),
        test: TestTimes {
            runs: seconds(27),
            fails_after: Some(seconds(28)),
            fails_by_button: true,
        },
        switch_stuck_after: Some(seconds(29)),
    };
    assert_eq!(is.alerts, alerts);
    let slow = is.speeds.slow.unwrap();
    let rule = SlowRule {
        told_at_kt: 30.0,
        told_ahead: Some(seconds(31)),
        begins: SlowSign::Airspeed(32.0),
        ends: SlowEnd::Airspeed(33.0),
        sets_back: Some(SetBack::Both),
    };
    assert_eq!((slow.rule, slow.critical), (rule, None));
    let fast = is.speeds.fast;
    assert_eq!((fast.from_kt, fast.until_kt), (34.0, 35.0));
}

#[test]
fn the_protection_the_effort_and_the_trim_go_where_they_belong() {
    let is = numbered();
    let its = is.stability.unwrap();
    assert_eq!((its.watches_above_ft, its.ends_below_ft), (36.0, 37.0));
    let flying = InFlight {
        ground_speed_kt: 38.0,
        true_airspeed_kt: 39.0,
    };
    assert_eq!(its.in_flight, Some(flying));
    assert_eq!(its.bank_deg, push(40.0, 41.0, 42.0));
    assert_eq!(its.nose_up_deg, push(43.0, 44.0, 45.0));
    assert_eq!(its.nose_down_deg, push(46.0, 47.0, 48.0));
    let slow = SlowPush::Airspeed {
        limit_kt: push(49.0, 50.0, 51.0),
        after: seconds(52),
    };
    assert_eq!(its.slow, slow);
    assert_eq!(its.fast_kt, push(53.0, 54.0, 55.0));
    let level = (its.level.after, its.level.within);
    assert_eq!(level, (seconds(56), seconds(57)));
    let effort = Effort {
        share: 58.0,
        after: seconds(59),
    };
    assert_eq!(is.effort, Some(effort));
    let trim = [(60.0, 61.0), (62.0, 63.0), (64.0, 65.0)];
    let trim = trim.map(|(airspeed_kt, rate)| TrimPoint { airspeed_kt, rate });
    assert_eq!(is.trim_rate, TrimRate::ByAirspeed(trim));
}

/// What is left are rules that the shared autopilot does not have yet. It refuses to fly without them.
#[test]
fn the_table_of_this_aircraft_contradicts_itself_nowhere() {
    let is = read(OF_172S).unwrap();
    for fault in is.faults() {
        assert!(matches!(fault, Fault::NoRule(_)), "{fault:?}");
    }
}

/// [2: AFC-218, AFC-219, AFC-374]
#[test]
fn the_nose_goes_up_for_a_high_airspeed_only_in_the_modes_of_the_guide() {
    let modes = read(OF_172S).unwrap().speeds.fast.modes;
    let held: std::vec::Vec<_> = Vertical::ALL
        .into_iter()
        .filter(|mode| modes.has(*mode))
        .collect();
    let guide = [
        Vertical::Pitch,
        Vertical::SelectedCapture,
        Vertical::DescentCapture,
        Vertical::VerticalSpeed,
        Vertical::Airspeed,
        Vertical::Descent,
    ];
    assert_eq!(held.len(), guide.len());
    assert!(guide.iter().all(|mode| held.contains(mode)));
}

/// The error of a table in which the line that begins with `value` in its second cell is replaced.
fn refused(value: &str, by: &str) -> InstallationError {
    let line = lines().find(|line| line.split('\t').nth(1) == Some(value));
    let text = OF_172S.replacen(line.unwrap(), by, 1);
    read(&text).unwrap_err()
}

/// [2: SYS-109 invalid]
#[test]
fn a_table_with_anything_else_in_it_is_refused() {
    use InstallationError::{Missing, NoNumber, OtherValue, TooMuch};
    let other = refused("greatest bank", "AFC-044\tgreatest bank\trad\t0.4");
    assert!(matches!(
        other,
        OtherValue {
            wanted: "greatest bank",
            unit: "deg",
            ..
        }
    ));
    let other = refused("greatest bank", "AFC-044\tgreatest bend\tdeg\t22");
    assert!(matches!(
        other,
        OtherValue {
            wanted: "greatest bank",
            ..
        }
    ));
    for number in ["NaN", "inf", "22°", "-"] {
        let by = format!("AFC-044\tgreatest bank\tdeg\t{number}");
        let error = refused("greatest bank", &by);
        assert!(
            matches!(
                error,
                NoNumber {
                    value: "greatest bank",
                    ..
                }
            ),
            "{number}"
        );
    }
    let time = refused("test of the servos", "AFC-393\ttest of the servos\ts\t-1");
    assert!(matches!(
        time,
        NoNumber {
            value: "test of the servos",
            ..
        }
    ));
    let cells = refused("greatest bank", "AFC-044\tgreatest bank\tdeg");
    assert!(matches!(cells, InstallationError::Table(_)));
    let (before, last) = OF_172S.trim_end().rsplit_once('\n').unwrap();
    let wanted = "rate of the trim from there";
    assert_eq!(read(before), Err(Missing { wanted }));
    let more: String = format!("{}\n{last}\n", OF_172S.trim_end());
    assert!(matches!(read(&more), Err(TooMuch { .. })));
}
