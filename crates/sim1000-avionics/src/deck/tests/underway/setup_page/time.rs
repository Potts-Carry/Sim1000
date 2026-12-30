// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The form in which the time is told, set by hand.

use core::time::Duration;

use avionics_base::calendar::Date;
use avionics_base::readings::Utc;

use super::*;
use crate::setup::{TimeFormat, TimeSetting};
use crate::setup_page::Cursor;

/// The evening of the last day of a year.
const YEAR: Date = Date {
    year: 2021,
    month: 12,
    day: 31,
};
const EVENING_S: f64 = 20.0 * 3_600.0;

/// A deck on whose page this is done, one act in each step, with a receiver that tells the time or none.
fn done(deck: &mut Deck, now: &mut Time, tells: bool, acts: &[Act]) {
    for act in acts.iter().copied().map(Some).chain([None]) {
        *now = now.after(STEP);
        let utc = Utc::of(YEAR.begins_s().unwrap() + EVENING_S);
        let utc = [Message::measured(*now, UnitKind::SatelliteReceiver, 1, utc)];
        let readings = Readings {
            utc: if tells { &utc } else { &[] },
            ..Readings::NONE
        };
        let hand = act.map(|act| Hand {
            on: Display::MultiFunction,
            act,
        });
        let handed = HandedOver::new(Events::new().last(), &readings);
        deck.step(*now, handed, hand.as_slice(), &EmptyNavDb)
            .unwrap();
    }
}

/// Opens the page with the cursor on the form of the time.
const OPEN: [Act; 4] = [
    Act::LargeFms(3),
    Act::SmallFms(3),
    Act::PushFms,
    Act::LargeFms(2),
];

fn page(deck: &Deck) -> SetupPage {
    let right = deck.multi_function_display().unwrap().unit.shown();
    right.setup.unwrap()
}

/// The clock of the flight display, and that of the page with its date.
fn clocks(deck: &Deck) -> [(TimeFormat, Option<u64>); 2] {
    let clocks = deck.flight_display().unwrap().unit.shown().clocks;
    let moment = page(deck).moment;
    [
        (clocks.format, clocks.time_of_day),
        (moment.format, moment.time_of_day),
    ]
    .map(|(format, time)| (format, time.as_ref().map(Duration::as_secs)))
}

fn cursor(deck: &Deck) -> (Field, Option<String>) {
    let Cursor { field, entry, .. } = page(deck).cursor.unwrap();
    (field, entry.map(|entry| entry.letters().collect()))
}

