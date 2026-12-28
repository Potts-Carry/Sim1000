// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The deck with a cockpit at the other end of a real socket.

use std::convert::Infallible;
use std::time::Instant;

use avionics_base::readings::{Message, Radio, Range, Reading, Readings, UnitKind};
use avionics_base::step::{Events, Pacer};
use avionics_base::time::STEP;
use cockpit_link::{CockpitGreeting, Control, Form, Hand, Key, Movement, Ring, TwoRings};
use cockpit_screen::{Glass, Image};
use sim_glass::UnitFrame;

use super::*;
use crate::Turn;

mod leave;

/// A radio to talk with, and nothing else.
struct Talks([Message<Radio>; 1]);

impl Observation for Talks {
    fn readings(&self) -> Readings<'_> {
        Readings {
            radios: &self.0,
            ..Readings::NONE
        }
    }
}

/// What a picture takes at least.
const DRAWING: Duration = Duration::from_millis(3);

/// Makes pictures that hold how many there were.
#[derive(Debug, Default)]
struct Film(u8);

impl Camera for Film {
    type Error = Infallible;

    fn picture(&mut self, _: &UnitFrame, size: [u32; 2]) -> Result<Vec<u8>, Infallible> {
        self.0 += 1;
        std::thread::sleep(DRAWING);
        let [across, down] = size;
        Ok(vec![self.0; (across * down * 4) as usize])
    }
}

/// The program's loop, with a simulator whose clock goes on by a step each time.
struct Loop {
    serving: Serving<Talks, Film>,
    begun: Instant,
}

impl Loop {
    fn new() -> Self {
        let address = "127.0.0.1:0".parse().unwrap();
        Self {
            serving: Serving::new(address, [Film::default(), Film::default()], || {}).unwrap(),
            begun: Instant::now(),
        }
    }

