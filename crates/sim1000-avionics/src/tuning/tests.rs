// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use avionics_base::readings::{Display as Supply, Message, Radio, Range, Reading, Volts};
use avionics_base::step::{Events, HandedOver, Happening, Of};
use avionics_base::time::STEP;
use std::vec::Vec;

use super::*;
use crate::deck::{self, Deck};
use crate::radios::Frequencies;
use crate::unit::Act;

const LEFT: Display = Display::Flight;
const RIGHT: Display = Display::MultiFunction;

/// A radio as it is: its kind and number, the active and the standby frequency.
type Set = (UnitKind, u8, [u32; 2]);

/// What one is asked for, in the same order.
type Asked = (UnitKind, u8, [Option<u32>; 2]);

/// The deck, and radios that do what they are told or not.
struct Flight {
    deck: Deck,
    events: Events,
    now: Time,
    radios: [Set; 4],
    /// What the displays have for a supply, from the left.
    volts: [f64; 2],
    /// Whether the radios say anything.
    speak: bool,
}

impl Flight {
    fn new() -> Self {
        let mut flight = Self {
            deck: Deck::default(),
            events: Events::new(),
            now: Time::START,
            radios: [
                (UnitKind::Com, 1, [118_000, 121_800]),
                (UnitKind::Com, 2, [119_000, 122_800]),
                (UnitKind::Nav, 1, [108_000, 110_500]),
                (UnitKind::Nav, 2, [109_000, 113_900]),
            ],
            volts: [28.0; 2],
            speak: true,
        };
        assert_eq!(flight.work(LEFT, &[]), []);
        flight
    }

    /// Takes a step with these hands on a bezel, and says what is asked for.
    fn work(&mut self, on: Display, hands: &[Hand]) -> Vec<Asked> {
        self.now = self.now.after(STEP);
        let now = self.now;
        let is = |khz: u32| {
            let range = Range::new(100_000.0, 140_000.0).unwrap();
            Reading::measured(f64::from(khz), range)
        };
        let radios = self.radios.map(|(kind, number, [active, standby])| {
            let (active, standby) = (is(active), is(standby));
            Message::measured(now, kind, number, Radio { active, standby })
        });
        let supplies = [(1, self.volts[0]), (2, self.volts[1])].map(|(number, volts)| {
            let supply = Reading::<Volts>::measured(volts, Range::new(0.0, 40.0).unwrap());
            let supply = Supply {
                supply,
                ..Supply::default()
            };
            Message::measured(now, UnitKind::Display, number, supply)
        });
        let readings = Readings {
            radios: if self.speak { &radios } else { &[] },
            displays: &supplies,
            ..Readings::NONE
        };
        let hands: Vec<_> = hands
            .iter()
            .map(|hand| {
                let act = Act::Radios(*hand);
                deck::Hand { on, act }
            })
            .collect();
        let handed = HandedOver::new(self.events.last(), &readings);
        self.deck.step(now, handed, &hands).unwrap();
        let khz = |khz: Option<Kilohertz>| khz.map(|khz| khz.0 as u32);
        let asks = self.deck.asks();
        let asks = asks.map(|tune| {
            let Unit { kind, number } = tune.radio;
            (kind, number, [khz(tune.active), khz(tune.standby)])
        });
        asks.collect()
    }

    /// Takes as many steps as there are in this time, with nobody at the knobs.
    fn wait(&mut self, time: Duration) -> Vec<Asked> {
        let steps = time.as_micros().div_euclid(STEP.as_micros());
        (0..steps).flat_map(|_| self.work(LEFT, &[])).collect()
    }

    /// Lets the radios do what they are asked for.
    fn obey(&mut self, asks: &[Asked]) {
        for (kind, number, [active, standby]) in asks {
            let mut radios = self.radios.iter_mut();
            let radio = radios.find(|(its, one, _)| its == kind && one == number);
            let has = &mut radio.unwrap().2;
            *has = [active.unwrap_or(has[0]), standby.unwrap_or(has[1])];
        }
    }

    /// The first radio to talk with, as the left display shows it.
    fn com(&self) -> Option<Frequencies> {
        let unit = self.deck.flight_display().unwrap().unit;
        unit.shown().com_radios.first.frequencies
    }
}

