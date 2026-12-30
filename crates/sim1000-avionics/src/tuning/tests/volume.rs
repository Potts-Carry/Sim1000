// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The knobs for the volume, their pushes, and what the deck asks of the radios for them.

use std::boxed::Box;

use avionics_base::readings::Percent;

use super::*;
use crate::radios::ComSign;

/// The deck, and four radios that do what they are told or not.
struct Listened {
    deck: Box<Deck>,
    events: Events,
    now: Time,
    /// Those to talk with, then those to navigate by.
    radios: [(UnitKind, u8, Radio); 4],
    obey: bool,
}

const COM: usize = 0;
const NAV: usize = 2;

fn volume(percent: f64) -> Reading<Percent> {
    Reading::measured(percent, Range::new(0.0, 100.0).unwrap())
}

impl Listened {
    fn new() -> Self {
        let khz = |khz| Reading::measured(khz, Range::new(100_000.0, 140_000.0).unwrap());
        let radio = |active, standby| Radio {
            active: khz(active),
            standby: khz(standby),
            volume: volume(50.0),
            squelch_off: Reading::told(false),
            ident_audio: Reading::told(false),
            ..Radio::default()
        };
        let mut flight = Self {
            deck: Box::<Deck>::default(),
            events: Events::new(),
            now: Time::START,
            radios: [
                (UnitKind::Com, 1, radio(118_000.0, 121_800.0)),
                (UnitKind::Com, 2, radio(119_000.0, 122_800.0)),
                (UnitKind::Nav, 1, radio(108_000.0, 110_500.0)),
                (UnitKind::Nav, 2, radio(109_000.0, 113_900.0)),
            ],
            obey: true,
        };
        assert_eq!(flight.work(LEFT, &[]), []);
        flight
    }

    /// Takes a step with these hands on a bezel, and says what is asked for.
    fn work(&mut self, on: Display, hands: &[Hand]) -> Vec<Listen> {
        self.now = self.now.after(STEP);
        let now = self.now;
        let radios = self
            .radios
            .map(|(kind, number, radio)| Message::measured(now, kind, number, radio));
        let readings = Readings {
            radios: &radios,
            ..Readings::NONE
        };
        let hands = hands.iter().map(|hand| deck::Hand {
            on,
            act: Act::Radios(*hand),
        });
        let hands: Vec<_> = hands.collect();
        let handed = HandedOver::new(self.events.last(), &readings);
        self.deck.step(now, handed, &hands, &EmptyNavDb).unwrap();
        assert_eq!(self.deck.asks().count(), 0, "no frequency is asked for");
        let asks: Vec<_> = self.deck.listens().collect();
        for listen in asks.iter().filter(|_| self.obey) {
            let mut radios = self.radios.iter_mut();
            let its = |(kind, number, _): &&mut (UnitKind, u8, Radio)| {
                (*kind, *number) == (listen.radio.kind, listen.radio.number)
            };
            let radio = &mut radios.find(its).unwrap().2;
            if let Some(Percent(percent)) = listen.volume {
                radio.volume = volume(percent);
            }
            if let Some(is_off) = listen.squelch_off {
                radio.squelch_off = Reading::told(is_off);
            }
            if let Some(is_heard) = listen.ident_audio {
                radio.ident_audio = Reading::told(is_heard);
            }
        }
        asks
    }

    fn wait(&mut self, time: Duration) {
        let steps = time.as_micros().div_euclid(STEP.as_micros());
        for _ in 0..steps {
            assert_eq!(self.work(LEFT, &[]), []);
        }
    }

    /// The volumes that both displays show, of the radios to talk with and of those to navigate by.
    fn shown(&self) -> [Option<u8>; 2] {
        let left = self.deck.flight_display().unwrap().unit.shown();
        let right = self.deck.multi_function_display().unwrap().unit.shown();
        let shown = [left.com_radios.volume, left.navigation_radios.volume];
        let other = [right.com_radios.volume, right.navigation_radios.volume];
        assert_eq!(shown, other, "both displays show the same");
        shown
    }

    /// The sign of each radio to talk with, and whether the letters of each to navigate by are heard.
    fn signs(&self) -> ([Option<ComSign>; 2], [bool; 2]) {
        let shown = self.deck.flight_display().unwrap().unit.shown();
        let (com, nav) = (shown.com_radios, shown.navigation_radios);
        (
            [com.first.sign, com.second.sign],
            [nav.first.heard, nav.second.heard],
        )
    }
}

fn asks(kind: UnitKind, number: u8, percent: f64) -> Listen {
    Listen {
        radio: Unit { kind, number },
        volume: Some(Percent(percent)),
        squelch_off: None,
        ident_audio: None,
    }
}

