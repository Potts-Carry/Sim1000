// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::step::Clock;
use avionics_base::time::Time;

use super::*;

/// The page with its cursor, and a clock that moves its timer.
#[derive(Default)]
struct Tried {
    utility: Utility,
    cursor: Cursor,
    clock: Clock,
    now: Duration,
}

impl Tried {
    fn after(&mut self, seconds: u64) {
        self.now = self.now.saturating_add(Duration::from_secs(seconds));
        let tick = self.clock.tick(Time::START.after(self.now)).unwrap();
        self.utility.generic.step(&tick);
    }

    fn enter(&mut self) {
        self.cursor.enter(&mut self.utility);
    }

    fn large(&mut self, clicks: i8) {
        self.cursor.large(clicks, &self.utility);
    }

    fn small(&mut self, clicks: i8) {
        self.cursor.small(clicks, &self.utility);
    }

    fn timer(&self) -> (u64, &'static str, &'static str) {
        let page = self.utility.page(None);
        let seconds = page.generic.time.as_secs();
        (
            seconds,
            direction(page.generic.counts),
            page.generic.button.name(),
        )
    }
}

/// [2: SYS-354, SYS-355, SYS-356, SYS-357, SYS-440]
#[test]
fn the_timer_is_set_started_stopped_and_set_back() {
    let mut tried = Tried::default();
    tried.after(1);
    tried.small(1);
    assert_eq!(tried.timer(), (0, "Up", "Start?"), "nothing before ENT");
    tried.enter();
    assert_eq!(tried.timer(), (0, "Dn", "Start?"));
    // Ten seconds: the fifth of the figures.
    tried.large(1);
    tried.small(0);
    tried.large(4);
    tried.small(1);
    assert_eq!(tried.cursor.entry, Some(Entry::Time([0, 0, 0, 0, 1, 0], 4)));
    tried.enter();
    // The other way, it counts from the same time.
    tried.large(-1);
    for (click, way) in [(-1, "Up"), (1, "Dn")] {
        tried.small(click);
        tried.enter();
        assert_eq!(tried.timer(), (10, way, "Start?"));
    }
    tried.large(2);
    assert_eq!(tried.cursor.field, Field::Button);
    tried.enter();
    tried.after(4);
    assert_eq!(tried.timer(), (6, "Dn", "Stop?"));
    tried.enter();
    tried.after(4);
    assert_eq!(tried.timer(), (6, "Dn", "Reset?"));
    tried.enter();
    assert_eq!(tried.timer(), (10, "Dn", "Start?"));
    // Beyond zero it counts up, and goes back to zero.
    tried.enter();
    tried.after(13);
    assert_eq!(tried.timer(), (3, "Dn", "Stop?"));
    tried.enter();
    tried.enter();
    assert_eq!(tried.timer(), (0, "Dn", "Start?"));
    // A time that is entered while it runs stops it.
    tried.enter();
    assert_eq!(tried.timer(), (0, "Dn", "Stop?"));
    tried.large(-1);
    tried.small(1);
    tried.enter();
    tried.after(4);
    assert_eq!(tried.timer(), (36_000, "Dn", "Start?"));
}

/// Whatever time it has begun with, and it begins with zero then.
///
/// [2: SYS-356] [2: PFD-165]
#[test]
fn a_timer_that_counts_up_goes_back_to_zero() {
    let mut tried = Tried::default();
    tried.after(1);
    tried.utility.set(Duration::from_secs(300), Counts::Up);
    tried.cursor.field = Field::Button;
    tried.enter();
    tried.after(4);
    assert_eq!(tried.timer(), (304, "Up", "Stop?"));
    tried.enter();
    tried.enter();
    assert_eq!(tried.timer(), (0, "Up", "Start?"));
    tried.enter();
    tried.after(4);
    assert_eq!(tried.timer(), (4, "Up", "Stop?"));
}

/// [2: SYS-045, SYS-358, SYS-360, SYS-440]
#[test]
fn the_large_ring_goes_through_the_fields_and_drops_what_was_not_confirmed() {
    let mut tried = Tried::default();
    tried.large(-1);
    assert_eq!(tried.cursor.field, Field::Counts);
    tried.large(3);
    assert_eq!(tried.cursor.field, Field::Flight);
    tried.small(1);
    assert_eq!(tried.cursor.entry, Some(Entry::Begins(Begins::InAir)));
    tried.large(1);
    let there = Cursor {
        field: Field::Departure,
        ..Cursor::default()
    };
    assert_eq!(tried.cursor, there);
    tried.small(1);
    tried.small(1);
    tried.enter();
    assert_eq!(tried.cursor, there);
    let page = tried.utility.page(None);
    assert_eq!(
        (page.flight.0, page.departure.0),
        (Begins::PowerOn, Begins::InAir)
    );
    tried.small(-1);
    tried.enter();
    assert_eq!(tried.utility.page(None).departure.0, Begins::PowerOn);
}

/// [2: SYS-354 limit]
#[test]
fn the_tens_of_the_minutes_and_of_the_seconds_go_to_five() {
    let mut tried = Tried::default();
    tried.large(1);
    tried.small(0);
    // The ring stays at the last figure when it goes on.
    for _ in 0..6 {
        tried.small(-1);
        tried.large(1);
    }
    let last = [9, 9, 5, 9, 5, 9];
    assert_eq!(tried.cursor.entry, Some(Entry::Time(last, 5)));
}

#[test]
fn a_figure_goes_round_and_the_time_is_that_of_its_figures() {
    assert_eq!(turned(0, 5, -1), 5);
    assert_eq!(turned(5, 5, 1), 0);
    assert_eq!(turned(3, 9, -128), 5);
    for seconds in [0, 59, 3_600, 86_399, 359_999] {
        let whole = Duration::from_secs(seconds);
        assert_eq!(together(figures(whole), WORTH), whole);
    }
    let [tens, ones, ..] = figures(Duration::from_secs(12 * 3_600 + 34 * 60));
    assert_eq!([tens, ones], [1, 2]);
    assert_eq!(figures(Duration::from_secs(400 * 3_600)), HIGHEST);
}
