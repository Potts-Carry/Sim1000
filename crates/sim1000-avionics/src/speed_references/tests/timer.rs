// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The timer in the window.

use avionics_base::step::Clock;
use avionics_systems::timers::Counts;
use core::time::Duration;

use super::*;
use crate::messages::Came;
use crate::utility::{Button, Entry, Words};

/// The display with the timer, and a clock that moves both.
struct Tried {
    unit: FlightUnit,
    counted: Counted,
    clock: Clock,
    now: Time,
}

impl Tried {
    /// With the window open and the cursor on the time.
    fn new() -> Self {
        let mut tried = Self {
            unit: FlightUnit::new(Time::START),
            counted: Counted::default(),
            clock: Clock::default(),
            now: Time::START,
        };
        tried.after(0);
        tried.does(&[PRESS, Act::LargeFms(-9)]);
        tried
    }

    /// So many seconds later.
    fn after(&mut self, seconds: u64) {
        self.now = self.now.after(Duration::from_secs(seconds));
        let tick = self.clock.tick(self.now).unwrap();
        self.counted.utility.step(&tick, &Readings::NONE, true);
        self.at_once(None);
    }

    /// What this act does, with no time going by.
    fn at_once(&mut self, act: Option<Act>) {
        self.unit
            .step(self.now, &Readings::NONE, &mut self.counted, act)
            .unwrap();
    }

    fn does(&mut self, acts: &[Act]) {
        for act in acts {
            self.at_once(Some(*act));
        }
    }

    fn window(&self) -> (Field, Option<Entry>) {
        let window = self.unit.shown().references().unwrap();
        (window.field, window.entry)
    }

    fn timer(&self) -> (u64, Counts, Button) {
        let timer = self.unit.shown().clocks.timer;
        (timer.time.as_secs(), timer.counts, timer.button)
    }
}

/// [2: PFD-165 normal]
#[test]
fn the_steps_of_the_guide_set_start_stop_and_reset_the_timer() {
    let mut tried = Tried::new();
    assert_eq!(tried.window(), (Field::Time, None));
    // Ten seconds: the fifth of the figures.
    tried.does(&[Act::SmallFms(0), Act::LargeFms(4), Act::SmallFms(1)]);
    let ten = Some(Entry::Time([0, 0, 0, 0, 1, 0], 4));
    assert_eq!(tried.window(), (Field::Time, ten));
    assert_eq!(tried.timer(), (0, Counts::Up, Button::Start));
    tried.does(&[Act::Enter]);
    assert_eq!(tried.window(), (Field::Counts, None));
    assert_eq!(tried.timer(), (10, Counts::Up, Button::Start));
    tried.does(&[Act::SmallFms(1), Act::Enter]);
    assert_eq!(tried.window(), (Field::Button, None));
    assert_eq!(tried.timer(), (10, Counts::Down, Button::Start));
    tried.after(5);
    assert_eq!(tried.timer(), (10, Counts::Down, Button::Start));
    // The cursor stays on the button.
    tried.does(&[Act::Enter]);
    tried.after(4);
    assert_eq!(tried.window(), (Field::Button, None));
    assert_eq!(tried.timer(), (6, Counts::Down, Button::Stop));
    tried.does(&[Act::Enter]);
    tried.after(4);
    assert_eq!(tried.timer(), (6, Counts::Down, Button::Reset));
    tried.does(&[Act::Enter]);
    assert_eq!(tried.timer(), (10, Counts::Down, Button::Start));
}

/// [2: PFD-165 limit]
#[test]
fn counting_down_it_goes_on_upward_after_zero() {
    let mut tried = Tried::new();
    let ten = [Act::SmallFms(0), Act::LargeFms(4), Act::SmallFms(1)];
    tried.does(&ten);
    tried.does(&[Act::Enter, Act::SmallFms(1), Act::Enter, Act::Enter]);
    tried.after(10);
    assert_eq!(tried.timer().0, 0);
    tried.after(3);
    assert_eq!(tried.timer().0, 3);
}

