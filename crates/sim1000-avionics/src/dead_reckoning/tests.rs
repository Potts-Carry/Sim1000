// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const HERE: LatLon = LatLon::new(40.0, -100.0);

fn moves(to: f64, speed: f64) -> Option<Motion> {
    let (to, speed) = (Bearing(to), Knots(speed));
    Some(Motion { to, speed })
}

fn at(seconds: u64) -> Time {
    Time::START.after(Duration::from_secs(seconds))
}

fn is(motion: Option<Motion>, to: f64, speed: f64) {
    let motion = motion.unwrap();
    assert!((motion.to.0 - to).abs() < 1e-6, "{motion:?}");
    assert!((motion.speed.0 - speed).abs() < 1e-6, "{motion:?}");
}

/// 120 knots to the east in a wind of 20 to the south: the way is the longer side of a right triangle.
#[test]
fn the_wind_carries_the_aircraft_along() {
    let south = moves(180.0, 20.0);
    let (to, speed) = (
        90.0 + (20.0_f64 / 120.0).atan().to_degrees(),
        120.0_f64.hypot(20.0),
    );
    is(over_ground(moves(90.0, 120.0), south, None), to, speed);
    // Along it and against it.
    is(over_ground(moves(180.0, 120.0), south, None), 180.0, 140.0);
    is(over_ground(moves(0.0, 120.0), south, None), 0.0, 100.0);
    // A wind that is stronger than the aircraft is fast carries it backwards.
    is(over_ground(moves(0.0, 15.0), south, None), 180.0, 5.0);
}

#[test]
fn what_is_missing_has_something_in_its_place() {
    let (air, before) = (moves(90.0, 120.0), moves(10.0, 100.0));
    assert_eq!(over_ground(air, None, before), air);
    assert_eq!(over_ground(None, moves(180.0, 20.0), before), before);
    assert_eq!(over_ground(None, moves(180.0, 20.0), None), None);
}

/// The wind is that of the last place that was measured with it.
#[test]
fn the_wind_is_what_the_track_has_more_than_the_nose() {
    let mut reckoning = DeadReckoning::NONE;
    reckoning.measure(at(0), HERE, [moves(180.0, 140.0), moves(180.0, 120.0)]);
    is(reckoning.wind, 180.0, 20.0);
    // The nose has turned, and the receiver has told nothing since.
    reckoning.measure(at(0), HERE, [moves(180.0, 140.0), moves(90.0, 120.0)]);
    is(reckoning.wind, 180.0, 20.0);
    reckoning.measure(at(1), HERE, [moves(180.0, 140.0), None]);
    is(reckoning.wind, 180.0, 20.0);
    reckoning.measure(at(2), HERE, [moves(180.0, 130.0), moves(180.0, 120.0)]);
    is(reckoning.wind, 180.0, 10.0);
}

/// The first step begins where and when the place was measured, and the time counts from there.
#[test]
fn it_goes_on_from_the_last_place() {
    let mut reckoning = DeadReckoning::NONE;
    reckoning.measure(at(10), HERE, [moves(0.0, 90.0), None]);
    assert_eq!(reckoning.reckoned(), None);
    reckoning.go_on(at(50), None);
    let (there, motion) = reckoning.reckoned().unwrap();
    assert!((HERE.distance_nm(there) - 1.0).abs() < 1e-9);
    is(Some(motion), 0.0, 90.0);
    assert_eq!(reckoning.lasts, Some(Duration::from_secs(40)));
    reckoning.go_on(at(90), None);
    let (there, _) = reckoning.reckoned().unwrap();
    assert!((HERE.distance_nm(there) - 2.0).abs() < 1e-9);
    assert_eq!(reckoning.lasts, Some(Duration::from_secs(80)));
    // Each place that is measured counts, also one from the instant up to which it was reckoned.
    let measured = LatLon::new(41.0, -100.0);
    reckoning.measure(at(90), measured, [moves(0.0, 90.0), None]);
    assert_eq!(reckoning.reckoned(), None);
    assert_eq!(reckoning.last_at(), Some(measured));
}

/// How long ago the last step was is not known then.
#[test]
fn a_clock_that_is_set_moves_nothing() {
    for seconds in [0, 7_200] {
        let mut reckoning = DeadReckoning::NONE;
        reckoning.measure(at(3_600), HERE, [moves(0.0, 90.0), None]);
        reckoning.go_on(at(3_640), None);
        let before = reckoning.reckoned();
        reckoning.hear_clock_set();
        assert_eq!(reckoning.reckoned(), before);
        reckoning.go_on(at(seconds), None);
        assert_eq!(reckoning.reckoned(), before);
        reckoning.go_on(at(seconds + 40), None);
        let (there, _) = reckoning.reckoned().unwrap();
        assert!((HERE.distance_nm(there) - 2.0).abs() < 1e-9);
        assert_eq!(reckoning.lasts, Some(Duration::from_secs(80)));
    }
}

#[test]
fn without_any_motion_the_place_is_lost() {
    let mut reckoning = DeadReckoning::NONE;
    reckoning.go_on(at(1), moves(0.0, 90.0));
    assert_eq!(reckoning, DeadReckoning::NONE);
    reckoning.measure(at(1), HERE, [None, None]);
    reckoning.go_on(at(2), None);
    assert_eq!(reckoning, DeadReckoning::NONE);
}

#[test]
fn it_guides_for_twenty_minutes() {
    let mut reckoning = DeadReckoning::NONE;
    reckoning.measure(at(0), HERE, [moves(0.0, 90.0), None]);
    reckoning.go_on(at(1), None);
    reckoning.go_on(at(1_199), None);
    assert!(reckoning.guides());
    reckoning.go_on(at(1_200), None);
    assert!(!reckoning.guides());
    reckoning.measure(at(1_202), HERE, [moves(0.0, 90.0), None]);
    assert!(reckoning.guides());
    // In one step however long it is.
    reckoning.go_on(at(2_402), None);
    assert!(!reckoning.guides());
}