    fn turn(&mut self) {
        self.serving.attend();
        let turn = |pacer: &mut Pacer, _: &mut Events| {
            let steps = pacer.frame(STEP);
            let is = |khz| Reading::measured(khz, Range::new(118_000.0, 137_000.0).unwrap());
            let radio = Radio {
                active: is(118_000.0),
                standby: is(121_800.0),
                ..Radio::default()
            };
            let at = steps.clone().last();
            Turn {
                clock_set: None,
                is_new_flight: false,
                steps,
                seen: at.map(|at| Talks([Message::measured(at, UnitKind::Com, 1, radio)])),
            }
        };
        self.serving.go_on(turn).unwrap();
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

/// Shows a deck that is paused for longer than a picture of a hanging one lasts, and says whether it stayed
/// lit. None when this computer kept the deck from showing in time, which says nothing of the pause.
fn stays_lit(deck: &mut Loop, screen: &cockpit_screen::Screen) -> Option<bool> {
    let begun = Instant::now();
    let mut shown = begun;
    while begun.elapsed() < cockpit_screen::STALE * 2 {
        deck.serving.attend();
        deck.serving.show(deck.begun.elapsed());
        let is_dark = matches!(screen.look(), Glass::Dark);
        if shown.elapsed() > cockpit_screen::STALE / 3 {
            return None;
        }
        if is_dark {
            return Some(false);
        }
        shown = Instant::now();
        std::thread::sleep(Duration::from_millis(20));
    }
    Some(true)
}

/// A picture whose steps stand still is taken for that of a deck that hangs, unless it is paused.
#[test]
fn a_long_pause_does_not_make_the_display_dark() {
    let mut deck = Loop::new();
    let screen = cockpit(deck.serving.address());
    deck.picture(&screen);
    let mut tries = (0..10).filter_map(|_| {
        // After a try that says nothing it may be dark. If not, the same picture stands and no new one comes.
        deck.until("the light", |_| !matches!(screen.look(), Glass::Dark));
        deck.serving.beside().pause();
        stays_lit(&mut deck, &screen)
    });
    assert_eq!(tries.next(), Some(true));
}

/// Each display has its own cockpit screen, with its own keys and its own supply.
#[test]
fn both_displays_have_pictures_and_keys_of_their_own() {
    let mut deck = Loop::new();
    let left = cockpit(deck.serving.address());
    let right = screen(deck.serving.address(), Place::RIGHT);
    deck.picture(&left);
    deck.picture(&right);
    let turn = Hand {
        place: Place::RIGHT,
        control: Control::Knob(TwoRings::Pages, Ring::Small),
        movement: Movement::Turn(2),
    };
    right.tell(FromCockpit::Hand(turn));
    deck.until("another page", |deck| {
        let running = deck.serving.beside.right();
        running.is_some_and(|running| running.unit.shown().page == "IFR/VFR Charts")
    });
    deck.picture(&right);
    assert_eq!(deck.first_label(), "CAS");
    right.tell(FromCockpit::Power(Power::Switched(false)));
    deck.until("the dark", |_| matches!(right.look(), Glass::Dark));
    assert!(!matches!(left.look(), Glass::Dark));
    assert!(matches!(
        deck.serving.picture(Display::MultiFunction),
        Shown::Dark
    ));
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
    let open = Serving::<Talks, Film>::new("0.0.0.0:0".parse().unwrap(), [Film(0), Film(0)], || {});
    assert!(matches!(
        open,
        Err(ServingError::Cockpit(CockpitError::NotLocal(_)))
    ));
}

/// A transfer key that is held when its cockpit ends is let go, and does not tune the emergency channel two
/// seconds later. With the cockpit there it does.
///
/// [2: SYS-034]
#[test]
fn a_cockpit_that_leaves_holds_no_key() {
    let press = |control| {
        FromCockpit::Hand(Hand {
            place: Place::LEFT,
            control,
            movement: Movement::Press,
        })
    };
    for leaves in [false, true] {
        let mut deck = Loop::new();
        let screen = cockpit(deck.serving.address());
        deck.picture(&screen);
        screen.tell(press(Control::Key(Key::ComTransfer)));
        // The key was heard when the one after it was.
        screen.tell(press(Control::Softkey(2)));
        let end = Instant::now() + Duration::from_secs(20);
        while deck.first_label() != "Layout" {
            assert!(Instant::now() < end, "the key does nothing");
            deck.turn();
            std::thread::sleep(Duration::from_millis(1));
        }
        let mut screen = Some(screen);
        if leaves {
            screen = None;
            while deck.serving.server.cockpit(Place::LEFT).is_some() {
                assert!(Instant::now() < end, "the cockpit does not leave");
                deck.serving.attend();
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        // Four seconds of the deck.
        let asks = (0..200).map(|_| {
            deck.turn();
            deck.serving.beside().asks().len()
        });
        assert_eq!(asks.sum::<usize>(), usize::from(!leaves), "{leaves}");
        drop(screen);
    }
}

/// What a hand does on the left display.
const fn on_the_left(control: Control, movement: Movement) -> FromCockpit {
    FromCockpit::Hand(Hand {
        place: Place::LEFT,
        control,
        movement,
    })
}

/// Nobody is told who has not asked, and nothing that does not come of a key.
#[test]
fn no_instant_is_told_without_a_wish_or_a_key() {
    let mut deck = Loop::new();
    let screen = cockpit(deck.serving.address());
    deck.picture(&screen);
    screen.tell(on_the_left(Control::Softkey(2), Movement::Press));
    let end = Instant::now() + Duration::from_secs(20);
    while deck.first_label() != "Layout" {
        assert!(Instant::now() < end, "the key does nothing");
        deck.turn();
    }
    assert_eq!(deck.serving.instants(), Vec::<String>::new());
    deck.serving.note_instants();
    for _ in 0..20 {
        deck.turn();
    }
    assert_eq!(deck.serving.instants(), Vec::<String>::new());
}

/// Presses a softkey of the left display that opens other keys. Gives the lines until its picture is sent, and
/// those of the turns right after.
fn way_of_a_key(deck: &mut Loop, screen: &cockpit_screen::Screen) -> Vec<String> {
    deck.serving.note_instants();
    screen.tell(on_the_left(Control::Softkey(2), Movement::Press));
    let end = Instant::now() + Duration::from_secs(20);
    let mut lines = Vec::new();
    while !lines
        .iter()
        .any(|line: &String| line.contains(" sent for "))
    {
        assert!(Instant::now() < end, "no picture is sent: {lines:?}");
        deck.turn();
        lines.extend(deck.serving.instants());
        drop(screen.look());
        std::thread::sleep(Duration::from_millis(2));
    }
    for _ in 0..20 {
        deck.turn();
        lines.extend(deck.serving.instants());
    }
    lines
}

/// A picture that stands is told once.
#[test]
fn a_picture_is_told_once() {
    let mut deck = Loop::new();
    let screen = cockpit(deck.serving.address());
    deck.picture(&screen);
    let lines = way_of_a_key(&mut deck, &screen);
    let ready = lines.iter().filter(|line| line.contains("read back"));
    let mut pictures: Vec<_> = ready.map(|line| line.split(' ').nth(3)).collect();
    let told = pictures.len();
    pictures.dedup();
    assert_eq!(told, pictures.len(), "{lines:?}");
}

/// Whoever asks for the first time after a picture has gone is told of it all the same.
#[test]
fn the_sending_is_noted_from_the_beginning() {
    let mut deck = Loop::new();
    let screen = cockpit(deck.serving.address());
    deck.picture(&screen);
    deck.serving.note_instants();
    screen.tell(on_the_left(Control::Softkey(2), Movement::Press));
    deck.picture(&screen);
    // The server has noted it when the next word has gone.
    let begun = Instant::now();
    deck.until("a while", |_| begun.elapsed() > Duration::from_millis(500));
    let lines = deck.serving.instants();
    assert!(
        lines.iter().any(|line| line.contains(" sent for ")),
        "{lines:?}"
    );
}

/// A key can be followed until its picture is sent, by lines with the time of the computer.
#[test]
fn whoever_measures_is_told_the_way_of_a_key() {
    let mut deck = Loop::new();
    let screen = cockpit(deck.serving.address());
    deck.picture(&screen);
    let lines = way_of_a_key(&mut deck, &screen);
    let find = |what: &str| -> (f64, String) {
        let line = lines.iter().find(|line| line.contains(what));
        let line = line.unwrap_or_else(|| panic!("{what}: {lines:?}"));
        let words: Vec<_> = line.splitn(3, ' ').collect();
        assert_eq!(words[0], "instant");
        (words[1].parse().unwrap(), words[2].to_owned())
    };
    let (heard, key) = find("heard");
    assert_eq!(key, "key Softkey(2) heard on the left display");
    let (taken, step) = find("taken");
    let step = step.split(' ').nth(1).unwrap().to_owned();
    let (begun, picture) = find(&format!("of step {step} begun for the left display"));
    let picture = picture.split(' ').nth(1).unwrap().to_owned();
    let (ready, _) = find(&format!(
        "picture {picture} of step {step} read back for the left"
    ));
    let order = [heard, taken, begun, ready];
    assert!(order.is_sorted(), "{lines:?}");
    // The lines have milliseconds with three places, which a sum of two may miss by one.
    assert!(
        ready - begun > DRAWING.as_secs_f64() * 1e3 - 0.01,
        "{lines:?}"
    );
    let (sending, _) = find("begun to send for the left display");
    let (sent, _) = find(" sent for the left display");
    assert!(ready <= sending && sending <= sent, "{lines:?}");
    assert!(
        !lines.iter().any(|line| line.contains("right")),
        "{lines:?}"
    );
}

/// Knobs are told as well, and that a key is let go is not.
#[test]
fn whoever_measures_is_told_of_a_knob() {
    let mut deck = Loop::new();
    let screen = cockpit(deck.serving.address());
    deck.picture(&screen);
    deck.serving.note_instants();
    let end = Instant::now() + Duration::from_secs(20);
    screen.tell(on_the_left(
        Control::Key(Key::NavTransfer),
        Movement::Release,
    ));
    let large = Control::Knob(TwoRings::Pages, Ring::Large);
    screen.tell(on_the_left(large, Movement::Turn(1)));
    let mut heard = Vec::new();
    while heard.is_empty() {
        assert!(Instant::now() < end, "the knob is not told");
        deck.turn();
        let told = deck.serving.instants().into_iter();
        heard.extend(told.filter(|line| line.contains("heard")));
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(heard[0].contains("Knob(Pages, Large)"), "{heard:?}");
}

/// The plugin calls for the yoke too, and is refused every second. The displays go on, and a key that is held
/// stays held.
#[test]
fn a_yoke_that_is_refused_does_not_disturb_the_displays() {
    let mut deck = Loop::new();
    let left = cockpit(deck.serving.address());
    let right = screen(deck.serving.address(), Place::RIGHT);
    deck.picture(&left);
    deck.picture(&right);
    let transfer = |movement| {
        FromCockpit::Hand(Hand {
            place: Place::LEFT,
            control: Control::Key(Key::ComTransfer),
            movement,
        })
    };
    left.tell(transfer(Movement::Press));
    let yoke = screen(deck.serving.address(), Place::YOKE);
    deck.until("the refusal", |deck| {
        deck.serving.refused == Some((Place::YOKE, Reason::NoSuchPlace))
    });
    // It calls again in this time. The deck is paused, or the key would be held for too long.
    let mut tries = (0..10).filter_map(|_| {
        deck.until("the light", |_| !matches!(left.look(), Glass::Dark));
        deck.serving.beside().pause();
        stays_lit(&mut deck, &left)
    });
    assert_eq!(tries.next(), Some(true));
    drop(tries);
    assert!(!matches!(right.look(), Glass::Dark));
    // The server lets the link of the yoke begin and closes it at once, so the yoke itself may take it for
    // there for a moment.
    drop(yoke);
    for (place, is_there) in [
        (Place::LEFT, true),
        (Place::RIGHT, true),
        (Place::YOKE, false),
    ] {
        assert_eq!(deck.serving.server.cockpit(place).is_some(), is_there);
    }
    left.tell(transfer(Movement::Release));
    deck.until("the exchange", |deck| {
        !deck.serving.beside.asks().is_empty()
    });
}
