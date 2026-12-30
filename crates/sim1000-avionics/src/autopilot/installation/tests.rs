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
    read(&text).unwrap().installation
}

fn of_172s() -> Installation {
    read(OF_172S).unwrap().installation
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
        by_navigator_deg: None,
    };
    assert_eq!(is.banks, banks);
    let met = DescentMet {
        after: Some(seconds(18)),
        beyond_ft: 19.0,
        within_ft: 20.0,
    };
    let descent = is.rules.descent;
    assert_eq!(descent.met_again, met);
    let lost = [descent.jump_ft, descent.lost_when_fast_ft];
    assert_eq!(lost, [Some(21.0), Some(22.0)]);
    assert_eq!(is.rules.go_around.pitch_deg, 23.0);
}

#[test]
fn what_the_crew_is_told_and_the_airspeeds_go_where_they_belong() {
    let is = numbered();
    let alerts = AlertTimes {
        flash: seconds(24),
        tone: Some(seconds(25)),
        test: TestTimes {
            runs: seconds(26),
            fails_after: Some(seconds(27)),
            fails_by_button: true,
        },
        switch_stuck_after: Some(seconds(28)),
    };
    assert_eq!(is.alerts, alerts);
    let slow = is.speeds.slow.unwrap();
    let rule = SlowRule {
        told_at_kt: 29.0,
        told_ahead: Some(seconds(30)),
        begins: SlowSign::Airspeed(31.0),
        ends: SlowEnd::Airspeed(32.0),
        sets_back: Some(SetBack::Both),
    };
    assert_eq!((slow.rule, slow.critical), (rule, None));
    let fast = is.speeds.fast;
    assert_eq!((fast.from_kt, fast.until_kt), (33.0, 34.0));
}

#[test]
fn the_protection_the_effort_and_the_trim_go_where_they_belong() {
    let is = numbered();
    let its = is.stability.unwrap();
    assert_eq!((its.watches_above_ft, its.ends_below_ft), (35.0, 36.0));
    let flying = InFlight {
        ground_speed_kt: 37.0,
        true_airspeed_kt: 38.0,
    };
    assert_eq!(its.in_flight, Some(flying));
    assert_eq!(its.bank_deg, push(39.0, 40.0, 41.0));
    assert_eq!(its.nose_up_deg, push(42.0, 43.0, 44.0));
    assert_eq!(its.nose_down_deg, push(45.0, 46.0, 47.0));
    let slow = SlowPush::Airspeed {
        limit_kt: push(48.0, 49.0, 50.0),
        after: seconds(51),
    };
    assert_eq!(its.slow, slow);
    assert_eq!(its.fast_kt, push(52.0, 53.0, 54.0));
    let level = (its.level.after, its.level.within);
    assert_eq!(level, (seconds(55), seconds(56)));
    let effort = Effort {
        share: 57.0,
        after: seconds(58),
    };
    assert_eq!(is.effort, Some(effort));
    let trim = [(59.0, 60.0), (61.0, 62.0), (63.0, 64.0)];
    let trim = trim.map(|(airspeed_kt, rate)| TrimPoint { airspeed_kt, rate });
    assert_eq!(is.trim_rate, TrimRate::ByAirspeed(trim));
}

/// What is left are rules that the shared autopilot does not have yet. It refuses to fly without them.
#[test]
fn the_table_of_this_aircraft_contradicts_itself_nowhere() {
    for fault in of_172s().faults() {
        assert!(matches!(fault, Fault::NoRule(_)), "{fault:?}");
    }
}

/// The others are those of AFC-002, AFC-026, AFC-031 and AFC-142.
///
/// [2: AFC-029]
#[test]
fn the_deck_has_the_modes_and_the_keys_of_its_controller_and_no_others() {
    let has = of_172s().fitted;
    let modes = [has.level_key, has.track_mode, has.takeoff_mode, has.glide];
    assert_eq!(modes, [false; 4], "none of them has a key");
    assert!(!has.yaw_damper && !has.bank_knob);
    assert!(has.back_course_key && has.vor_approach && has.steering_by_hand);
}