/// [2: CNS-059] [2: CNS-078] [2: CNS-203] [2: SYS-018] [2: SYS-035]
#[test]
fn the_knob_makes_the_radio_in_the_box_louder_and_the_volume_is_shown_for_two_seconds() {
    for on in [LEFT, RIGHT] {
        for (kind, unit, at) in [(Kind::Com, UnitKind::Com, 0), (Kind::Nav, UnitKind::Nav, 1)] {
            let mut flight = Listened::new();
            assert_eq!(flight.shown(), [None; 2]);
            let louder = flight.work(on, &[Hand::Volume(kind, 3)]);
            assert_eq!(louder, [asks(unit, 1, 53.0)]);
            assert_eq!(flight.shown()[at], Some(53));
            let lower = flight.work(on, &[Hand::Volume(kind, -13)]);
            assert_eq!(lower, [asks(unit, 1, 40.0)]);
            flight.wait(Duration::from_millis(1_980));
            assert_eq!(flight.shown()[at], Some(40));
            assert_eq!(flight.shown()[1 - at], None);
            flight.wait(Duration::from_millis(40));
            assert_eq!(flight.shown(), [None; 2]);
            // The other radio of the kind has a volume of its own.
            let other = flight.work(on, &[Hand::Push(kind), Hand::Volume(kind, 1)]);
            assert_eq!(other, [asks(unit, 2, 51.0)]);
        }
    }
}

/// [2: CNS-059 limit] [2: CNS-078 limit]
#[test]
fn a_volume_ends_at_nothing_and_at_all_and_is_shown_there_too() {
    let mut flight = Listened::new();
    let all = flight.work(LEFT, &[Hand::Volume(Kind::Com, 127)]);
    assert_eq!(all, [asks(UnitKind::Com, 1, 100.0)]);
    flight.wait(Duration::from_secs(3));
    assert_eq!(flight.shown(), [None; 2]);
    flight.work(LEFT, &[Hand::Volume(Kind::Com, 1)]);
    assert_eq!(flight.shown(), [Some(100), None]);
    let nothing = [
        Hand::Volume(Kind::Com, -128),
        Hand::Volume(Kind::Com, -1),
        Hand::Volume(Kind::Nav, -50),
    ];
    let quiet = [asks(UnitKind::Com, 1, 0.0), asks(UnitKind::Nav, 1, 0.0)];
    assert_eq!(flight.work(LEFT, &nothing), quiet);
    assert_eq!(flight.shown(), [Some(0); 2]);
}

/// [2: CNS-005] [2: CNS-013] [2: CNS-055] [2: CNS-075] [2: SYS-019] [2: SYS-036]
#[test]
fn a_push_switches_the_squelch_or_the_letters_and_a_turn_the_volume() {
    let mut flight = Listened::new();
    let nothing = |kind, number| Listen {
        volume: None,
        ..asks(kind, number, 0.0)
    };
    let pushes = [Hand::PushVolume(Kind::Com), Hand::PushVolume(Kind::Nav)];
    for on in [true, false, true] {
        let squelch = Listen {
            squelch_off: Some(on),
            ..nothing(UnitKind::Com, 1)
        };
        let letters = Listen {
            ident_audio: Some(on),
            ..nothing(UnitKind::Nav, 1)
        };
        assert_eq!(flight.work(RIGHT, &pushes), [squelch, letters]);
        let sign = on.then_some(ComSign::SquelchOff);
        assert_eq!(flight.signs(), ([sign, None], [on, false]));
        // The volume stays where it is, and is not shown.
        assert_eq!(flight.shown(), [None; 2]);
        flight.wait(Duration::from_secs(1));
        assert_eq!(flight.signs(), ([sign, None], [on, false]));
    }
    let turns = [Hand::Volume(Kind::Com, 1), Hand::Volume(Kind::Nav, 2)];
    let both = [asks(UnitKind::Com, 1, 51.0), asks(UnitKind::Nav, 1, 52.0)];
    assert_eq!(flight.work(LEFT, &turns), both);
}

/// [2: CNS-076]
#[test]
fn both_radios_are_heard_after_two_changes_of_the_box() {
    let mut flight = Listened::new();
    let (push, change) = (Hand::PushVolume(Kind::Nav), Hand::Push(Kind::Nav));
    flight.work(LEFT, &[push]);
    assert_eq!(flight.signs().1, [true, false]);
    flight.work(LEFT, &[change]);
    assert_eq!(flight.signs().1, [true, false]);
    flight.work(LEFT, &[push]);
    assert_eq!(flight.signs().1, [true, true]);
    flight.work(LEFT, &[change, push]);
    assert_eq!(flight.signs().1, [false, true]);
}