fn on(active: u32, standby: u32) -> Option<Frequencies> {
    Some(Frequencies { active, standby })
}

/// [2: SYS-021 normal] [2: SYS-030 normal] [2: CNS-007] [2: CNS-011]
#[test]
fn the_large_ring_turns_megahertz_and_the_small_one_channels() {
    for (hand, asked) in [
        (Hand::Large(Kind::Com, 1), (UnitKind::Com, 122_800)),
        (Hand::Small(Kind::Com, -1), (UnitKind::Com, 121_775)),
        (Hand::Large(Kind::Nav, -1), (UnitKind::Nav, 109_500)),
        (Hand::Small(Kind::Nav, 1), (UnitKind::Nav, 110_550)),
    ] {
        let (kind, standby) = asked;
        let asks = Flight::new().work(LEFT, &[hand]);
        assert_eq!(asks, [(kind, 1, [None, Some(standby)])], "{hand:?}");
    }
}

/// [2: SYS-030 limit] [2: CNS-057] [2: SYS-021 limit]
#[test]
fn at_an_end_a_ring_goes_round() {
    let mut flight = Flight::new();
    flight.radios[0].2[1] = 136_975;
    flight.radios[2].2[1] = 108_000;
    let hands = [
        Hand::Large(Kind::Com, 1),
        Hand::Small(Kind::Com, 1),
        Hand::Large(Kind::Nav, -1),
        Hand::Small(Kind::Nav, -1),
    ];
    let asks = flight.work(LEFT, &hands);
    let expected = [
        (UnitKind::Com, 1, [None, Some(118_000)]),
        (UnitKind::Nav, 1, [None, Some(117_950)]),
    ];
    assert_eq!(asks, expected);
}

/// [2: SYS-022] [2: SYS-031] [2: CNS-051] [2: CNS-053]
#[test]
fn a_push_moves_the_box_to_the_other_radio_on_both_displays() {
    let mut flight = Flight::new();
    assert_eq!(flight.work(RIGHT, &[Hand::Push(Kind::Com)]), []);
    let left = flight.deck.flight_display().unwrap().unit.shown();
    assert_eq!(left.com_radios.tuned, Which::Second);
    assert_eq!(left.navigation_radios.tuned, Which::First);
    let right = flight.deck.multi_function_display().unwrap().unit.shown();
    assert_eq!(right.com_radios.tuned, Which::Second);
    let asks = flight.work(LEFT, &[Hand::Large(Kind::Com, 1), Hand::Push(Kind::Nav)]);
    assert_eq!(asks, [(UnitKind::Com, 2, [None, Some(123_800)])]);
    let asks = flight.work(LEFT, &[Hand::Push(Kind::Com), Hand::Small(Kind::Nav, 1)]);
    assert_eq!(asks, [(UnitKind::Nav, 2, [None, Some(113_950)])]);
    let left = flight.deck.flight_display().unwrap().unit.shown();
    assert_eq!(left.com_radios.tuned, Which::First);
}

/// Ten fast clicks end ten steps on, though the radio has said nothing new between them.
#[test]
fn it_goes_on_from_what_it_has_asked_for() {
    let mut flight = Flight::new();
    for click in 1..=10 {
        let asks = flight.work(LEFT, &[Hand::Small(Kind::Com, 1)]);
        let standby = 121_000 + (800 + 25 * click) % 1_000;
        assert_eq!(asks, [(UnitKind::Com, 1, [None, Some(standby)])]);
    }
    assert_eq!(flight.com(), on(118_000, 121_050));
}

/// The radio answers with a click that is no longer the last one.
#[test]
fn a_late_answer_does_not_take_a_click_back() {
    let mut flight = Flight::new();
    let first = flight.work(LEFT, &[Hand::Small(Kind::Com, 1)]);
    let back = flight.work(LEFT, &[Hand::Small(Kind::Com, -1)]);
    // What it has said all along is what was asked for last, but the first is still on its way.
    assert_eq!(flight.work(LEFT, &[]), []);
    flight.obey(&first);
    assert_eq!(flight.work(LEFT, &[]), []);
    assert_eq!(flight.com(), on(118_000, 121_800));
    flight.obey(&back);
    flight.wait(Duration::from_millis(500));
    // Then the radio is heard again, whoever tunes it.
    flight.radios[0].2 = [118_300, 119_900];
    flight.work(LEFT, &[]);
    assert_eq!(flight.com(), on(118_300, 119_900));
}