/// [2: ANN-279 normal] [2: ANN-279 limit]
#[test]
fn a_timer_that_has_run_out_brings_one_message() {
    const ALERTS: Act = Act::Softkey(12);
    let mut tried = Tried::new();
    let came = |tried: &Tried| {
        let window = tried.unit.shown().alerts();
        window.map(|window| window.messages.into_iter().flatten().collect::<Vec<_>>())
    };
    let label = |tried: &Tried| {
        let [.., last] = tried.unit.shown().softkeys;
        last.unwrap().label
    };
    // It counts up first, which has no end.
    tried.does(&[Act::LargeFms(2), Act::Enter]);
    tried.after(75);
    assert_eq!(label(&tried), "Alerts");
    tried.does(&[Act::Enter, Act::Enter, Act::LargeFms(-9)]);
    let ten = [Act::SmallFms(0), Act::LargeFms(4), Act::SmallFms(1)];
    tried.does(&ten);
    tried.does(&[Act::Enter, Act::SmallFms(1), Act::Enter, Act::Enter]);
    tried.after(9);
    assert_eq!(label(&tried), "Alerts");
    tried.after(1);
    assert_eq!(label(&tried), "Message");
    tried.does(&[ALERTS]);
    assert_eq!(label(&tried), "Alerts");
    assert_eq!(came(&tried), Some([Came::TimerExpired].into()));
    // Closing the window deletes it, and it does not come again while the timer runs on.
    tried.does(&[ALERTS]);
    tried.after(5);
    assert_eq!(label(&tried), "Alerts");
    tried.does(&[ALERTS]);
    assert_eq!(came(&tried), Some([].into()));
    // It stands under those of the crew, and waits for the crew like them.
    let words = Words::new("CALL").unwrap();
    let messages = tried.counted.utility.messages_mut();
    messages.scheduler.say(3, words);
    messages
        .scheduler
        .set(3, |set| set.timer = Some(Duration::from_secs(1)));
    messages.timer_expires();
    messages.delete_read();
    tried.after(1);
    let number = 4;
    let both = [Came::Scheduled { number, words }, Came::TimerExpired];
    assert_eq!(came(&tried), Some(both.into()));
}

/// [2: PFD-166 normal]
#[test]
fn the_timer_runs_on_without_the_window() {
    for close in [Act::Clear, PRESS] {
        let mut tried = Tried::new();
        tried.does(&[Act::LargeFms(2), Act::Enter, close]);
        assert!(tried.unit.shown().references().is_none());
        tried.after(75);
        assert_eq!(tried.timer(), (75, Counts::Up, Button::Stop));
        // What the cursor does elsewhere does not touch it.
        tried.does(&[Act::Enter, Act::SmallFms(1)]);
        assert_eq!(tried.timer(), (75, Counts::Up, Button::Stop));
    }
}

/// [2: PFD-257]
#[test]
fn what_is_not_confirmed_is_lost_and_the_clear_key_takes_it_back_first() {
    let mut tried = Tried::new();
    tried.does(&[Act::SmallFms(3), Act::Clear]);
    assert_eq!(tried.window(), (Field::Time, None));
    tried.does(&[Act::Clear]);
    assert!(tried.unit.shown().references().is_none());
    // The softkey takes away the window and the entry with it.
    tried.does(&[PRESS, Act::LargeFms(-9), Act::SmallFms(3), PRESS]);
    tried.does(&[PRESS]);
    assert_eq!(tried.window(), (Field::Knots(0), None));
    // The direction has one figure only: the large ring goes on, and what was chosen is lost.
    tried.does(&[Act::LargeFms(-2), Act::SmallFms(1)]);
    let down = Some(Entry::Counts(Counts::Down));
    assert_eq!(tried.window(), (Field::Counts, down));
    tried.does(&[Act::LargeFms(1)]);
    assert_eq!(tried.window(), (Field::Button, None));
    // On the button the small ring does nothing.
    tried.does(&[Act::SmallFms(1)]);
    assert_eq!(tried.window(), (Field::Button, None));
    assert_eq!(tried.timer(), (0, Counts::Up, Button::Start));
}
