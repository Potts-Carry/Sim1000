// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{Quantity, Range, Reading, Readings};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::{STEP, Time};
use sim_glass::UnitFrame;
use sim1000_avionics::deck::{Deck, Hand};
use sim1000_avionics::unit::Act;

use super::*;

const SIZE: [u32; 2] = [4, 3];

#[derive(Debug, thiserror::Error)]
#[error("the card is gone")]
struct Gone;

/// Makes pictures that hold how many there were, until it fails.
#[derive(Default)]
struct Film {
    taken: u8,
    is_gone: bool,
}

impl Camera for Film {
    type Error = Gone;

    fn picture(&mut self, frame: &UnitFrame, size: [u32; 2]) -> Result<Vec<u8>, Gone> {
        assert!(!frame.sheets.is_empty());
        if self.is_gone {
            return Err(Gone);
        }
        self.taken += 1;
        let [across, down] = size;
        Ok(vec![self.taken; (across * down * 4) as usize])
    }
}

/// Steps the deck once more, with these softkeys pressed.
fn step(deck: &mut Deck, now: &mut Time, slots: &[u8]) {
    *now = now.after(STEP);
    let press = |slot: &u8| Hand {
        on: Display::Flight,
        act: Act::Softkey(*slot),
    };
    let hands: Vec<Hand> = slots.iter().map(press).collect();
    let events = Events::new();
    let handed = HandedOver::new(events.last(), &Readings::NONE);
    deck.step(*now, handed, &hands, &EmptyNavDb).unwrap();
}

/// The number, the first byte and the steps of what the cockpit is to show.
fn shown(left: &Pictures<Gone>) -> Option<(u64, u8, u64)> {
    let shows = left.shows(false)?;
    assert_eq!(shows.rgba.len(), 48);
    Some((shows.number, shows.rgba[0], shows.steps))
}

#[test]
fn a_picture_is_drawn_when_the_display_has_something_new_to_show() {
    let (mut deck, mut now) = (Deck::default(), Time::START);
    let (mut left, mut film) = (Pictures::new(Display::Flight).unwrap(), Film::default());
    left.draw(
        (deck.screen(Display::Flight), &Layers::NONE),
        SIZE,
        Duration::ZERO,
        &mut film,
    );
    assert_eq!(shown(&left), None);
    let mut draw = |deck: &Deck| {
        let running = deck.screen(Display::Flight);
        left.draw((running, &Layers::NONE), SIZE, Duration::ZERO, &mut film);
        shown(&left).unwrap()
    };
    step(&mut deck, &mut now, &[]);
    let (first, one, steps) = draw(&deck);
    assert_eq!((one, steps), (1, 1));
    // The same again is vouched for by its steps, and not drawn.
    step(&mut deck, &mut now, &[]);
    assert_eq!(draw(&deck), (first, 1, 2));
    step(&mut deck, &mut now, &[2]);
    let (second, two, steps) = draw(&deck);
    assert_eq!((two, steps), (2, 3));
    assert_ne!(first, second);
}

#[test]
fn without_power_and_without_a_card_it_is_dark() {
    let (mut deck, mut now) = (Deck::default(), Time::START);
    let (mut left, mut film) = (Pictures::new(Display::Flight).unwrap(), Film::default());
    step(&mut deck, &mut now, &[]);
    left.draw(
        (deck.screen(Display::Flight), &Layers::NONE),
        SIZE,
        Duration::ZERO,
        &mut film,
    );
    assert!(shown(&left).is_some());
    left.draw((None, &Layers::NONE), SIZE, Duration::ZERO, &mut film);
    assert_eq!(shown(&left), None);
    film.is_gone = true;
    left.draw(
        (deck.screen(Display::Flight), &Layers::NONE),
        SIZE,
        Duration::ZERO,
        &mut film,
    );
    assert_eq!(shown(&left), None);
    // It comes back with the card, a while later.
    film.is_gone = false;
    let later = sim_glass_screen::RETRY;
    left.draw(
        (deck.screen(Display::Flight), &Layers::NONE),
        SIZE,
        later,
        &mut film,
    );
    assert!(shown(&left).is_some());
}

/// The steps of the other display's picture.
#[test]
fn the_other_display_has_pictures_of_its_own() {
    let (mut deck, mut now) = (Deck::default(), Time::START);
    let mut right = Pictures::<Gone>::new(Display::MultiFunction).unwrap();
    let mut film = Film::default();
    step(&mut deck, &mut now, &[]);
    let mut draw = |deck: &Deck| {
        let running = deck.screen(Display::MultiFunction);
        right.draw((running, &Layers::NONE), SIZE, Duration::ZERO, &mut film);
        right.shows(false).map(|shows| (shows.rgba[0], shows.steps))
    };
    assert_eq!(draw(&deck), Some((1, 1)));
    // A key on the left changes nothing here.
    step(&mut deck, &mut now, &[2]);
    assert_eq!(draw(&deck), Some((1, 2)));
}

/// It has the instruments in reversion, drawn as those on the left, and its pages again after that. The steps go
/// on, so that nobody takes the change for a failure.
#[test]
fn the_other_display_is_drawn_with_the_instruments_in_reversion() {
    let (mut deck, mut now) = (Deck::default(), Time::START);
    let [mut left, mut right] = Display::ALL.map(|which| Frames::new(which).unwrap());
    let events = Events::new();
    let mut offered = |hands: &[Hand]| {
        now = now.after(STEP);
        let handed = HandedOver::new(events.last(), &Readings::NONE);
        deck.step(now, handed, hands, &EmptyNavDb).unwrap();
        let right = right
            .offer(deck.screen(Display::MultiFunction), &Layers::NONE)
            .unwrap();
        (
            left.offer(deck.screen(Display::Flight), &Layers::NONE)
                .unwrap(),
            right,
        )
    };
    let (left, pages) = offered(&[]);
    assert!(left.frame != pages.frame);
    let button = Hand {
        on: Display::Flight,
        act: Act::DisplayBackup,
    };
    let (left, right) = offered(&[button]);
    assert!(right.frame == left.frame);
    assert_eq!((left.steps, right.steps), (2, 2));
    offered(&[button]);
    let mut again = right;
    for _ in 0..251 {
        (_, again) = offered(&[]);
    }
    assert!(again.frame == pages.frame);
    assert_eq!(again.steps, 254);
}

#[test]
fn each_of_the_values_that_one_flies_by_is_needed() {
    fn is<Q: Quantity>(value: f64) -> Reading<Q> {
        Reading::measured(value, Range::new(-1e6, 1e6).unwrap())
    }
    let mut all = FlightDisplay::default();
    all.attitude.pitch = is(1.0);
    all.attitude.bank = is(1.0);
    all.airspeed = is(100.0);
    all.altitude = is(9_000.0);
    assert!(has_what_one_flies_by(&all));
    let without = |change: fn(&mut FlightDisplay)| {
        let mut less = all;
        change(&mut less);
        has_what_one_flies_by(&less)
    };
    assert!(!without(|less| less.attitude.pitch = Reading::no_data()));
    assert!(!without(|less| less.attitude.bank = Reading::no_data()));
    assert!(!without(|less| less.airspeed = Reading::no_data()));
    assert!(!without(|less| less.altitude = Reading::no_data()));
}