/// [2: CNS-203 failure] [2: CNS-203 invalid]
#[test]
fn what_a_radio_does_not_do_is_shown_for_a_second_and_what_it_does_not_tell_is_not_asked_for() {
    let mut flight = Listened::new();
    flight.obey = false;
    let pushes = [
        Hand::PushVolume(Kind::Com),
        Hand::PushVolume(Kind::Nav),
        Hand::Volume(Kind::Com, 5),
    ];
    // The push and the turn of one knob in one step are asked for together.
    let com = Listen {
        squelch_off: Some(true),
        ..asks(UnitKind::Com, 1, 55.0)
    };
    let nav = Listen {
        volume: None,
        ident_audio: Some(true),
        ..asks(UnitKind::Nav, 1, 0.0)
    };
    assert_eq!(flight.work(LEFT, &pushes), [com, nav]);
    flight.wait(Duration::from_millis(980));
    assert_eq!(flight.shown(), [Some(55), None]);
    assert_eq!(
        flight.signs(),
        ([Some(ComSign::SquelchOff), None], [true, false])
    );
    flight.wait(Duration::from_millis(40));
    assert_eq!(flight.shown(), [Some(50), None]);
    assert_eq!(flight.signs(), ([None; 2], [false; 2]));

    for silent in [Radio::default(), {
        let mut failed = Listened::new().radios[COM].2;
        failed.volume = Reading::failed(avionics_base::readings::Failure::Told);
        failed.squelch_off = Reading::no_data();
        failed.ident_audio = Reading::no_data();
        failed
    }] {
        let mut flight = Listened::new();
        flight.radios[COM].2 = silent;
        flight.radios[NAV].2 = silent;
        assert_eq!(flight.work(LEFT, &pushes), []);
        assert_eq!(flight.work(LEFT, &[Hand::Volume(Kind::Nav, -5)]), []);
        assert_eq!(flight.shown(), [None; 2]);
        assert_eq!(flight.signs(), ([None; 2], [false; 2]));
    }
}

/// A radio that turns its volume and leaves its squelch as it is.
///
/// [2: CNS-203 failure] [2: CNS-203 limit]
#[test]
fn a_push_that_nothing_comes_of_is_not_shown_longer_because_the_volume_is_turned() {
    let mut flight = Listened::new();
    flight.obey = false;
    flight.work(LEFT, &[Hand::PushVolume(Kind::Com)]);
    assert_eq!(flight.signs().0, [Some(ComSign::SquelchOff), None]);
    for _ in 0..3 {
        flight.work(LEFT, &[Hand::Volume(Kind::Com, 1)]);
        flight.wait(Duration::from_millis(400));
    }
    assert_eq!(flight.signs().0, [None; 2]);
    assert_eq!(flight.shown(), [Some(53), None]);
}

/// Each waits for its own answer in the other way too, and the letters as the squelch.
///
/// [2: CNS-203 failure] [2: CNS-203 limit]
#[test]
fn a_volume_that_nothing_comes_of_is_not_shown_longer_because_the_knob_is_pushed() {
    let mut flight = Listened::new();
    flight.obey = false;
    flight.work(LEFT, &[Hand::Volume(Kind::Com, 5)]);
    flight.work(LEFT, &[Hand::PushVolume(Kind::Nav)]);
    for _ in 0..3 {
        flight.work(LEFT, &[Hand::PushVolume(Kind::Com)]);
        flight.work(LEFT, &[Hand::Volume(Kind::Nav, 1)]);
        flight.wait(Duration::from_millis(400));
    }
    // It goes back to what the radio says, and is shown for that.
    assert_eq!(flight.shown()[0], Some(50));
    assert_eq!(flight.signs().1, [false; 2]);
}

/// What the radio has done is held only while an older answer may be on its way, and not for the rest of the second:
/// another hand in the cockpit may turn the volume too.
///
/// [2: CNS-203 normal]
#[test]
fn a_radio_that_has_answered_is_soon_believed_again() {
    let mut flight = Listened::new();
    flight.work(LEFT, &[Hand::Volume(Kind::Com, 5)]);
    flight.wait(ON_ITS_WAY);
    flight.radios[COM].2.volume = volume(20.0);
    flight.wait(STEP);
    assert_eq!(flight.shown(), [Some(20), None]);
}

/// Fast clicks do not begin again at a volume that the radio has not left yet.
#[test]
fn a_knob_goes_on_from_what_it_has_asked_for() {
    let mut flight = Listened::new();
    flight.obey = false;
    for to in [51.0, 52.0, 53.0] {
        let asked = flight.work(LEFT, &[Hand::Volume(Kind::Com, 1)]);
        assert_eq!(asked, [asks(UnitKind::Com, 1, to)]);
    }
    // What was asked for before an event does not come after it.
    let event = flight
        .events
        .happen(flight.now, Of::Deck, Happening::Rewind);
    flight.deck.hear(&event).unwrap();
    assert_eq!(flight.deck.listens().count(), 0);
    assert_eq!(flight.work(LEFT, &[]), []);
    assert_eq!(flight.shown(), [None; 2]);
    let asked = flight.work(LEFT, &[Hand::Volume(Kind::Com, 1)]);
    assert_eq!(asked, [asks(UnitKind::Com, 1, 51.0)]);
}
