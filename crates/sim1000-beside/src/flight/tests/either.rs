// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The loop beside a simulator that is not X-Plane.

use std::fmt::Display as Say;

use avionics_afcs::demand::ServoDemand;
use avionics_base::readings::{Heading, Message, Range, Reading, Readings, State, UnitKind};
use avionics_base::step::{Events, Pacer};
use avionics_base::time::Time;
use avionics_base::transponder::Squawk;
use avionics_base::tuning::{Listen, Tune};
use sim1000_cockpit::{Observation, Turn};

use super::*;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Does {
    Nothing,
    Flies,
    Waits,
}

/// The nose points to the east.
struct Seen([Message<Heading>; 1]);

impl Observation for Seen {
    fn readings(&self) -> Readings<'_> {
        Readings {
            heading: &self.0,
            ..Readings::NONE
        }
    }
}

fn seen(at: Time) -> Seen {
    let heading = Heading {
        magnetic: Reading::measured(90.0, Range::new(0.0, 360.0).unwrap()),
        ..Heading::default()
    };
    Seen([Message::measured(at, UnitKind::Attitude, 1, heading)])
}

/// Does all of this, one a turn, and closes the pane with the last.
struct Script<'a>(Vec<Does>, &'a Pane);

impl Simulator for Script<'_> {
    const NAME: &'static str = "a script";
    const SILENT: Does = Does::Nothing;
    const HAS_SERVOS: bool = false;
    type Simulation = Does;
    type Heard = Does;
    type Seen = Seen;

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

    fn turn(&mut self, heard: &Does, pacer: &mut Pacer, _: &mut Events) -> Turn<Seen> {
        let passed = if *heard == Does::Waits { 0 } else { 20 };
        let steps = pacer.frame(Duration::from_millis(passed));
        let now = steps.clone().last();
        Turn {
            steps,
            clock_set: None,
            is_new_flight: false,
            seen: now.filter(|_| *heard == Does::Flies).map(seen),
            changes: Vec::new(),
        }
    }

    fn tune(&mut self, _: &Tune, _: Instant) -> Result<(), impl Say> {
        Err("it has no radio")
    }

    fn listen(&mut self, _: &Listen, _: Instant) -> Result<(), impl Say> {
        Err("it has no radio")
    }

    fn fly(&mut self, _: &ServoDemand, _: Instant) {}

    fn squawk(&mut self, _: &Squawk, _: Instant) -> Result<(), impl Say> {
        Err("it has no transponder")
    }
}

/// Whether the deck is paused after the simulator did all of this, and what it knows of where the nose
/// points.
fn after(does: &[Does]) -> (bool, Option<State>) {
    let pane = Pane::new(&[]);
    let nobody = ([127, 0, 0, 1], 0).into();
    let mut serving = Serving::new(nobody, [Black, Black], || {}).unwrap();
    let mut kept = Kept {
        hours: EngineHours::read_blocking(None).unwrap(),
        setup: KeptSetup::read_blocking(None),
        waypoints: UserWaypoints::read_blocking(None).unwrap(),
        plans: KeptPlans::default(),
    };
    let script = Script(does.to_vec(), &pane);
    let out = cabin(&pane, Speaker::default());
    go_on_blocking(
        script,
        &mut serving,
        &mut kept,
        out,
        &mut FlightData::default(),
        Pace::new(PICTURE),
        None,
    )
    .unwrap();
    let beside = serving.beside();
    let heading = beside.left().map(|left| left.unit.shown().heading.state());
    (beside.is_paused(), heading)
}

fn is_paused_after(does: &[Does]) -> bool {
    after(does).0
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

/// Time goes on while nobody hears the simulator, and the displays light again with it. What the sensors said
/// before is not shown as if it were so still.
///
/// [2: SYS-082 failure]
#[test]
fn a_simulator_that_falls_silent_takes_its_values_along() {
    use Does::{Flies, Nothing, Waits};
    assert_eq!(after(&[Nothing]).1, None);
    assert_eq!(after(&[Flies, Flies]).1, Some(State::Valid));
    assert_eq!(after(&[Flies, Waits]).1, Some(State::Valid));
    assert_eq!(after(&[Flies, Flies, Nothing]).1, Some(State::NoData));
    assert_eq!(after(&[Flies, Nothing, Flies]).1, Some(State::Valid));
}
