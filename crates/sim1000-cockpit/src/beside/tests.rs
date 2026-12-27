// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
mod transponder;

use std::num::NonZeroU8;
use std::time::Duration;

use avionics_base::readings::{AltimeterSetting, Heading, State};
use sim1000_avionics::unit::Act;

use super::*;

mod held;
mod new_flight;

/// One heading, measured at one moment.
struct Seen([Message<Heading>; 1]);

impl Observation for Seen {
    fn readings(&self) -> Readings<'_> {
        Readings {
            heading: &self.0,
            ..Readings::NONE
        }
    }
}

const FRAME: u64 = 16_667;

/// The nose points to 90 degrees at this moment of the deck.
fn seen(at: Time) -> Seen {
    let heading = Heading {
        magnetic: Reading::measured(90.0, Range::new(0.0, 360.0).unwrap()),
        ..Heading::default()
    };
    Seen([Message::measured(at, UnitKind::Attitude, 1, heading)])
}

/// The clock of the simulator is set to `micros`, where the sensors say something.
fn set(beside: &mut Beside<Seen>, micros: u64) {
    let turn = |pacer: &mut Pacer, events: &mut Events| Turn {
        clock_set: Some(pacer.set_clock(micros, events)),
        steps: pacer.frame(Duration::ZERO),
        seen: pacer.time_of(micros).map(seen),
    };
    beside.go_on(turn).unwrap();
}

/// The clock goes on to `micros`, `micros_on` after the turn before, where the sensors say something.
fn hear(beside: &mut Beside<Seen>, micros: u64, micros_on: u64) {
    let turn = |pacer: &mut Pacer, _: &mut Events| Turn {
        clock_set: None,
        steps: pacer.frame(Duration::from_micros(micros_on)),
        seen: pacer.time_of(micros).map(seen),
    };
    beside.go_on(turn).unwrap();
}

/// So much time passes without a word of the sensors.
fn miss(beside: &mut Beside<Seen>, passed: Duration) {
    let turn = |pacer: &mut Pacer, _: &mut Events| Turn {
        clock_set: None,
        steps: pacer.frame(passed),
        seen: None,
    };
    beside.go_on(turn).unwrap();
}

/// A deck that has followed a simulator for a second, and what its clock shows.
fn flying() -> (Beside<Seen>, u64) {
    let mut beside = Beside::new();
    let mut micros = 40_000_000;
    set(&mut beside, micros);
    for _ in 0..60 {
        micros += FRAME;
        hear(&mut beside, micros, FRAME);
    }
    (beside, micros)
}

fn steps(beside: &Beside<Seen>) -> u64 {
    beside.left().unwrap().steps
}

fn heading(beside: &Beside<Seen>) -> State {
    beside.left().unwrap().unit.shown().heading.state()
}

fn first_label(beside: &Beside<Seen>) -> &'static str {
    let [first, ..] = beside.left().unwrap().unit.shown().softkeys;
    first.unwrap().label
}

fn hundredths(beside: &Beside<Seen>) -> u16 {
    match beside.left().unwrap().unit.shown().altimeter {
        AltimeterSetting::InchesOfMercury { hundredths } => hundredths,
        other => panic!("{other:?}"),
    }
}

fn softkey(slot: u8) -> Hand {
    Hand {
        on: Display::Flight,
        act: Act::Softkey(slot),
    }
}

#[test]
fn the_deck_is_dark_until_the_sensors_are_heard_and_then_steps_by_the_clock() {
    let mut beside = Beside::<Seen>::new();
    miss(&mut beside, Duration::from_millis(100));
    assert_eq!(beside.left(), None);
    // Fifty steps in a second, however many frames there were.
    let (beside, _) = flying();
    assert_eq!(steps(&beside), 50);
    assert_eq!(heading(&beside), State::Valid);
}

#[test]
fn a_hand_counts_once_and_waits_for_a_step() {
    let (mut beside, micros) = flying();
    beside.take(softkey(2));
    // Too short for a step.
    hear(&mut beside, micros + 1_000, 1_000);
    assert_eq!(first_label(&beside), "CAS");
    hear(&mut beside, micros + 100_000, 99_000);
    assert_eq!(first_label(&beside), "Layout");
    // Several steps at once, and more after them, turn the setting by one click.
    let before = hundredths(&beside);
    beside.take(Hand {
        on: Display::Flight,
        act: Act::AltimeterSetting(1),
    });
    for later in [200_000, 300_000] {
        hear(&mut beside, micros + later, 100_000);
    }
    assert_eq!(hundredths(&beside), before + 1);
}