/// [2: SYS-020 failure] [2: SYS-033 failure]
#[test]
fn what_a_radio_does_not_take_is_shown_for_a_second_and_not_asked_again() {
    let mut flight = Flight::new();
    flight.work(LEFT, &[Hand::Press(Kind::Com), Hand::Release(Kind::Com)]);
    assert_eq!(flight.com(), on(121_800, 118_000));
    assert_eq!(flight.wait(Duration::from_millis(980)), []);
    assert_eq!(flight.com(), on(121_800, 118_000));
    assert_eq!(flight.wait(Duration::from_millis(20)), []);
    assert_eq!(flight.com(), on(118_000, 121_800));
}

/// [2: SYS-020 normal] [2: SYS-033 normal] [2: CNS-006] [2: CNS-012 normal] [2: SYS-073]
#[test]
fn a_transfer_key_changes_both_places_once() {
    let mut flight = Flight::new();
    let asks = flight.work(RIGHT, &[Hand::Press(Kind::Nav)]);
    let changed = [Some(110_500), Some(108_000)];
    assert_eq!(asks, [(UnitKind::Nav, 1, changed)]);
    flight.obey(&asks);
    assert_eq!(flight.work(RIGHT, &[Hand::Release(Kind::Nav)]), []);
    // The other one waits for the release.
    assert_eq!(flight.work(RIGHT, &[Hand::Press(Kind::Com)]), []);
    assert_eq!(flight.wait(Duration::from_millis(1_900)), []);
    let asks = flight.work(RIGHT, &[Hand::Release(Kind::Com)]);
    let changed = [Some(121_800), Some(118_000)];
    assert_eq!(asks, [(UnitKind::Com, 1, changed)]);
    flight.obey(&asks);
    assert_eq!(flight.work(RIGHT, &[Hand::Release(Kind::Com)]), []);
    assert_eq!(flight.wait(Duration::from_secs(3)), []);
    assert_eq!(flight.com(), on(121_800, 118_000));
}

/// Each radio has its own turn, and the other one of its kind is not touched.
///
/// [2: SYS-020 normal] [2: SYS-033 normal]
#[test]
fn a_transfer_key_changes_the_radio_with_the_box() {
    let mut flight = Flight::new();
    let hands = [
        Hand::Push(Kind::Nav),
        Hand::Press(Kind::Nav),
        Hand::Push(Kind::Com),
        Hand::Press(Kind::Com),
        Hand::Release(Kind::Com),
    ];
    let asks = flight.work(LEFT, &hands);
    let [_, com, _, nav] = flight.radios.map(|(kind, number, [active, standby])| {
        (kind, number, [Some(standby), Some(active)])
    });
    assert_eq!([com.1, nav.1], [2, 2]);
    assert_eq!(asks, [com, nav]);
}

/// [2: SYS-034] [2: CNS-012 limit] [2: CNS-070]
#[test]
fn the_key_held_for_two_seconds_tunes_the_emergency_channel() {
    let mut flight = Flight::new();
    flight.work(LEFT, &[Hand::Press(Kind::Com)]);
    assert_eq!(flight.wait(Duration::from_millis(1_980)), []);
    let asks = flight.work(LEFT, &[]);
    assert_eq!(asks, [(UnitKind::Com, 1, [Some(121_500), None])]);
    flight.obey(&asks);
    assert_eq!(flight.wait(Duration::from_secs(3)), []);
    assert_eq!(flight.work(LEFT, &[Hand::Release(Kind::Com)]), []);
    assert_eq!(flight.com(), on(121_500, 121_800));
}

