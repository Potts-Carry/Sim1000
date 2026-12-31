// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The autopilot servos of X-Plane through [`Aircraft`].

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use avionics_afcs::demand::{Commands, ServoDemand, TrimDemand};
use avionics_xplane::{FlyError, StandIn};
use sim1000_avionics::autopilot::AutopilotKey;
use sim1000_avionics::deck::Hand;
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;
use sim1000_cockpit::Beside;

use crate::simulator::Simulator;
use crate::xplane::{Aircraft, Seen};

const AP_POWER: &str = "sim/cockpit2/autopilot/autopilot_has_power";
const AP_OVERRIDE: &str = "sim/operation/override/override_autopilot";
const AP_ROLL: &str = "sim/joystick/servo_roll_ratio";
const AP_PITCH: &str = "sim/joystick/servo_pitch_ratio";
const AP_TRIM: &str = "sim/cockpit2/controls/elevator_trim";

fn follow_attitude(roll_deg: f64, pitch_deg: f64) -> ServoDemand {
    ServoDemand {
        power: true,
        follow: Some(Commands {
            roll_deg,
            pitch_deg,
        }),
        trim: TrimDemand::Automatic,
        ..ServoDemand::default()
    }
}

fn step_aircraft(
    stand_in: &mut StandIn,
    aircraft: &mut Aircraft,
    beside: &mut Beside<Seen>,
    now: Instant,
) {
    stand_in.take().unwrap();
    stand_in.fly(0.02);
    stand_in.send().unwrap();
    let heard = aircraft.turn_blocking(now).unwrap();
    beside
        .go_on(|pacer, events| aircraft.turn(&heard, pacer, events))
        .unwrap();
}

fn start_flying() -> (StandIn, Aircraft, Beside<Seen>, Instant) {
    let mut stand_in = StandIn::start().unwrap();
    let mut aircraft = Aircraft::open(stand_in.address()).unwrap();
    let mut beside = Beside::new().with_autopilot();
    let mut now = Instant::now();
    for _ in 0..200 {
        now += Duration::from_millis(20);
        step_aircraft(&mut stand_in, &mut aircraft, &mut beside, now);
        if beside.left().is_some() {
            break;
        }
    }
    assert!(beside.left().is_some(), "the display stays dark");
    (stand_in, aircraft, beside, now)
}

#[test]
fn xplane_has_servos() {
    const { assert!(Aircraft::HAS_SERVOS) };
}

#[test]
fn xplane_autopilot_moves_servos_and_flies_demanded_attitude() {
    let (mut stand_in, mut aircraft, mut beside, mut now) = start_flying();
    stand_in.take().unwrap();
    assert_eq!(stand_in.get(AP_OVERRIDE), 0.0);
    let demand = follow_attitude(18.0, 6.0);
    for _ in 0..2_000 {
        now += Duration::from_millis(20);
        step_aircraft(&mut stand_in, &mut aircraft, &mut beside, now);
        aircraft.fly(&demand, now);
    }
    stand_in.take().unwrap();
    assert_eq!(stand_in.get(AP_OVERRIDE), 1.0);
    assert_eq!(aircraft.servos.last_error, None);
    let roll_off = (stand_in.roll_deg - 18.0).abs();
    let pitch_off = (stand_in.pitch_deg - 6.0).abs();
    assert!(
        roll_off < 0.8 && pitch_off < 0.8,
        "attitude did not converge: roll={}, pitch={}",
        stand_in.roll_deg,
        stand_in.pitch_deg
    );
    assert!(stand_in.get(AP_TRIM).abs() > 0.05);
    assert!(
        stand_in.written.iter().any(|(path, _)| path == AP_ROLL)
            && stand_in.written.iter().any(|(path, _)| path == AP_PITCH)
            && stand_in.written.iter().any(|(path, _)| path == AP_TRIM)
    );

    now += Duration::from_millis(20);
    step_aircraft(&mut stand_in, &mut aircraft, &mut beside, now);
    aircraft.fly(&ServoDemand::default(), now);
    stand_in.take().unwrap();
    assert_eq!(stand_in.get(AP_OVERRIDE), 0.0);
}

#[test]
fn xplane_beside_autopilot_engages_and_releases_servos() {
    let (mut stand_in, mut aircraft, mut beside, mut now) = start_flying();
    // Let the autopilot finish its power-on self-test.
    for _ in 0..500 {
        now += Duration::from_millis(20);
        step_aircraft(&mut stand_in, &mut aircraft, &mut beside, now);
        aircraft.fly(&beside.servo_demand(), now);
    }
    stand_in.take().unwrap();
    assert_eq!(stand_in.get(AP_OVERRIDE), 0.0);

    for act in [
        Act::SelectHeading(90),
        Act::Autopilot(AutopilotKey::Autopilot),
        Act::Autopilot(AutopilotKey::Heading),
    ] {
        beside.take(Hand {
            on: Display::MultiFunction,
            act,
        });
    }
    for _ in 0..50 {
        now += Duration::from_millis(20);
        step_aircraft(&mut stand_in, &mut aircraft, &mut beside, now);
        aircraft.fly(&beside.servo_demand(), now);
    }
    stand_in.take().unwrap();
    assert!(beside.servo_demand().follow.is_some());
    assert_eq!(stand_in.get(AP_OVERRIDE), 1.0);

    beside.take(Hand {
        on: Display::MultiFunction,
        act: Act::Autopilot(AutopilotKey::Autopilot),
    });
    for _ in 0..5 {
        now += Duration::from_millis(20);
        step_aircraft(&mut stand_in, &mut aircraft, &mut beside, now);
        aircraft.fly(&beside.servo_demand(), now);
    }
    stand_in.take().unwrap();
    assert_eq!(beside.servo_demand().follow, None);
    assert_eq!(stand_in.get(AP_OVERRIDE), 0.0);
}

