// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The deck with a cockpit at the other end of a real socket.

use std::convert::Infallible;
use std::time::Instant;

use avionics_base::readings::Readings;
use avionics_base::step::{Events, Pacer};
use avionics_base::time::STEP;
use cockpit_link::{CockpitGreeting, Control, Form, Hand, Movement};
use cockpit_screen::{Glass, Image};
use sim_glass::UnitFrame;

use super::*;
use crate::Turn;

/// Sensors that say nothing.
struct Nothing;

impl Observation for Nothing {
    fn readings(&self) -> Readings<'_> {
        Readings::NONE
    }
}

/// Makes pictures that hold how many there were.
#[derive(Debug, Default)]
struct Film(u8);

impl Camera for Film {
    type Error = Infallible;

    fn picture(&mut self, _: &UnitFrame, size: [u32; 2]) -> Result<Vec<u8>, Infallible> {
        self.0 += 1;
        let [across, down] = size;
        Ok(vec![self.0; (across * down * 4) as usize])
    }
}

/// The program's loop, with a simulator whose clock goes on by a step each time.
struct Loop {
    serving: Serving<Nothing, Film>,
    begun: Instant,
}

impl Loop {
    fn new() -> Self {
        let address = "127.0.0.1:0".parse().unwrap();
        Self {
            serving: Serving::new(address, Film::default(), || {}).unwrap(),
            begun: Instant::now(),
        }
    }

    fn turn(&mut self) {
        self.serving.attend();
        let turn = |pacer: &mut Pacer, _: &mut Events| Turn {
            clock_set: None,
            steps: pacer.frame(STEP),
            seen: Some(Nothing),
        };
        self.serving.beside().go_on(turn).unwrap();
        self.serving.show(self.begun.elapsed());
    }

    /// Goes on until `done`, and fails with `what` when that does not come.
    fn until(&mut self, what: &str, mut done: impl FnMut(&Self) -> bool) {
        let end = Instant::now() + Duration::from_secs(20);
        while !done(self) {
            assert!(Instant::now() < end, "{what} does not come");
            self.turn();
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn picture(&mut self, screen: &cockpit_screen::Screen) -> Image {
        let mut found = None;
        self.until("a picture", |_| {
            if let Glass::New(image) = screen.look() {
                found = Some(image);
            }
            found.is_some()
        });
        found.unwrap()
    }

    fn first_label(&mut self) -> &'static str {
        let [first, ..] = self.serving.beside().left().unwrap().unit.shown().softkeys;
        first.unwrap().label
    }
}

fn cockpit(address: SocketAddr) -> cockpit_screen::Screen {
    screen(address, Place::LEFT)
}

fn screen(address: SocketAddr, place: Place) -> cockpit_screen::Screen {
    let greeting = CockpitGreeting {
        place,
        size: Some([8, 6]),
        form: Form::Pixels,
        run: None,
        plays_sound: false,
        simulator: Label::new("a simulator").unwrap(),
    };
    cockpit_screen::Screen::open(address, greeting).unwrap()
}

#[test]
fn a_softkey_pressed_in_the_cockpit_changes_the_picture_there() {
    let mut deck = Loop::new();
    let screen = cockpit(deck.serving.address());
    deck.picture(&screen);
    assert_eq!(deck.first_label(), "CAS");
    let press = Hand {
        place: Place::LEFT,
        control: Control::Softkey(2),
        movement: Movement::Press,
    };
    screen.tell(FromCockpit::Hand(press));
    let mut labels = Vec::new();
    let end = Instant::now() + Duration::from_secs(20);
    while labels.last() != Some(&"Layout") {
        assert!(Instant::now() < end, "the key does nothing");
        deck.turn();
        labels.push(deck.first_label());
        std::thread::sleep(Duration::from_millis(5));
    }
    deck.picture(&screen);
}

#[test]
fn the_display_goes_dark_with_its_supply_and_comes_back() {
    let mut deck = Loop::new();
    let screen = cockpit(deck.serving.address());
    deck.picture(&screen);
    screen.tell(FromCockpit::Power(Power::Switched(false)));
    deck.until("the dark", |_| matches!(screen.look(), Glass::Dark));
    screen.tell(FromCockpit::Power(Power::Switched(true)));
    deck.picture(&screen);
}

/// The cockpit says that it is paused before the sensors do, or when they say nothing of it.
#[test]
fn a_cockpit_that_is_paused_pauses_the_deck() {
    let mut deck = Loop::new();
    let screen = cockpit(deck.serving.address());
    deck.picture(&screen);
    screen.tell(FromCockpit::Paused(true));
    let end = Instant::now() + Duration::from_secs(20);
    while !deck.serving.beside().is_paused() {
        assert!(Instant::now() < end, "the pause does not come");
        deck.serving.attend();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A picture whose steps stand still is taken for that of a deck that hangs, unless it is paused.
#[test]
fn a_long_pause_does_not_make_the_display_dark() {
    let mut deck = Loop::new();
    let screen = cockpit(deck.serving.address());
    deck.picture(&screen);
    deck.serving.beside().pause();
    let begun = Instant::now();
    while begun.elapsed() < cockpit_screen::STALE * 2 {
        deck.serving.attend();
        deck.serving.show(deck.begun.elapsed());
        assert!(!matches!(screen.look(), Glass::Dark));
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The display on the right has no picture yet, but its keys are heard.
#[test]
fn both_displays_can_call() {
    let mut deck = Loop::new();
    let _right = screen(deck.serving.address(), Place::RIGHT);
    deck.until("the display on the right", |deck| {
        deck.serving.server.cockpit(Place::RIGHT).is_some()
    });
}

/// The picture has as many pixels as the cockpit asks for.
#[test]
fn the_cockpit_chooses_the_size() {
    let mut deck = Loop::new();
    let screen = cockpit(deck.serving.address());
    assert_eq!(deck.picture(&screen).size(), [8, 6]);
}

#[test]
fn only_this_computer_can_call_the_deck() {
    let open = Serving::<Nothing, Film>::new("0.0.0.0:0".parse().unwrap(), Film(0), || {});
    assert!(matches!(
        open,
        Err(ServingError::Cockpit(CockpitError::NotLocal(_)))
    ));
}
