// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::wrap_180;

use super::*;

const FRAME: Duration = Duration::from_millis(20);

/// The flight after so many seconds.
fn after(seconds: usize) -> Flight {
    let mut flight = Flight::new();
    for _ in 0..seconds * 50 {
        flight.go_on(FRAME);
    }
    flight
}

#[test]
fn it_is_the_same_each_time_and_ends_a_quarter_further() {
    assert_eq!(after(290), after(290));
    // By then it has flown level for a while, after all that it does.
    let round: f64 = LEGS.iter().map(|[lasts, ..]| lasts).sum();
    let flight = after(round as usize + 30);
    assert!((flight.altitude_ft - ALTITUDE_FT).abs() < 5.0, "{flight:?}");
    assert!(wrap_180(flight.heading_deg - HEADING_DEG - 90.0).abs() < 1.0);
    assert!(flight.climb_ft_min.abs() < 5.0 && flight.turn.abs() < 0.05);
}

#[test]
fn it_stays_what_a_light_aircraft_does_in_an_hour() {
    let mut flight = Flight::new();
    let mut turns = [0.0_f64; 2];
    for _ in 0..3_600 * 5 {
        flight.go_on(FRAME * 10);
        let [left, right] = turns;
        turns = [left.min(flight.bank_deg()), right.max(flight.bank_deg())];
        assert!(
            (4_000.0..5_500.0).contains(&flight.altitude_ft),
            "{flight:?}"
        );
        assert!(
            (95.0..140.0).contains(&flight.ground_speed_kt),
            "{flight:?}"
        );
        assert!((100.0..120.0).contains(&flight.airspeed_kt()));
        assert!((-5.0..10.0).contains(&flight.pitch_deg()));
    }
    // A turn at the standard rate to each side.
    let [left, right] = turns;
    assert!(
        (-19.0..-16.0).contains(&left) && (16.0..19.0).contains(&right),
        "{turns:?}"
    );
}

/// It banks and climbs as the autopilot wants, no more than an aircraft can, and goes on by itself afterwards.
#[test]
fn it_goes_after_what_the_autopilot_wants() {
    let mut flight = after(10);
    let wants = |roll_deg, pitch_deg| {
        Some(Commands {
            roll_deg,
            pitch_deg,
        })
    };
    flight.follow(wants(-20.0, 6.0));
    flight.go_on(FRAME);
    assert!((-0.2..0.0).contains(&flight.bank_deg()), "{flight:?}");
    let before = flight.clone();
    (0..500).for_each(|_| flight.go_on(FRAME));
    assert!((flight.bank_deg() + 20.0).abs() < 0.1, "{flight:?}");
    assert!((flight.pitch_deg() - 6.0).abs() < 0.1, "{flight:?}");
    assert!(wrap_180(flight.heading_deg - before.heading_deg) < -20.0);
    assert!(flight.altitude_ft > before.altitude_ft + 100.0);
    // Nobody can dive it into the sea.
    flight.follow(wants(0.0, -40.0));
    (0..3_600).for_each(|_| flight.go_on(FRAME * 10));
    assert_eq!(flight.altitude_ft, 0.0);
    assert!(flight.airspeed_kt() < 145.0);
    flight.follow(None);
    (0..500).for_each(|_| flight.go_on(FRAME));
    assert!((flight.pitch_deg() - LEVEL_DEG).abs() < 4.0, "{flight:?}");
}

/// The wind from the north-west carries it to the right of where its nose points.
#[test]
fn it_drifts_with_the_wind() {
    let flight = Flight::new();
    let drift = wrap_180(flight.track_deg - flight.heading_deg);
    assert!((5.0..12.0).contains(&drift), "{drift}");
}

/// The deck may stand somewhere for days, on a computer that is busy now and then or sleeps.
#[test]
fn it_flies_on_for_days_and_stays_near_where_it_began() {
    let mut flight = Flight::new();
    let mut high = [f64::MAX, f64::MIN];
    let mut far = 0.0_f64;
    // Frames of any length, and now and then a night.
    for frame in 0..400_000_u64 {
        let millis = match frame {
            _ if frame % 70_001 == 70_000 => 30_000_000,
            _ => 20 + (frame * 7_919) % 1_200,
        };
        flight.go_on(Duration::from_millis(millis));
        let [low, top] = high;
        high = [low.min(flight.altitude_ft), top.max(flight.altitude_ft)];
        far = far.max(flight.place.distance_nm(START));
    }
    assert!(flight.clock() > Duration::from_secs(3 * 86_400));
    let [low, top] = high;
    assert!(
        low > ALTITUDE_FT - 100.0 && top < ALTITUDE_FT + 700.0,
        "{high:?}"
    );
    assert!((3.0..25.0).contains(&far), "{far}");
}

/// Whoever looks at both displays sees what belongs together.
#[test]
fn a_turn_and_a_climb_look_like_what_they_are() {
    let mut flight = Flight::new();
    let mut seen = [0; 4];
    for _ in 0..260 * 50 {
        let before = flight.clone();
        flight.go_on(FRAME);
        let turned = wrap_180(flight.heading_deg - before.heading_deg);
        let climbed = flight.altitude_ft - before.altitude_ft;
        // The wing goes down on the side to which the nose moves.
        if flight.turn.abs() > 0.5 {
            assert_eq!(flight.bank_deg() > 0.0, turned > 0.0);
            seen[usize::from(turned > 0.0)] += 1;
        }
        // It climbs with the nose up and gets slower.
        if flight.climb_ft_min.abs() > 100.0 {
            assert_eq!(flight.pitch_deg() > LEVEL_DEG, climbed > 0.0);
            assert_eq!(flight.airspeed_kt() < AIRSPEED_KT, climbed > 0.0);
            seen[2 + usize::from(climbed > 0.0)] += 1;
        }
    }
    assert!(seen.iter().all(|count| *count > 500), "{seen:?}");
}
