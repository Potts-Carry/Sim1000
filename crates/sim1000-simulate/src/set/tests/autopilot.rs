// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The autopilot of a set, from the keyboard and the yoke of the simulator to its servos.

use avionics_simulate::OnYoke;
use sim_avionics_bay::{
    AxisDemand, PanelControl, ServoDemand, ServoReport, ServoState, TrimSwitch,
};
use sim_core::{SimInstant, SourceValidity, StampedReading, TICKS_PER_SECOND};

use super::*;
use crate::sensed::step_with_servos;

/// The air at sea level, and 110 knots.
const CRUISES: AirData = AirData {
    impact_pa: Some(1_976.0),
    ..AIR
};

const READY: ServoState = ServoState {
    ready: true,
    failed: false,
    effort: None,
};

/// How the buttons of the yoke are held, in the order in which the deck names them to the simulator.
const DISCONNECT: [f64; 4] = [1.0, 0.0, 0.0, 0.0];
const TRIM_UP: [f64; 4] = [0.0, 1.0, 0.0, 0.0];
const LET_GO: [f64; 4] = [0.0; 4];

struct Flown {
    set: Set,
    asked: ServoDemand,
    /// Whether the nose, the wings and the airspeed are measured.
    is_measured: bool,
}

impl Flown {
    /// With power for so many steps, none of which asks for anything.
    fn for_steps(count: u32) -> Self {
        let told: Vec<_> = OnYoke::controls()
            .iter()
            .map(PanelControl::signal)
            .collect();
        let set = Set::switched_on(Rc::default()).with_controls(&told);
        let mut flown = Self {
            set,
            asked: ServoDemand::default(),
            is_measured: true,
        };
        for _ in 0..count {
            flown.step(LET_GO);
            assert_eq!(flown.asked, ServoDemand::default());
        }
        flown
    }

    fn step(&mut self, held: [f64; 4]) {
        let millis = self.set.now.after(STEP).micros() / 1_000;
        let ticks = u128::from(TICKS_PER_SECOND) / 1_000 * u128::from(millis);
        let now = SimInstant::from_ticks_u128(ticks);
        let lies = StampedReading::new(LIES, now, SourceValidity::Valid);
        let air = StampedReading::new(CRUISES, now, SourceValidity::Valid);
        let units = self.is_measured.then_some((lies, air)).unzip();
        let servos = ServoReport {
            roll: Some(READY),
            pitch: Some(READY),
            yaw: None,
            trim: Some(READY),
        };
        self.asked = step_with_servos(&mut self.set, now, units, servos, &held.map(Some));
    }

    fn assert_flies(&self) {
        for axis in [self.asked.roll, self.asked.pitch] {
            let AxisDemand {
                attitude_deg,
                share,
            } = axis.unwrap();
            assert_eq!(share, 1.0);
            assert!(attitude_deg.abs() < 10.0, "{attitude_deg}");
        }
        assert!(self.asked.auto_trim);
        assert!(!self.asked.yaw_damper, "none is fitted");
    }
}

/// The test of the servos takes eight seconds, and a step before it.
const TESTED: u32 = 402;

#[test]
fn the_key_of_the_keyboard_engages_the_autopilot_and_ends_it() {
    let mut flown = Flown::for_steps(TESTED);
    flown.set.press(PanelKey::Autopilot);
    flown.step(LET_GO);
    flown.assert_flies();
    let mut copy = flown.set.clone();
    flown.step(LET_GO);
    flown.assert_flies();
    assert!(copy.take_autopilot(), "a copy goes on with it");
    flown.set.press(PanelKey::Autopilot);
    flown.step(LET_GO);
    assert_eq!(flown.asked, ServoDemand::default());
}

/// The servos have no power for as long as the button is held.
#[test]
fn the_buttons_on_the_yoke_disconnect_and_trim() {
    let mut flown = Flown::for_steps(TESTED);
    assert!(flown.set.take_autopilot());
    flown.step(LET_GO);
    flown.assert_flies();
    flown.step(DISCONNECT);
    assert!(flown.asked.yoke.disconnect);
    assert_eq!((flown.asked.roll, flown.asked.pitch), (None, None));
    flown.step(LET_GO);
    assert_eq!(flown.asked, ServoDemand::default());
    flown.step(TRIM_UP);
    assert_eq!(flown.asked.yoke.trim, TrimSwitch::NoseUp);
    flown.step(LET_GO);
    assert_eq!(flown.asked.yoke.trim, TrimSwitch::Released);
}

/// Another autopilot of the simulator lets go. This one says at once whether it goes on, and says it of what it does.
#[test]
fn it_goes_on_for_another_one_only_where_it_can() {
    let mut fresh = Flown::for_steps(10);
    assert!(!fresh.set.take_autopilot(), "the test of the servos runs");
    let mut blind = Flown::for_steps(TESTED);
    blind.is_measured = false;
    for _ in 0..200 {
        blind.step(LET_GO);
    }
    assert!(!blind.set.take_autopilot(), "nothing tells how it lies");
    blind.step(LET_GO);
    assert_eq!(blind.asked, ServoDemand::default());
    let mut flown = Flown::for_steps(TESTED);
    for _ in 0..2 {
        assert!(flown.set.take_autopilot(), "asked again it stays engaged");
        flown.step(LET_GO);
        flown.assert_flies();
    }
}

/// After a step that was refused nobody knows what the servos do.
#[test]
fn a_step_that_does_not_follow_leaves_the_controls_to_the_pilot() {
    let mut flown = Flown::for_steps(TESTED);
    assert!(flown.set.take_autopilot());
    flown.step(LET_GO);
    flown.assert_flies();
    flown.set.now = Time::from_micros(flown.set.now.micros() - 20_000);
    flown.set.shared.last.set(flown.set.now);
    flown.step(LET_GO);
    assert_eq!(flown.asked, ServoDemand::default());
}
