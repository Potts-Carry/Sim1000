// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;
use crate::utility::{Cursor, Field, Utility};

/// The page with its cursor on a part of the first message.
struct Tried {
    utility: Utility,
    cursor: Cursor,
}

impl Tried {
    fn at(part: Part) -> Self {
        Self {
            utility: Utility::default(),
            cursor: Cursor {
                field: Field::Scheduled(0, part),
                ..Cursor::default()
            },
        }
    }

    fn large(&mut self, clicks: i8) {
        self.cursor.large(clicks, &self.utility);
    }

    fn small(&mut self, clicks: i8) {
        self.cursor.small(clicks, &self.utility);
    }

    fn enter(&mut self) {
        self.cursor.enter(&mut self.utility);
    }

    fn clear(&mut self) {
        self.cursor.clear(&self.utility);
    }

    fn set(&self) -> Scheduled {
        self.utility.messages.scheduler.get(0)
    }

    /// Writes this from the place of the cursor on.
    fn write(&mut self, text: &str) {
        for (place, letter) in text.bytes().enumerate() {
            if place > 0 {
                self.large(1);
            }
            let clicks = ALPHABET.iter().position(|one| *one == letter).unwrap();
            self.small(i8::try_from(clicks).unwrap());
        }
    }
}

/// [2: SYS-367, SYS-369]
#[test]
fn a_message_and_its_timer_are_entered_one_after_the_other() {
    let mut tried = Tried::at(Part::Words);
    tried.write("GO 2");
    assert_eq!(tried.set().words, "", "nothing before ENT");
    tried.enter();
    assert_eq!(tried.set().words, "GO 2");
    // ENT again goes on to the type, which is right already, and to the time.
    tried.enter();
    assert_eq!(tried.cursor.field, Field::Scheduled(0, Part::Kind));
    assert_eq!(tried.set().kind, Kind::OneTime);
    tried.enter();
    assert_eq!(tried.cursor.field, Field::Scheduled(0, Part::Time));
    tried.small(1);
    tried.large(4);
    tried.small(-1);
    tried.enter();
    let timer = Duration::from_secs(100 * 3_600 + 9 * 60);
    assert_eq!(tried.set().timer, Some(timer));
    // A message with a timer has no fourth part.
    tried.enter();
    assert_eq!(tried.cursor.field, Field::Scheduled(1, Part::Words));
    tried.large(-1);
    assert_eq!(tried.cursor.field, Field::Scheduled(0, Part::Time));
    // A timer of nothing is none.
    tried.small(-1);
    tried.large(4);
    tried.small(1);
    tried.enter();
    assert_eq!(tried.set().timer, None);
}

/// [2: SYS-368]
#[test]
fn an_event_has_a_day_and_a_time() {
    let mut tried = Tried::at(Part::Kind);
    tried.small(-1);
    tried.enter();
    assert_eq!(tried.set().kind, Kind::Event);
    tried.enter();
    // The day before the first is the 31st, and the month after the first has no such day.
    tried.small(-1);
    tried.large(1);
    tried.small(1);
    tried.enter();
    assert_eq!(tried.set().day, None);
    assert!(tried.cursor.entry.is_some(), "it can be put right");
    tried.small(-2);
    tried.large(1);
    tried.small(26);
    tried.enter();
    let day = Date {
        year: 2026,
        month: 12,
        day: 31,
    };
    assert_eq!((tried.set().day, tried.cursor.entry), (Some(day), None));
    tried.enter();
    assert_eq!(tried.cursor.field, Field::Scheduled(0, Part::Clock));
    tried.small(-1);
    tried.large(1);
    tried.small(-1);
    tried.enter();
    assert_eq!(tried.set().clock, Some([23, 59]));
}

/// [2: SYS-368]
#[test]
fn the_day_of_an_event_begins_with_today_and_its_year_stays_in_the_century() {
    let today = Date {
        year: 2026,
        month: 12,
        day: 26,
    };
    let mut tried = Tried::at(Part::Time);
    let scheduler = &mut tried.utility.messages.scheduler;
    scheduler.set(0, |set| set.kind = Kind::Event);
    scheduler.step(Duration::ZERO, today.begins_s());
    tried.small(0);
    assert_eq!(tried.cursor.entry, Some(Entry::Day(today, 0)));
    assert_eq!(other_day(SOME_DAY, 2, -1).year, 2_099);
}

/// [2: SYS-369 limit]
#[test]
fn the_tens_of_the_minutes_and_of_the_seconds_go_to_five() {
    let mut tried = Tried::at(Part::Time);
    // The ring stays at the last figure when it goes on.
    for _ in 0..7 {
        tried.small(-1);
        tried.large(1);
    }
    let last = [9, 9, 9, 5, 9, 5, 9];
    assert_eq!(tried.cursor.entry, Some(Entry::Timer(last, 6)));
}

/// [2: SYS-370]
#[test]
fn the_kinds_have_a_first_and_a_last() {
    let kinds = [(0, Kind::OneTime), (9, Kind::Periodic), (-9, Kind::Event)];
    for (clicks, kind) in kinds {
        assert_eq!(other_kind(Kind::OneTime, clicks), kind);
    }
}

/// [2: SYS-373]
#[test]
fn a_message_is_cleared_brought_back_and_deleted() {
    let mut tried = Tried::at(Part::Words);
    tried.write("GO");
    tried.clear();
    assert_eq!(tried.cursor.entry, None, "what was not confirmed goes");
    tried.clear();
    assert_eq!(tried.cursor.entry, None, "there is nothing to clear");
    tried.write("GO");
    tried.enter();
    tried
        .utility
        .messages
        .scheduler
        .set(0, |set| set.kind = Kind::Periodic);
    tried.clear();
    assert_eq!(tried.cursor.entry, Some(Entry::Words([b' '; LETTERS], 0)));
    tried.clear();
    assert_eq!(
        (tried.cursor.entry, tried.set().words),
        (None, words(&letters("GO")))
    );
    tried.clear();
    tried.enter();
    assert_eq!(tried.set(), Scheduled::default());
}

#[test]
fn letters_go_round_and_a_message_can_fill_its_whole_field() {
    assert_eq!(b" 9".map(|letter| other_letter(letter, 1)), [b'A', b' ']);
    assert_eq!(other_letter(b' ', -1), b'9');
    let full = "ABCDEFGHIJKLMNOPQRST";
    assert_eq!(words(&letters(full)), full);
}