/// A key that nobody holds any more does not tune the emergency channel.
#[test]
fn a_key_is_let_go_with_its_cockpit_its_power_and_its_flight() {
    let held = || {
        let mut flight = Flight::new();
        flight.work(RIGHT, &[Hand::Press(Kind::Com)]);
        flight
    };
    let long = Duration::from_secs(3);
    let mut gone = held();
    assert_eq!(gone.work(RIGHT, &[Hand::Gone]), []);
    assert_eq!(gone.wait(long), []);
    let mut dark = held();
    dark.volts = [28.0, 0.0];
    assert_eq!(dark.wait(long), []);
    // The one on the other display is another key.
    let mut other = held();
    assert_eq!(
        other.work(LEFT, &[Hand::Release(Kind::Com), Hand::Gone]),
        []
    );
    assert_eq!(other.wait(long).len(), 1);
}

/// [2: SYS-021 failure] [2: SYS-030 failure]
#[test]
fn a_radio_that_says_nothing_is_not_tuned() {
    let mut flight = Flight::new();
    flight.speak = false;
    let hands = [
        Hand::Large(Kind::Com, 1),
        Hand::Small(Kind::Nav, 1),
        Hand::Press(Kind::Nav),
        Hand::Press(Kind::Com),
        Hand::Release(Kind::Com),
        Hand::Push(Kind::Com),
    ];
    assert_eq!(flight.work(LEFT, &hands), []);
    let shown = flight.deck.flight_display().unwrap().unit.shown();
    assert_eq!(shown.com_radios.tuned, Which::Second);
    assert_eq!(shown.com_radios.first.frequencies, None);
    // What was asked for before is not there when it speaks again.
    let mut flight = Flight::new();
    flight.work(LEFT, &[Hand::Large(Kind::Com, 1)]);
    flight.speak = false;
    flight.work(LEFT, &[]);
    flight.speak = true;
    flight.work(LEFT, &[]);
    assert_eq!(flight.com(), on(118_000, 121_800));
}

/// [2: SYS-073 failure]
#[test]
fn a_display_without_power_does_not_stop_the_other_one() {
    let up = [Hand::Large(Kind::Com, 1)];
    for (volts, dark, bright) in [([0.0, 28.0], LEFT, RIGHT), ([28.0, 0.0], RIGHT, LEFT)] {
        let mut flight = Flight::new();
        flight.volts = volts;
        assert_eq!(flight.work(dark, &up), []);
        assert_eq!(flight.work(bright, &up).len(), 1);
    }
}

/// Nothing that was asked for goes over into another flight.
#[test]
fn an_event_ends_what_was_asked_for() {
    for what in [Happening::ClockSet, Happening::Rewind] {
        let mut flight = Flight::new();
        flight.work(LEFT, &[Hand::Large(Kind::Com, 1), Hand::Press(Kind::Com)]);
        assert_eq!(flight.deck.asks().count(), 1);
        let event = flight.events.happen(flight.now, Of::Deck, what);
        flight.deck.hear(&event).unwrap();
        assert_eq!(flight.deck.asks().count(), 0, "{what:?}");
        assert_eq!(flight.work(LEFT, &[]), []);
        assert_eq!(flight.com(), on(118_000, 121_800), "{what:?}");
        assert_eq!(flight.wait(Duration::from_secs(3)), []);
    }
}

/// Only a hand on a knob or a key makes the deck ask.
#[test]
fn a_flight_without_a_hand_on_the_radios_asks_for_nothing() {
    let mut flight = Flight::new();
    for second in 0..60 {
        flight.radios[0].2 = [118_000 + second * 25, 119_000 + second * 25];
        flight.speak = second % 7 != 0;
        flight.volts = [f64::from(second % 5) * 7.0, 28.0];
        assert_eq!(flight.wait(Duration::from_secs(1)), []);
    }
}

/// A radio may have a channel between those that the knob knows, and says a little more or less.
#[test]
fn a_frequency_is_named_by_whole_kilohertz() {
    let radio = |standby| Radio {
        active: Reading::measured(118_004.999_9, Range::new(1.0, 200_000.0).unwrap()),
        standby,
    };
    let standby = Reading::measured(117_000.000_1, Range::new(1.0, 200_000.0).unwrap());
    assert_eq!(Frequencies::of(&radio(standby)), on(118_005, 117_000));
    assert_eq!(Frequencies::of(&radio(Reading::no_data())), None);
}