#[test]
fn what_the_sensors_said_last_grows_old_when_they_are_silent() {
    let (mut beside, micros) = flying();
    let before = steps(&beside);
    // No time passes, as while the simulator loads.
    miss(&mut beside, Duration::ZERO);
    assert_eq!((steps(&beside), heading(&beside)), (before, State::Valid));
    for _ in 0..200 {
        miss(&mut beside, Duration::from_millis(20));
    }
    assert_eq!(steps(&beside), before + 200);
    assert!(matches!(heading(&beside), State::Failed(_)));
    // It comes back, with its clock where it had stopped.
    set(&mut beside, micros);
    hear(&mut beside, micros + 20_000, 20_000);
    assert_eq!(heading(&beside), State::Valid);
}

#[test]
fn a_new_flight_begins_with_a_clock_that_goes_back() {
    let (mut beside, micros) = flying();
    beside.take(softkey(2));
    hear(&mut beside, micros + 20_000, 20_000);
    let before = steps(&beside);
    set(&mut beside, 0);
    for micros in [20_000, 40_000] {
        hear(&mut beside, micros, 20_000);
    }
    assert_eq!(steps(&beside), before + 2);
    assert_eq!(heading(&beside), State::Valid);
    // The displays kept their power, so they know what they knew.
    assert_eq!(first_label(&beside), "Layout");
}

/// What was measured before the clock was set is of another flight.
#[test]
fn a_clock_that_is_set_forgets_what_the_sensors_said() {
    let (mut beside, _) = flying();
    let before = steps(&beside);
    let turn = |pacer: &mut Pacer, events: &mut Events| Turn {
        clock_set: Some(pacer.set_clock(0, events)),
        steps: pacer.frame(Duration::ZERO),
        seen: None,
    };
    beside.go_on(turn).unwrap();
    miss(&mut beside, Duration::from_millis(20));
    // The aircraft is still there, so the deck goes on without a word of the sensors.
    assert_eq!(steps(&beside), before + 1);
    assert_eq!(heading(&beside), State::NoData);
    hear(&mut beside, 20_000, 20_000);
    assert_eq!(heading(&beside), State::Valid);
}

#[test]
fn what_is_done_before_there_is_an_aircraft_is_lost() {
    let mut beside = Beside::new();
    beside.take(softkey(2));
    miss(&mut beside, Duration::from_millis(100));
    beside.take(softkey(2));
    set(&mut beside, 0);
    hear(&mut beside, 20_000, 20_000);
    assert_eq!(first_label(&beside), "CAS");
}

#[test]
fn only_so_many_hands_count_in_one_step() {
    let (mut beside, micros) = flying();
    let before = hundredths(&beside);
    for _ in 0..1_000 {
        beside.take(Hand {
            on: Display::Flight,
            act: Act::AltimeterSetting(1),
        });
    }
    hear(&mut beside, micros + 20_000, 20_000);
    assert_eq!(hundredths(&beside), before + 64);
}

#[test]
fn a_pause_ends_with_the_next_step() {
    let (mut beside, micros) = flying();
    beside.pause();
    assert!(beside.is_paused());
    miss(&mut beside, Duration::ZERO);
    assert!(beside.is_paused());
    hear(&mut beside, micros + 40_000, 40_000);
    assert!(!beside.is_paused());
}

#[test]
fn the_cockpit_says_whether_the_display_has_power() {
    let (mut beside, mut micros) = flying();
    let mut told = |power| {
        beside.supply(Display::Flight, power);
        micros += 20_000;
        hear(&mut beside, micros, 20_000);
        beside.left().is_some()
    };
    for off in [
        Power::Switched(false),
        Power::Volts(0.0),
        Power::Share(0.0),
        Power::Share(0.3),
    ] {
        assert!(!told(off), "{off:?}");
    }
    for on in [
        Power::Unknown,
        Power::Switched(true),
        Power::Volts(24.0),
        Power::Share(1.0),
        // The device is not fitted, as X-Plane says it: that is no voltage.
        Power::Share(-1.0),
        Power::Volts(f32::NAN),
    ] {
        assert!(told(on), "{on:?}");
    }
}