/// [2: AFC-122 limit] [2: AFC-395 limit]
#[test]
fn a_course_is_captured_with_22_degrees_of_bank_and_tracked_with_10() {
    let banks = of_172s().banks;
    let [to_capture, to_track] = [22.0, 10.0].map(TurnBank::Most);
    assert_eq!(banks.onto_course, to_capture);
    assert_eq!(banks.along_course, to_track);
    let of_its_own = banks.by_navigator_deg;
    assert_eq!(of_its_own, None, "a plan is flown as any other course");
}

/// [2: ESP-005 limit] [2: AFC-396 limit]
#[test]
fn the_servos_work_within_50_degrees_of_pitch_and_75_of_bank() {
    let is = of_172s();
    let SteepestAttitude {
        pitch_deg,
        bank_deg,
    } = is.steepest;
    assert_eq!(pitch_deg, 50.0);
    assert_eq!(bank_deg, 75.0);
    // Each push is at its greatest before they let go.
    let its = is.stability.unwrap();
    assert!(its.bank_deg.full < bank_deg);
    assert!(its.nose_up_deg.full < pitch_deg && its.nose_down_deg.full > -pitch_deg);
}

/// [2: ESP-004 limit]
#[test]
fn it_flies_above_30_knots_over_the_ground_or_50_through_the_air() {
    let flies = of_172s().stability.unwrap().in_flight.unwrap();
    assert_eq!(flies.ground_speed_kt, 30.0);
    assert_eq!(flies.true_airspeed_kt, 50.0);
}

/// Its ends are the slowest and the fastest airspeed that the autopilot keeps.
///
/// [2: AFC-392 limit]
#[test]
fn the_trim_runs_slower_the_faster_the_aircraft_flies() {
    let is = of_172s();
    let TrimRate::ByAirspeed(points) = is.trim_rate else {
        panic!("the rate goes by the airspeed");
    };
    let rate_at = |knots| {
        let mut points = points.iter();
        points
            .find(|point| point.airspeed_kt == knots)
            .map(|point| point.rate)
    };
    let kept = is.ranges.airspeed_kt;
    assert_eq!(rate_at(kept.least), Some(1.0));
    assert_eq!(rate_at(110.0), Some(0.7));
    assert_eq!(rate_at(kept.greatest), Some(0.4));
}

/// AFC-192, AFC-193 and AFC-333 ask for it.
#[test]
fn a_course_is_captured_within_one_dot_and_an_arc_is_flown_to_its_end() {
    let rules = of_172s().rules;
    assert_eq!(rules.course_capture, CourseCapture::Near);
    assert!(rules.arc.is_flown_out && rules.arc.ends_when_left);
}

/// AFC-367 and AFC-368 ask for it.
#[test]
fn a_radial_without_its_signal_and_an_approach_led_by_vectors_give_way() {
    let rules = of_172s().rules;
    assert!(rules.radial_ends_with_signal);
    assert!(rules.approach_ends_with_vectors);
}

/// AFC-158, AFC-173 and AFC-312 ask for it, and AFC-116 for the airspeed.
#[test]
fn a_descent_waits_leads_on_to_the_next_and_gives_way_to_another_altitude() {
    let rules = of_172s().rules;
    assert!(rules.descent.is_armed_while_barred, "it can be armed early");
    assert!(rules.descent.arms_next, "the crew presses the key once");
    assert!(rules.descent.ends_when_changed);
    assert!(rules.airspeed_never_leads_away);
}

/// AFC-107 and AFC-114 ask for it.
#[test]
fn an_altitude_is_moved_by_hand_and_an_airspeed_taken_on_the_ground() {
    let ranges = of_172s().ranges;
    assert_eq!(ranges.altitude_by_wheel, None);
    assert_eq!(ranges.airspeed_on_ground, AirspeedOnGround::Present);
}

