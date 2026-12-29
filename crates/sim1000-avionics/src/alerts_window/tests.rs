// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use core::time::Duration;
use std::vec::Vec;

use avionics_base::readings::Readings;
use avionics_base::time::Time;

use crate::engine_strip::Counted;
use crate::messages::Came;
use crate::softkeys::levels::{Look, Softkey};
use crate::unit::{Act, FlightUnit};
use crate::utility::{Kind, Words};

const SECOND: Duration = Duration::from_secs(1);
const HALF: Duration = Duration::from_millis(500);
const ALERTS: Act = Act::Softkey(12);

/// The unit of the flight display, and messages of which each comes a second after the one before.
struct Tried {
    unit: FlightUnit,
    counted: Counted,
    now: Time,
}

/// The number of a message of the crew.
fn number(came: &Came) -> usize {
    match came {
        Came::Scheduled { number, .. } => *number,
        Came::TimerExpired | Came::System(_) | Came::Fault(_) => 0,
    }
}

impl Tried {
    fn with(messages: &[&str]) -> Self {
        let mut counted = Counted::default();
        let scheduler = &mut counted.utility.messages_mut().scheduler;
        for (number, words) in messages.iter().enumerate() {
            scheduler.say(number, Words::new(words).unwrap());
            scheduler.set(number, |set| {
                set.kind = Kind::OneTime;
                set.timer = Some(SECOND.saturating_add(Duration::from_secs(number as u64)));
            });
        }
        Self {
            unit: FlightUnit::new(Time::START),
            counted,
            now: Time::START,
        }
    }

    /// Goes on by half a second, with these hands on the display.
    fn after(&mut self, acts: &[Act]) {
        self.now = self.now.after(HALF);
        self.counted
            .utility
            .messages_mut()
            .scheduler
            .step(HALF, None);
        let acts = acts.iter().copied();
        let nothing = Readings::NONE;
        let went = self.unit.step(self.now, &nothing, &mut self.counted, acts);
        went.unwrap();
    }

    fn key(&self) -> (&'static str, Look) {
        let [.., last] = self.unit.shown().softkeys;
        let Softkey { label, look, .. } = last.unwrap();
        (label, look)
    }

    /// The numbers of the messages in the window, and which line is selected.
    fn window(&self) -> Option<(Vec<usize>, usize)> {
        let window = self.unit.shown().alerts()?;
        let messages = window.messages.iter().flatten();
        Some((messages.map(number).collect(), window.selected))
    }
}

/// [2: SYS-212, SYS-372, ANN-008, ANN-019]
#[test]
fn a_message_calls_is_acknowledged_and_goes_with_the_window() {
    let mut tried = Tried::with(&["CALL"]);
    tried.after(&[]);
    assert_eq!(tried.key(), ("Alerts", Look::Plain));
    // It flashes until it is acknowledged.
    let looks: Vec<_> = (0..4)
        .map(|_| {
            tried.after(&[]);
            let (label, look) = tried.key();
            assert_eq!(label, "Message");
            look
        })
        .collect();
    assert!(looks.windows(2).all(|two| two[0] != two[1]), "{looks:?}");
    assert_eq!(tried.window(), None);
    tried.after(&[ALERTS]);
    assert_eq!(tried.window(), Some(([1].into(), 0)));
    for _ in 0..2 {
        assert_eq!(tried.key(), ("Alerts", Look::Marked));
        tried.after(&[]);
    }
    tried.after(&[ALERTS]);
    assert_eq!(tried.window(), None);
    assert_eq!(tried.key(), ("Alerts", Look::Plain));
    // The message is deleted, and the page still has it.
    tried.after(&[ALERTS]);
    assert_eq!(tried.window(), Some(([].into(), 0)));
    assert_eq!(tried.key(), ("Alerts", Look::Plain));
    assert_eq!(
        tried.counted.utility.messages_mut().scheduler.shown()[0].words,
        "CALL"
    );
}

/// [2: SYS-372] [2: ANN-020]
#[test]
fn a_message_that_comes_while_the_window_is_open_is_not_deleted_unread() {
    let mut tried = Tried::with(&["ONE", "TWO"]);
    tried.after(&[]);
    tried.after(&[]);
    assert_eq!(tried.key().0, "Message");
    tried.after(&[ALERTS]);
    assert_eq!(tried.window(), Some(([1].into(), 0)));
    assert_eq!(tried.key().0, "Alerts");
    tried.after(&[]);
    assert_eq!(tried.window(), Some(([1, 2].into(), 0)));
    assert_eq!(tried.key().0, "Message");
    tried.after(&[ALERTS]);
    assert_eq!(tried.window(), Some(([1, 2].into(), 0)));
    assert_eq!(tried.key().0, "Alerts");
    tried.after(&[ALERTS]);
    assert_eq!(tried.window(), None);
    assert_eq!(
        tried
            .counted
            .utility
            .messages_mut()
            .scheduler
            .came()
            .count(),
        0
    );
}

/// The softkey alone says that the crew has done with it. Behind another window it stays.
///
/// [2: SYS-372] [2: ANN-343 normal]
#[test]
fn a_message_that_was_read_stays_when_another_window_takes_the_place() {
    const REFERENCES: Act = Act::Softkey(10);
    let mut tried = Tried::with(&["CALL"]);
    tried.after(&[]);
    tried.after(&[]);
    tried.after(&[ALERTS]);
    assert_eq!(tried.window(), Some(([1].into(), 0)));
    tried.after(&[REFERENCES]);
    assert!(tried.unit.shown().references().is_some());
    assert_eq!(tried.window(), None);
    tried.after(&[ALERTS]);
    assert_eq!(tried.window(), Some(([1].into(), 0)));
    tried.after(&[ALERTS]);
    tried.after(&[ALERTS]);
    assert_eq!(tried.window(), Some(([].into(), 0)));
}

/// [2: ANN-006]
#[test]
fn either_ring_of_the_knob_selects_a_message_in_the_window() {
    let mut tried = Tried::with(&["ONE", "TWO"]);
    for _ in 0..4 {
        tried.after(&[Act::SmallFms(1)]);
    }
    tried.after(&[ALERTS]);
    let selected = |tried: &Tried| tried.window().unwrap().1;
    assert_eq!(selected(&tried), 0, "the knob had no window");
    for (act, line) in [
        (Act::SmallFms(1), 1),
        (Act::SmallFms(1), 1),
        (Act::LargeFms(-1), 0),
        (Act::LargeFms(-3), 0),
        (Act::LargeFms(9), 1),
    ] {
        tried.after(&[act]);
        assert_eq!(selected(&tried), line);
    }
}

/// [2: SYS-372]
#[test]
fn the_softkey_stays_marked_for_a_message_that_outlives_the_power_of_the_display() {
    let mut tried = Tried::with(&["CALL"]);
    tried.after(&[]);
    tried.after(&[]);
    tried.after(&[ALERTS]);
    tried.unit = FlightUnit::new(tried.now);
    tried.after(&[]);
    assert_eq!(tried.window(), None);
    assert_eq!(tried.key(), ("Alerts", Look::Marked));
    tried.after(&[ALERTS]);
    assert_eq!(tried.window(), Some(([1].into(), 0)));
}