#[test]
fn each_display_goes_by_its_own_supply() {
    let (mut beside, mut micros) = flying();
    let mut told = |which, power| {
        beside.supply(which, power);
        micros += 20_000;
        hear(&mut beside, micros, 20_000);
        (beside.left().is_some(), beside.right().is_some())
    };
    let (off, on) = (Power::Switched(false), Power::Switched(true));
    assert_eq!(told(Display::MultiFunction, off), (true, false));
    assert_eq!(told(Display::Flight, off), (false, false));
    assert_eq!(told(Display::MultiFunction, on), (false, true));
}

/// Sensors that take the left display to have no power.
struct Unpowered([Message<readings::Display>; 1]);

impl Observation for Unpowered {
    fn readings(&self) -> Readings<'_> {
        Readings {
            displays: &self.0,
            ..Readings::NONE
        }
    }
}

#[test]
fn the_cockpit_counts_more_than_the_sensors() {
    let mut beside = Beside::new();
    let mut is_lit = |power| {
        beside.supply(Display::Flight, power);
        let turn = |pacer: &mut Pacer, _: &mut Events| {
            let steps = pacer.frame(avionics_base::time::STEP);
            let at = steps.clone().last().unwrap();
            let seen = supplied(Display::Flight, Power::Switched(false), at);
            Turn {
                clock_set: None,
                steps,
                seen: seen.map(|seen| Unpowered([seen])),
            }
        };
        beside.go_on(turn).unwrap();
        beside.left().is_some()
    };
    assert!(!is_lit(Power::Unknown));
    assert!(is_lit(Power::Switched(true)));
}

/// An engine that turns, measured at one moment.
struct Turning([Message<readings::Engine>; 1]);

impl Observation for Turning {
    fn readings(&self) -> Readings<'_> {
        Readings {
            engines: &self.0,
            ..Readings::NONE
        }
    }
}

/// Of the steps in one turn only the last one is as late as what the sensors say now. The others go by
/// what was said before, and not by something that they take to be ahead of the clock.
///
/// [2: EIS-023 normal]
#[test]
fn every_step_of_a_long_turn_knows_what_the_sensors_say() {
    let engine = readings::Engine {
        speed: Reading::measured(2_200.0, Range::new(0.0, 5_000.0).unwrap()),
        ..readings::Engine::of(NonZeroU8::MIN)
    };
    const HOUR: Duration = Duration::from_secs(3_600);
    let mut beside = Beside::with_engine(HOUR);
    for frame in 0..=10 {
        let turn = |pacer: &mut Pacer, events: &mut Events| {
            let clock_set = (frame == 0).then(|| pacer.set_clock(0, events));
            let on = if frame == 0 { 0 } else { 100 };
            let steps = pacer.frame(Duration::from_millis(on));
            let at = pacer.time_of(frame * 100_000);
            Turn {
                clock_set,
                steps,
                seen: at.map(|at| {
                    let kind = UnitKind::EngineInterface;
                    Turning([Message::measured(at, kind, 1, engine)])
                }),
            }
        };
        beside.go_on(turn).unwrap();
    }
    let engine = beside.right().unwrap().unit.shown().engine;
    // The first step has none before it.
    let since = Duration::from_millis(980);
    assert_eq!(engine.in_service, HOUR + since);
    assert_eq!(beside.engine_in_service(), HOUR + since);
}

/// What a radio to talk with has, and nothing else.
struct Tuned([Message<readings::Radio>; 1]);

impl Observation for Tuned {
    fn readings(&self) -> Readings<'_> {
        Readings {
            radios: &self.0,
            ..Readings::NONE
        }
    }
}

/// A deck beside a simulator whose radio always says the same, and how far its clock is.
struct Talking(Beside<Tuned>, u64);

impl Talking {
    fn new() -> Self {
        let mut talking = Self(Beside::new(), 0);
        talking.go_on(Some(0));
        talking.go_on(None);
        talking
    }

    /// Goes on by one step, or sets the clock.
    fn go_on(&mut self, set: Option<u64>) {
        self.frame(set, 20);
    }