#[test]
fn xplane_autopilot_lets_go_on_autopilot_power_loss() {
    let (mut stand_in, mut aircraft, mut beside, mut now) = start_flying();
    let demand = follow_attitude(15.0, 5.0);
    for _ in 0..20 {
        now += Duration::from_millis(20);
        step_aircraft(&mut stand_in, &mut aircraft, &mut beside, now);
        aircraft.fly(&demand, now);
    }
    stand_in.take().unwrap();
    assert_eq!(stand_in.get(AP_OVERRIDE), 1.0);

    stand_in.set(AP_POWER, 0.0);
    for _ in 0..5 {
        now += Duration::from_millis(20);
        step_aircraft(&mut stand_in, &mut aircraft, &mut beside, now);
        aircraft.fly(&demand, now);
    }
    stand_in.take().unwrap();
    assert_eq!(stand_in.get(AP_OVERRIDE), 0.0);
    assert_eq!(aircraft.servos.last_error, Some(FlyError::NoPower));
}

#[test]
fn xplane_autopilot_lets_go_on_pause_and_drop() {
    let (mut stand_in, mut aircraft, mut beside, mut now) = start_flying();
    let demand = follow_attitude(15.0, 5.0);
    for _ in 0..20 {
        now += Duration::from_millis(20);
        step_aircraft(&mut stand_in, &mut aircraft, &mut beside, now);
        aircraft.fly(&demand, now);
    }
    stand_in.take().unwrap();
    assert_eq!(stand_in.get(AP_OVERRIDE), 1.0);

    stand_in.set("sim/time/paused", 1.0);
    now += Duration::from_millis(20);
    step_aircraft(&mut stand_in, &mut aircraft, &mut beside, now);
    aircraft.fly(&demand, now);
    stand_in.take().unwrap();
    assert_eq!(stand_in.get(AP_OVERRIDE), 0.0);
    assert_eq!(aircraft.servos.last_error, None);

    stand_in.set("sim/time/paused", 0.0);
    for _ in 0..20 {
        now += Duration::from_millis(20);
        step_aircraft(&mut stand_in, &mut aircraft, &mut beside, now);
        aircraft.fly(&demand, now);
    }
    stand_in.take().unwrap();
    assert_eq!(stand_in.get(AP_OVERRIDE), 1.0);
    let dropped = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            drop(aircraft);
            dropped.store(true, Ordering::Release);
        });
        while !dropped.load(Ordering::Acquire) {
            stand_in.take().unwrap();
            std::thread::sleep(Duration::from_millis(10));
        }
    });
    stand_in.take().unwrap();
    assert_eq!(stand_in.get(AP_OVERRIDE), 0.0);
}

#[test]
fn xplane_autopilot_ignores_demand_before_first_step_and_resets_on_new_flight() {
    let mut stand_in = StandIn::start().unwrap();
    let mut aircraft = Aircraft::open(stand_in.address()).unwrap();
    let demand = follow_attitude(15.0, 5.0);
    let mut now = Instant::now();
    aircraft.fly(&demand, now);
    stand_in.take().unwrap();
    assert_eq!(stand_in.get(AP_OVERRIDE), 0.0);

    let mut beside = Beside::new().with_autopilot();
    stand_in.clock_s = 10.0;
    for _ in 0..200 {
        now += Duration::from_millis(20);
        step_aircraft(&mut stand_in, &mut aircraft, &mut beside, now);
        if beside.left().is_some() {
            break;
        }
    }
    for _ in 0..20 {
        now += Duration::from_millis(20);
        step_aircraft(&mut stand_in, &mut aircraft, &mut beside, now);
        aircraft.fly(&demand, now);
    }
    stand_in.take().unwrap();
    assert_eq!(stand_in.get(AP_OVERRIDE), 1.0);
    assert!(aircraft.servos.at.is_some());
    assert!(aircraft.servos.input.is_some());

    stand_in.clock_s = 0.5;
    let mut saw_new = false;
    for _ in 0..20 {
        now += Duration::from_millis(20);
        stand_in.take().unwrap();
        stand_in.fly(0.02);
        stand_in.send().unwrap();
        let heard = aircraft.turn_blocking(now).unwrap();
        beside
            .go_on(|pacer, events| aircraft.turn(&heard, pacer, events))
            .unwrap();
        if heard.is_new_flight {
            saw_new = true;
            break;
        }
    }
    assert!(saw_new);
    assert!(aircraft.servos.at.is_none());
    assert!(aircraft.servos.input.is_none());
    stand_in.take().unwrap();
    assert_eq!(stand_in.get(AP_OVERRIDE), 0.0);
}
