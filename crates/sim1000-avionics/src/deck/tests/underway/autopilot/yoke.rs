// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The buttons on the yoke, and what the deck does when the autopilot goes around.

use avionics_afcs::shown::Disconnected;

use super::*;
use crate::deck::tests::underway::procedure_loading::on_the_line;

impl Aboard {
    /// Flown by the autopilot along the plan.
    fn flown() -> Self {
        let mut aboard = Self::new();
        aboard.presses(AutopilotKey::Navigation);
        aboard.presses(AutopilotKey::Autopilot);
        assert!(aboard.autopilot().is_engaged);
        aboard
    }

    fn told(&self) -> Option<Disconnected> {
        self.autopilot().disconnected
    }
}

/// [2: AFC-006] [2: AFC-007] [2: AFC-030] [2: AFC-036] [2: AFC-010] [2: AFC-201] [2: AFC-202] [2: AFC-248]
/// [2: AFC-249] [2: AFC-250]
#[test]
fn a_short_press_disconnects_and_a_second_one_ends_the_alert() {
    for first in [DISCONNECT, ARM] {
        for (second, sign_stays) in [(DISCONNECT, false), (ARM, true)] {
            let mut aboard = Aboard::flown();
            aboard.taps(first);
            assert!(!aboard.autopilot().is_engaged, "{first:?}");
            let told = aboard.told().unwrap();
            assert!(!told.by_itself && told.flashes && told.sounds);
            aboard.goes_on(Duration::from_millis(500));
            aboard.taps(second);
            let told = aboard.told();
            assert_eq!(told.is_some_and(|told| told.flashes), sign_stays);
            assert!(told.is_none_or(|told| !told.sounds), "{second:?}");
        }
    }
}

/// [2: AFC-012] [2: AFC-259]
#[test]
fn a_button_that_stays_held_is_one_press_and_keeps_the_servos_without_power() {
    let mut aboard = Aboard::flown();
    aboard.held = DISCONNECT;
    aboard.goes_on(Duration::from_millis(200));
    assert!(aboard.told().unwrap().sounds);
    let power = |aboard: &Aboard| aboard.crew.flight.deck.servo_demand().unwrap().power;
    assert!(!power(&aboard));
    aboard.presses(AutopilotKey::Autopilot);
    assert!(!aboard.autopilot().is_engaged);
    aboard.held = Held::default();
    aboard.works(&[]);
    assert!(power(&aboard));
    assert!(aboard.told().unwrap().sounds, "to let go is no press");
}

/// The button goes around in the air, and the plan goes on to its missed approach.
///
/// [2: AFC-009] [2: AFC-033] [2: AFC-034 normal] [2: AFC-050] [2: AFC-301] [2: AFC-339]
#[test]
fn the_button_to_go_around_brings_the_missed_approach() {
    let mut aboard = Aboard::of(on_the_line("RNAV 18"));
    aboard.goes_on(TESTED);
    aboard.presses(AutopilotKey::Autopilot);
    let plan = &aboard.crew.flight.deck.counted.plan;
    assert!(!plan.navigation().goes_missed());
    aboard.taps(GO_AROUND);
    let goes = (Lateral::GoAround, Vertical::GoAround);
    assert_eq!(aboard.modes(), Some(goes));
    assert!(aboard.autopilot().is_engaged);
    // The way leads over the end of the approach and does not stop there.
    let goes_missed = |aboard: &Aboard| {
        let plan = &aboard.crew.flight.deck.counted.plan;
        plan.navigation().goes_missed()
    };
    assert!(goes_missed(&aboard));
    // What is flown then along that is for the crew to choose.
    aboard.presses(AutopilotKey::Navigation);
    assert_eq!(aboard.modes().unwrap().0, Lateral::Gps);
}

#[test]
fn a_plan_without_an_approach_goes_on_as_it_was() {
    let mut aboard = Aboard::flown();
    aboard.taps(GO_AROUND);
    assert_eq!(aboard.modes().unwrap().1, Vertical::GoAround);
    assert_eq!(aboard.crew.flight.goal(), "ONE");
}