    /// Goes on by a frame of so many milliseconds, or sets the clock.
    fn frame(&mut self, set: Option<u64>, millis: u64) {
        self.1 = set.unwrap_or(self.1 + millis * 1_000);
        let micros = self.1;
        let turn = |pacer: &mut Pacer, events: &mut Events| {
            let clock_set = set.map(|micros| pacer.set_clock(micros, events));
            let on = if set.is_none() { millis } else { 0 };
            let is = |khz| Reading::measured(khz, Range::new(118_000.0, 137_000.0).unwrap());
            let radio = readings::Radio {
                active: is(118_000.0),
                standby: is(121_800.0),
            };
            let seen = pacer.time_of(micros);
            Turn {
                clock_set,
                steps: pacer.frame(Duration::from_millis(on)),
                seen: seen.map(|at| Tuned([Message::measured(at, UnitKind::Com, 1, radio)])),
            }
        };
        self.0.go_on(turn).unwrap();
    }

    fn work(&mut self, does: tuning::Hand) {
        let on = Display::Flight;
        let act = Act::Radios(does);
        self.0.take(Hand { on, act });
    }

    /// How often a radio is asked for something in the next four seconds.
    fn asks(&mut self) -> usize {
        let turns = (0..200).map(|_| {
            self.go_on(None);
            self.0.asks().len()
        });
        turns.sum()
    }
}

const UP: tuning::Hand = tuning::Hand::Large(tuning::Kind::Com, 1);
const PRESS: tuning::Hand = tuning::Hand::Press(tuning::Kind::Com);
const RELEASE: tuning::Hand = tuning::Hand::Release(tuning::Kind::Com);

#[test]
fn what_the_deck_asks_of_a_radio_is_told_in_one_turn() {
    let mut talking = Talking::new();
    assert_eq!(talking.asks(), 0);
    talking.work(UP);
    assert_eq!(talking.asks(), 1);
    // A turn too short for a step has nothing to tell, also when the one before it had.
    talking.work(UP);
    talking.go_on(None);
    assert_eq!(talking.0.asks().len(), 1);
    let turn = |pacer: &mut Pacer, _: &mut Events| Turn {
        clock_set: None,
        steps: pacer.frame(Duration::ZERO),
        seen: None,
    };
    talking.0.go_on(turn).unwrap();
    assert_eq!(talking.0.asks(), []);
}

/// Where a simulator draws few pictures there are several steps in a turn, and a click counts as well.
#[test]
fn a_click_counts_however_long_a_frame_is() {
    for millis in [10, 20, 40, 100, 250] {
        let mut talking = Talking::new();
        talking.work(UP);
        let asked = (0..4).map(|_| {
            talking.frame(None, millis);
            talking.0.asks().len()
        });
        assert_eq!(asked.sum::<usize>(), 1, "{millis}");
    }
}

#[test]
fn a_hand_on_a_radio_does_not_reach_into_another_flight() {
    let mut talking = Talking::new();
    talking.work(UP);
    talking.work(PRESS);
    talking.go_on(Some(0));
    assert_eq!(talking.asks(), 0);
}

#[test]
fn a_cockpit_that_ends_lets_its_keys_go() {
    let mut talking = Talking::new();
    talking.work(PRESS);
    assert_eq!(talking.asks(), 1, "it is held");
    talking.work(PRESS);
    talking.0.leave();
    assert_eq!(talking.asks(), 0);
}

/// However much there was to do in one step, a key is not held for ever.
#[test]
fn there_is_room_left_for_the_release_of_a_key() {
    let mut talking = Talking::new();
    for _ in 0..64 {
        talking.work(PRESS);
    }
    talking.work(RELEASE);
    talking.go_on(None);
    let [asked] = talking.0.asks() else {
        panic!("{:?}", talking.0.asks());
    };
    assert!(asked.standby.is_some(), "a transfer and no emergency");
    assert_eq!(talking.asks(), 0);
}


fn on_stack(work: impl FnOnce() + Send + 'static) {
    let kb: usize = std::env::var("STACK_KB").map_or(8192, |kb| kb.parse().unwrap());
    let thread = std::thread::Builder::new().stack_size(kb * 1024);
    thread.spawn(work).unwrap().join().unwrap();
}

#[test]
fn look_beside_made() {
    on_stack(|| drop(std::hint::black_box(Beside::<Seen>::new())));
}

#[test]
fn look_beside_made_with_waypoints() {
    let points = Box::<sim1000_avionics::user_points::UserPoints>::default();
    on_stack(move || {
        let beside = Beside::<Seen>::new().with_user_points((*points).clone());
        drop(std::hint::black_box(beside));
    });
}