/// The other one is that of AFC-238.
///
/// [2: AFC-317]
#[test]
fn a_dark_display_ends_the_descent_and_that_of_the_flight_instruments_the_autopilot_too() {
    let rules = of_172s().rules;
    assert!(rules.descent.ends_with_display);
    assert!(rules.disconnects_with_flight_display);
}

/// Its pitch is that of AFC-148, and AFC-275 and AFC-328 have it as one mode.
///
/// [2: AFC-397]
#[test]
fn going_around_is_one_mode_that_the_autopilot_flies_itself() {
    let around = of_172s().rules.go_around;
    assert_eq!(around.pitch_deg, 7.0);
    assert!(around.stays_engaged, "the button does not disconnect it");
    assert!(around.is_one_mode, "a key for one axis ends both");
}

/// The tape has its red stripes from there on.
///
/// [2: AFC-390 limit]
#[test]
fn a_high_airspeed_is_held_back_at_the_speed_that_is_never_exceeded() {
    let is = of_172s();
    let never = 163.0;
    assert_eq!(
        f64::from(crate::airspeed_ranges::OF_172S.never_exceed),
        never
    );
    assert_eq!(
        (is.speeds.fast.from_kt, is.speeds.fast.until_kt),
        (never, never)
    );
    let push = is.stability.unwrap().fast_kt;
    assert_eq!((push.from, push.until), (never, never));
}

/// What is limited is the command of the director, which a pilot follows by hand as the autopilot does.
///
/// [2: AFC-218]
#[test]
fn a_high_airspeed_is_held_back_whoever_flies() {
    assert!(of_172s().speeds.fast.by_hand);
}

/// [2: ESP-010 limit] [2: ESP-012, ESP-013, ESP-015]
#[test]
fn ten_seconds_of_pushing_level_the_aircraft_but_not_for_a_low_airspeed() {
    let its = of_172s().stability.unwrap();
    let level = its.level;
    assert_eq!((level.after, level.within), (seconds(10), seconds(20)));
    assert!(!level.counts_slow);
    assert_eq!(
        level.heights, None,
        "none but that of the protection itself"
    );
    assert_eq!(its.off_after, None, "the button only interrupts it");
}

/// [2: AFC-218, AFC-219, AFC-374]
#[test]
fn the_nose_goes_up_for_a_high_airspeed_only_in_the_modes_of_the_guide() {
    let modes = of_172s().speeds.fast.modes;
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
    let cells = refused("greatest bank", "AFC-044\tgreatest bank\tdeg");
    assert!(matches!(cells, InstallationError::Table(_)));
    let (before, last) = OF_172S.trim_end().rsplit_once('\n').unwrap();
    let wanted = "greatest push of the servos";
    assert_eq!(read(before), Err(Missing { wanted }));
    let more: String = format!("{}\n{last}\n", OF_172S.trim_end());
    assert!(matches!(read(&more), Err(TooMuch { .. })));
}

/// An angle and a vertical speed go both ways, as the table itself has them. All else is more than nothing.
#[test]
fn a_number_that_its_unit_cannot_have_is_refused() {
    let is_refused = |line: &str, number: &str| {
        let (before, _) = line.rsplit_once('\t').unwrap();
        let text = OF_172S.replacen(line, &format!("{before}\t{number}"), 1);
        matches!(read(&text), Err(InstallationError::NoNumber { value, .. })
            if line.split('\t').nth(1) == Some(value))
    };
    for line in lines() {
        let odd: &[&str] = match line.split('\t').nth(2).unwrap() {
            "deg" => &["NaN", "inf", "-181", "181"],
            "ft/min" => &["NaN", "inf", "-inf"],
            _ => &["NaN", "inf", "0", "-0", "-0.5", "-200"],
        };
        for number in odd {
            assert!(is_refused(line, number), "{line} as {number}");
        }
    }
}
