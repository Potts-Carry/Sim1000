// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::vec::Vec;

use super::*;

const SECOND: Duration = Duration::from_secs(1);
/// The beginning of 26 December 2026.
const DAY: Date = Date {
    year: 2026,
    month: 12,
    day: 26,
};

fn words(text: &str) -> Words {
    Words::new(text).unwrap()
}

/// One message with this timer, in seconds.
fn with_timer(kind: Kind, seconds: u64) -> Scheduler {
    let mut scheduler = Scheduler::default();
    scheduler.say(1, words("SWITCH TANKS"));
    scheduler.set(1, |set| {
        set.kind = kind;
        set.timer = Some(Duration::from_secs(seconds));
    });
    scheduler
}

fn remaining(scheduler: &Scheduler) -> Option<u64> {
    scheduler.shown()[1].remaining.map(|time| time.as_secs())
}

/// In which of so many seconds the message came. It is taken away each time.
fn comes(scheduler: &mut Scheduler, seconds: u64) -> Vec<u64> {
    let mut came = Vec::new();
    for second in 1..=seconds {
        scheduler.step(SECOND, None);
        if scheduler.came().next().is_some() {
            assert_eq!(
                scheduler.came().collect::<Vec<_>>(),
                [Came::Scheduled {
                    number: 2,
                    words: words("SWITCH TANKS")
                }]
            );
            came.push(second);
            scheduler.slots[1].came = None;
        }
    }
    came
}

/// [2: SYS-369, SYS-370]
#[test]
fn a_timer_comes_to_its_end_once_or_each_time() {
    let mut once = with_timer(Kind::OneTime, 3);
    assert_eq!(remaining(&once), Some(3));
    assert_eq!(comes(&mut once, 10), [3]);
    assert_eq!(remaining(&once), Some(0));
    let mut each = with_timer(Kind::Periodic, 3);
    assert_eq!(comes(&mut each, 10), [3, 6, 9]);
    assert_eq!(remaining(&each), Some(2));
    // A long step is one message, and loses no time.
    each.step(SECOND * 9, None);
    assert_eq!((each.came().count(), remaining(&each)), (1, Some(2)));
    each.step(SECOND * 2, None);
    assert_eq!(remaining(&each), Some(3));
}

/// [2: SYS-368]
#[test]
fn an_event_comes_at_its_time_on_its_day() {
    let mut scheduler = Scheduler::default();
    scheduler.say(0, words("CALL"));
    scheduler.set(0, |set| {
        set.kind = Kind::Event;
        set.day = Some(DAY);
    });
    let begins = DAY.begins_s().unwrap();
    scheduler.step(SECOND, Some(begins));
    assert_eq!(scheduler.shown()[0].remaining, None, "it has no time yet");
    scheduler.set(0, |set| set.clock = Some([14, 30]));
    let at = begins + 14.5 * 3_600.0;
    scheduler.step(SECOND, None);
    assert_eq!(scheduler.shown()[0].remaining, None, "nobody knows the day");
    scheduler.step(SECOND, Some(at - 90.0));
    assert_eq!(scheduler.shown()[0].remaining, Some(SECOND * 90));
    assert_eq!(scheduler.came().count(), 0);
    scheduler.step(SECOND, Some(at));
    assert_eq!(scheduler.came().count(), 1);
    assert_eq!(scheduler.shown()[0].remaining, Some(Duration::ZERO));
    // It comes once, also when the power was away.
    scheduler.slots[0].came = None;
    scheduler.begin();
    scheduler.step(SECOND, Some(at + 1.0));
    assert_eq!(scheduler.came().count(), 0);
    assert_eq!(scheduler.shown()[0].remaining, Some(Duration::ZERO));
    // With another time it is another event.
    scheduler.set(0, |set| set.clock = Some([14, 31]));
    scheduler.step(SECOND, Some(at + 59.0));
    assert_eq!(scheduler.came().count(), 0);
    scheduler.step(SECOND, Some(at + 60.0));
    assert_eq!(scheduler.came().count(), 1);
}

/// [2: SYS-371]
#[test]
fn a_timer_begins_anew_with_the_power_and_the_message_stays() {
    let mut scheduler = with_timer(Kind::OneTime, 5);
    assert_eq!(comes(&mut scheduler, 6), [5]);
    scheduler.begin();
    assert_eq!(scheduler.shown()[1].words, "SWITCH TANKS");
    assert_eq!(remaining(&scheduler), Some(5));
    assert_eq!(comes(&mut scheduler, 6), [5]);
}

/// [2: SYS-369, SYS-373]
#[test]
fn without_words_nothing_comes_and_a_deleted_message_leaves_nothing() {
    let mut scheduler = Scheduler::default();
    scheduler.set(1, |set| set.timer = Some(SECOND * 2));
    assert_eq!(comes(&mut scheduler, 5), []);
    assert_eq!(remaining(&scheduler), Some(2), "it has not begun to run");
    scheduler.say(1, words("SWITCH TANKS"));
    scheduler.step(SECOND, None);
    // Other words do not begin it anew.
    scheduler.say(1, words("OTHER"));
    assert_eq!(remaining(&scheduler), Some(1));
    scheduler.step(SECOND, None);
    scheduler.say(1, Words::EMPTY);
    assert_eq!(scheduler.shown()[1], Scheduled::default());
    // What has come already stays until the crew has read it.
    assert_eq!(
        scheduler.came().collect::<Vec<_>>(),
        [Came::Scheduled {
            number: 2,
            words: words("OTHER")
        }]
    );
}

#[test]
fn only_what_was_acknowledged_is_deleted() {
    let mut scheduler = with_timer(Kind::OneTime, 1);
    scheduler.step(SECOND, None);
    scheduler.delete_read();
    assert_eq!(scheduler.came().count(), 1);
    scheduler
        .notices_mut()
        .for_each(|notice| *notice = Notice::Read);
    scheduler.delete_read();
    assert_eq!(scheduler.came().count(), 0);
}