/// [2: SYS-337, SYS-338]
#[test]
fn local_time_is_universal_time_and_the_offset_that_is_entered() {
    let (mut deck, mut now) = (Box::<Deck>::default(), Time::START);
    let mut work = |deck: &mut Deck, acts: &[Act]| done(deck, &mut now, true, acts);
    work(&mut deck, &OPEN);
    let evening = EVENING_S as u64;
    assert_eq!(clocks(&deck), [(TimeFormat::Utc, Some(evening)); 2]);
    // Universal time has no offset to go to.
    work(&mut deck, &[Act::LargeFms(1)]);
    assert_eq!(cursor(&deck).0, Field::Angle);
    // One form after the other, and none changes the clock before it is confirmed.
    work(&mut deck, &[Act::LargeFms(-1), Act::SmallFms(-1)]);
    let chosen = page(&deck).setup.time.format;
    assert_eq!(chosen, TimeFormat::LocalTwentyFour);
    assert_eq!(clocks(&deck), [(TimeFormat::Utc, Some(evening)); 2]);
    work(&mut deck, &[Act::Enter]);
    let local = TimeFormat::LocalTwentyFour;
    assert_eq!(clocks(&deck), [(local, Some(evening)); 2]);
    // By itself the cursor is on the offset now.
    assert_eq!(cursor(&deck), (Field::TimeOffset, None));
    // Five and a half hours ahead, which is the next day.
    let entered = [
        Act::LargeFms(0),
        Act::SmallFms(2),
        Act::LargeFms(2),
        Act::SmallFms(5),
        Act::LargeFms(1),
        Act::SmallFms(3),
    ];
    work(&mut deck, &entered);
    assert_eq!(cursor(&deck), (Field::TimeOffset, Some("+0530".into())));
    assert_eq!(clocks(&deck)[0], (local, Some(evening)));
    work(&mut deck, &[Act::Enter]);
    let night = evening + 5 * 3_600 + 1_800 - 86_400;
    assert_eq!(clocks(&deck), [(local, Some(night)); 2]);
    let date = page(&deck).moment.date.unwrap();
    assert_eq!((date.year, date.month, date.day), (2022, 1, 1));
    // The other sign, and it is that day still.
    work(&mut deck, &[Act::SmallFms(1), Act::Enter]);
    let noon = evening - 5 * 3_600 - 1_800;
    assert_eq!(clocks(&deck), [(local, Some(noon)); 2]);
    assert_eq!(page(&deck).moment.date, Some(YEAR));
    // The third form has the same offset.
    work(
        &mut deck,
        &[Act::LargeFms(-1), Act::SmallFms(-1), Act::Enter],
    );
    assert_eq!(clocks(&deck), [(TimeFormat::LocalTwelve, Some(noon)); 2]);
}

/// [2: SYS-338 limit] [2: SYS-447 limit]
#[test]
fn an_offset_that_no_place_has_is_not_accepted() {
    let (mut deck, mut now) = (Box::<Deck>::default(), Time::START);
    let time = TimeSetting {
        format: TimeFormat::LocalTwentyFour,
        offset_min: 840,
    };
    deck.take_setup(Setup {
        time,
        ..Setup::default()
    });
    done(&mut deck, &mut now, true, &OPEN);
    let one_more = [
        Act::LargeFms(1),
        Act::SmallFms(0),
        Act::SmallFms(2),
        Act::LargeFms(4),
        Act::SmallFms(1),
        Act::Enter,
    ];
    done(&mut deck, &mut now, true, &one_more);
    // It stays there to be corrected.
    assert_eq!(cursor(&deck), (Field::TimeOffset, Some("+1401".into())));
    assert_eq!(deck.setup().time, time);
    done(&mut deck, &mut now, true, &[Act::Clear]);
    assert_eq!(cursor(&deck), (Field::TimeOffset, None));
    assert_eq!(deck.setup().time, time);
}

/// [2: SYS-337 invalid]
#[test]
fn without_a_receiver_no_form_tells_a_time() {
    for format in [TimeFormat::Utc, TimeFormat::LocalTwelve] {
        let (mut deck, mut now) = (Box::<Deck>::default(), Time::START);
        let mut setup = Setup::default();
        setup.time.format = format;
        deck.take_setup(setup);
        done(&mut deck, &mut now, false, &OPEN);
        assert_eq!(clocks(&deck), [(format, None); 2]);
        assert_eq!(page(&deck).moment.date, None);
    }
}

/// What the page goes back to has no offset, so the cursor does not stay there.
#[test]
fn the_cursor_leaves_the_offset_when_the_page_goes_back_to_universal_time() {
    let (mut deck, mut now) = (Box::<Deck>::default(), Time::START);
    let to_the_offset = [Act::SmallFms(-1), Act::Enter];
    done(&mut deck, &mut now, true, &OPEN);
    done(&mut deck, &mut now, true, &to_the_offset);
    assert_eq!(cursor(&deck).0, Field::TimeOffset);
    done(
        &mut deck,
        &mut now,
        true,
        &[Act::Softkey(DEFAULTS), Act::Enter],
    );
    assert_eq!(cursor(&deck).0, Field::TimeFormat);
    assert_eq!(*deck.setup(), Setup::default());
}
