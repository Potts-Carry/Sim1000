// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the host of the sounds is told after a turn.

use avionics_base::readings::{Battery, Engine};
use avionics_base::time::STEP;
use sim1000_avionics::chimes::Chime;

use super::*;

/// What the engine says, which runs, and the standby battery.
struct Runs([Message<Engine>; 1], [Message<Battery>; 1]);

impl Observation for Runs {
    fn readings(&self) -> Readings<'_> {
        Readings {
            engines: &self.0,
            batteries: &self.1,
            ..Readings::NONE
        }
    }
}

/// A turn of so much time, in which the oil has this pressure.
fn turn(beside: &mut Beside<Runs>, passed: Duration, psi: f64) {
    turn_with(beside, passed, psi, 0.0);
}

/// The same, with so many amperes into the standby battery.
fn turn_with(beside: &mut Beside<Runs>, passed: Duration, psi: f64, amperes: f64) {
    let before = beside.last.as_ref();
    let before = before.map_or(Time::START, |Runs([engine], _)| engine.at());
    let turn = |pacer: &mut Pacer, _: &mut Events| {
        let steps = pacer.frame(passed);
        // Without a step it is still what it was.
        let at = steps.clone().last().unwrap_or(before);
        let unit = UnitKind::EngineInterface;
        let engine = Engine {
            speed: Reading::measured(900.0, Range::new(0.0, 3_000.0).unwrap()),
            oil_pressure: Reading::measured(psi, Range::new(0.0, 200.0).unwrap()),
            ..Engine::of(NonZeroU8::MIN)
        };
        let battery = Battery {
            current: Reading::measured(amperes, Range::new(-60.0, 60.0).unwrap()),
            ..Battery::of(NonZeroU8::MIN.saturating_add(1))
        };
        Turn {
            clock_set: None,
            is_new_flight: false,
            steps,
            seen: Some(Runs(
                [Message::measured(at, unit, 1, engine)],
                [Message::measured(at, unit, 1, battery)],
            )),
            changes: Vec::new(),
        }
    };
    beside.go_on(turn).unwrap();
}

/// A turn that is too short for a step is no end of the chime, and neither is one with several steps. While the
/// simulator is paused nothing is heard.
///
/// [2: ANN-355 normal]
#[test]
fn a_chime_goes_on_from_turn_to_turn() {
    let frame = Duration::from_millis(20);
    let mut beside = Beside::new();
    for _ in 0..100 {
        turn(&mut beside, frame, 70.0);
    }
    assert_eq!(beside.sounds(), Sounds::default());
    let rings = |beside: &Beside<Runs>| beside.sounds().chime == Some(Chime::Repeats);
    let begun = (0..1_000).position(|_| {
        turn(&mut beside, frame, 0.0);
        rings(&beside)
    });
    assert!(begun.is_some());
    for passed in [Duration::ZERO, frame * 4, Duration::ZERO] {
        turn(&mut beside, passed, 0.0);
        assert!(rings(&beside), "{passed:?}");
    }
    beside.pause();
    assert_eq!(beside.sounds(), Sounds::default());
    turn(&mut beside, frame, 0.0);
    assert!(rings(&beside));
}

/// What sounds once is told after its turn, and only then, whether that began in the last step or in the first one,
/// for which a turn without a step has seen it.
///
/// [2: ANN-355 normal]
#[test]
fn what_sounds_once_is_told_after_its_turn_and_no_other() {
    for is_first in [false, true] {
        let mut beside = Beside::new();
        for _ in 0..200 {
            turn(&mut beside, STEP * 4, 70.0);
        }
        if is_first {
            turn_with(&mut beside, Duration::ZERO, 70.0, -20.0);
            assert_eq!(beside.sounds(), Sounds::default());
        }
        let mut told = Vec::new();
        for number in 0..50 {
            turn_with(&mut beside, STEP * 4, 70.0, -20.0);
            told.extend((beside.sounds().chime == Some(Chime::Once)).then_some(number));
            // The next one has no step.
            turn_with(&mut beside, Duration::ZERO, 70.0, -20.0);
            assert_eq!(beside.sounds(), Sounds::default());
        }
        assert_eq!(told, [0], "{is_first}");
    }
}
