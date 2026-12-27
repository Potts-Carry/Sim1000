// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The loop beside a simulator that is not X-Plane.

use std::fmt::Display as Say;

use avionics_base::readings::Readings;
use avionics_base::step::{Events, Pacer};
use avionics_base::transponder::Squawk;
use avionics_base::tuning::Tune;
use sim1000_cockpit::{Observation, Turn};

use super::*;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Does {
    Nothing,
    Flies,
    /// It flies, and a hand in its cockpit selects a heading.
    Turns,
    Waits,
}

/// Its sensors say nothing.
struct Quiet;

impl Observation for Quiet {
    fn readings(&self) -> Readings<'_> {
        Readings::NONE
    }
}

/// Does all of this, one a turn, and closes the pane with the last.
struct Script<'a>(Vec<Does>, &'a Pane);

impl Simulator for Script<'_> {
    const NAME: &'static str = "a script";
    const SILENT: Does = Does::Nothing;
    type Simulation = Does;
    type Heard = Does;
    type Seen = Quiet;

    fn turn_blocking(&mut self, _: Instant) -> Result<Does, FlightError> {
        let does = self.0.remove(0);
        if self.0.is_empty() {
            self.1.close();
        }
        Ok(does)
    }

    fn simulation(heard: &Does) -> Does {
        *heard
    }

    fn is_paused(simulation: Does) -> bool {
        simulation == Does::Waits
    }

    fn hands(heard: &Does) -> Vec<Hand> {
        let act = Act::SelectHeading(217);
        let on = Display::Flight;
        let turns = *heard == Does::Turns;
        turns.then_some(Hand { on, act }).into_iter().collect()
    }

    fn turn(&mut self, heard: &Does, pacer: &mut Pacer, _: &mut Events) -> Turn<Quiet> {
        let flies = matches!(heard, Does::Flies | Does::Turns);
        let passed = if flies { 20 } else { 0 };
        Turn {
            steps: pacer.frame(Duration::from_millis(passed)),
            clock_set: None,
            seen: flies.then_some(Quiet),
        }
    }

    fn tune(&mut self, _: &Tune, _: Instant) -> Result<(), impl Say> {
        Err("it has no radio")
    }

    fn squawk(&mut self, _: &Squawk, _: Instant) -> Result<(), impl Say> {
        Err("it has no transponder")
    }
}

/// The deck after the simulator did all of this.
fn after(does: &[Does]) -> Serving<Quiet, Black> {
    let pane = Pane::new(&[]);
    let nobody = ([127, 0, 0, 1], 0).into();
    let mut serving = Serving::new(nobody, [Black, Black], || {}).unwrap();
    let mut kept = Kept {
        hours: EngineHours::read_blocking(None).unwrap(),
        waypoints: UserWaypoints::read_blocking(None).unwrap(),
    };
    let script = Script(does.to_vec(), &pane);
    go_on_blocking(script, &mut serving, &mut kept, &pane, Pace::new(PICTURE)).unwrap();
    serving
}

fn is_paused_after(does: &[Does]) -> bool {
    after(does).beside().is_paused()
}

/// What the crew does in the cockpit of the simulator is for the step that comes with it.
#[test]
fn a_hand_in_the_cockpit_of_the_simulator_reaches_the_deck() {
    use Does::{Flies, Turns};
    let heading = |does: &[Does]| {
        let mut serving = after(does);
        serving
            .beside()
            .left()
            .unwrap()
            .unit
            .shown()
            .selected_heading
    };
    assert_eq!(heading(&[Flies, Flies]), 360);
    assert_eq!(heading(&[Flies, Turns]), 217);
}

/// The cockpit is told so, or it would take a picture that stands still for a failure.
#[test]
fn the_deck_is_paused_for_as_long_as_the_simulator_is() {
    use Does::{Flies, Nothing, Waits};
    assert!(!is_paused_after(&[Nothing, Flies]));
    assert!(is_paused_after(&[Flies, Waits]));
    assert!(is_paused_after(&[Flies, Waits, Waits]));
    assert!(!is_paused_after(&[Flies, Waits, Flies, Flies]));
}
