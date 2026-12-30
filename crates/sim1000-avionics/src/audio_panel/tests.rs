// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use avionics_base::cause::FaultKind;
use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{
    Display as Supply, Markers, Message, Percent, Radio, Range, Report, Volts,
};
use avionics_base::step::{Events, HandedOver, Happening, Of};
use avionics_base::time::STEP;
use std::boxed::Box;
use std::vec::Vec;

use super::lamps::{Colour, Lamp, Light};
use super::*;
use crate::deck::{self, Deck};
use crate::softkeys::Display;
use crate::unit::Act;

mod displays;
mod hearing;
mod knob;
mod marker;
mod power;
mod recorder;
mod talking;

pub(super) const FIRST: Which = Which::First;
pub(super) const SECOND: Which = Which::Second;
pub(super) const WHITE: Option<Light> = Some(Light {
    colour: Colour::White,
    flashes: false,
});
pub(super) const BLUE: Option<Light> = Some(Light {
    colour: Colour::Blue,
    flashes: false,
});
pub(super) const FLASHES: Option<Light> = Some(Light {
    colour: Colour::White,
    flashes: true,
});
pub(super) const FLASHES_BLUE: Option<Light> = Some(Light {
    colour: Colour::Blue,
    flashes: true,
});

/// The deck in its cockpit, with what the units say.
struct Cockpit {
    deck: Box<Deck>,
    events: Events,
    now: Time,
    /// The radios to talk with. None: such a one says nothing.
    coms: [Option<Radio>; 2],
    navs: [Radio; 2],
    /// The marker beacon that is received.
    marker: Option<Marker>,
    /// What the displays have for a supply.
    displays: f64,
    /// What the audio panel has for one. None: nobody says it.
    panel: Option<f64>,
    /// What the audio panel reports of itself.
    fault: Option<FaultKind>,
}

fn is(value: f64) -> Reading<Volts> {
    Reading::measured(value, Range::new(0.0, 40.0).unwrap())
}

impl Cockpit {
    fn new() -> Self {
        let khz = Range::new(100_000.0, 140_000.0).unwrap();
        let tuned = |khz_active: f64| Radio {
            active: Reading::measured(khz_active, khz),
            standby: Reading::measured(khz_active, khz),
            volume: Reading::<Percent>::measured(50.0, Range::new(0.0, 100.0).unwrap()),
            ..Radio::default()
        };
        let mut cockpit = Self {
            deck: Box::default(),
            events: Events::new(),
            now: Time::START,
            coms: [Some(tuned(118_000.0)), Some(tuned(119_000.0))],
            navs: [tuned(108_000.0), tuned(109_000.0)],
            marker: None,
            displays: 28.0,
            panel: None,
            fault: None,
        };
        cockpit.go(&[]);
        cockpit
    }

    /// One with both displays lit, and one with both of them dark: the panel does not need them.
    fn each() -> [Self; 2] {
        let mut dark = Self::new();
        dark.displays = 0.0;
        dark.go(&[]);
        assert!(
            Display::ALL
                .iter()
                .all(|it| dark.deck.screen(*it).is_none())
        );
        [Self::new(), dark]
    }

    /// Takes a step in which these hands do something on the panel.
    fn go(&mut self, hands: &[Hand]) {
        let acts: Vec<_> = hands.iter().copied().map(Act::Audio).collect();
        self.step(&acts);
    }

    /// Takes a step in which the crew does this, on the flight display where it is not on the panel.
    fn step(&mut self, acts: &[Act]) {
        self.now = self.now.after(STEP);
        let now = self.now;
        let com = |(number, com): (u8, Option<Radio>)| {
            com.map(|com| Message::measured(now, UnitKind::Com, number, com))
        };
        let nav = |(number, nav)| Message::measured(now, UnitKind::Nav, number, nav);
        let [first, second] = self.coms;
        let coms = [(1, first), (2, second)].into_iter().filter_map(com);
        let [first, second] = self.navs;
        let radios: Vec<_> = coms.chain([(1, first), (2, second)].map(nav)).collect();
        let hears = |marker| Reading::told(self.marker == Some(marker));
        let markers = Markers {
            is_on: Reading::told(true),
            outer: hears(Marker::Outer),
            middle: hears(Marker::Middle),
            inner: hears(Marker::Inner),
        };
        let supply = |kind, number, volts| {
            let supply = Supply {
                supply: is(volts),
                ..Supply::default()
            };
            Message::measured(now, kind, number, supply)
        };
        let displays = [1, 2].map(|number| supply(UnitKind::Display, number, self.displays));
        let panel = self
            .panel
            .map(|volts| supply(UnitKind::AudioPanel, 1, volts));
        let supplies: Vec<_> = displays.into_iter().chain(panel).collect();
        let fault = self.fault.map(|fault| {
            let report = Report {
                fault: Reading::told(fault),
            };
            Message::measured(now, UnitKind::AudioPanel, 1, report)
        });
        let readings = Readings {
            radios: &radios,
            markers: &[Message::measured(now, UnitKind::MarkerReceiver, 1, markers)],
            displays: &supplies,
            faults: fault.as_slice(),
            ..Readings::NONE
        };
        let hands: Vec<_> = acts
            .iter()
            .map(|act| deck::Hand {
                on: Display::Flight,
                act: *act,
            })
            .collect();
        let handed = HandedOver::new(self.events.last(), &readings);
        self.deck.step(now, handed, &hands, &EmptyNavDb).unwrap();
    }

    /// Presses this key and lets it go in the next step.
    fn press(&mut self, key: Key) {
        self.go(&[Hand::Press(key)]);
        self.go(&[Hand::Release(key)]);
    }

    /// Goes on for so long with nobody at the panel.
    fn wait(&mut self, time: Duration) {
        let until = self.now.after(time);
        while self.now < until {
            self.go(&[]);
        }
    }

    /// Holds this key for so long and lets it go.
    fn hold(&mut self, key: Key, time: Duration) {
        self.go(&[Hand::Press(key)]);
        self.wait(time);
        self.go(&[Hand::Release(key)]);
    }

    fn com(&mut self, which: Which) -> &mut Radio {
        one_of(&mut self.coms, which).as_mut().unwrap()
    }

    fn panel(&self) -> &AudioPanel {
        self.deck.audio_panel()
    }

    fn light(&self, lamp: Lamp) -> Option<Light> {
        self.panel().light(lamp)
    }

    /// The lamps that are lit, in the order of the panel.
    fn lit(&self) -> Vec<Lamp> {
        let lamps = Lamp::ALL.into_iter();
        lamps.filter(|lamp| self.light(*lamp).is_some()).collect()
    }
}

const PILOT: Position = Position::Pilot;
const COPILOT: Position = Position::Copilot;
const PASSENGERS: Position = Position::Passengers;

/// What is lit when nobody has touched the panel yet.
const AT_FIRST: [Lamp; 7] = [
    Lamp::Talk(FIRST),
    Lamp::Intercom(PILOT),
    Lamp::Intercom(COPILOT),
    Lamp::Intercom(PASSENGERS),
    Lamp::Speaker,
    Lamp::HearCom(FIRST),
    Lamp::Volume,
];

/// [2: CNS-017] [2: CNS-028] [2: CNS-029] [2: CNS-030] [2: CNS-037]
#[test]
fn the_lamp_of_each_key_is_lit_while_its_function_is_on() {
    for mut cockpit in Cockpit::each() {
        assert_eq!(cockpit.lit(), AT_FIRST);
        for (key, lamp) in [
            (Key::HearCom(FIRST), Lamp::HearCom(FIRST)),
            (Key::HearCom(SECOND), Lamp::HearCom(SECOND)),
            (Key::HearNav(FIRST), Lamp::HearNav(FIRST)),
            (Key::HearNav(SECOND), Lamp::HearNav(SECOND)),
            (Key::Intercom(PILOT), Lamp::Intercom(PILOT)),
            (Key::Intercom(COPILOT), Lamp::Intercom(COPILOT)),
            (Key::Intercom(PASSENGERS), Lamp::Intercom(PASSENGERS)),
            (Key::Speaker, Lamp::Speaker),
            (Key::Marker, Lamp::Marker),
            (Key::Sensitivity, Lamp::Sensitivity),
            (Key::ManualSquelch, Lamp::ManualSquelch),
        ] {
            let before = cockpit.lit();
            let was = cockpit.light(lamp);
            cockpit.press(key);
            let now = if was.is_some() { None } else { WHITE };
            assert_eq!(cockpit.light(lamp), now, "{key:?}");
            // No other lamp has changed.
            let others =
                |lit: Vec<Lamp>| lit.into_iter().filter(|it| *it != lamp).collect::<Vec<_>>();
            assert_eq!(others(cockpit.lit()), others(before.clone()), "{key:?}");
            cockpit.press(key);
            assert_eq!(cockpit.light(lamp), was, "{key:?}");
        }
        assert_eq!(cockpit.lit(), AT_FIRST);
        // The key of the pilot has a second thing to do when it is held, and does not do the first one then.
        assert!(!cockpit.panel().records_to_device());
        cockpit.hold(Key::Intercom(PILOT), HELD);
        assert!(cockpit.panel().records_to_device());
        assert_eq!(cockpit.lit(), AT_FIRST);
        cockpit.hold(Key::Intercom(PILOT), HELD);
        assert!(!cockpit.panel().records_to_device());
    }
}

/// [2: CNS-023]
#[test]
fn the_keys_of_the_auxiliary_radio_do_nothing() {
    for mut cockpit in Cockpit::each() {
        for key in [Key::TalkAuxiliary, Key::HearAuxiliary] {
            cockpit.press(key);
            assert_eq!(cockpit.lit(), AT_FIRST);
            assert_eq!(cockpit.panel().talks_on(), [true, false]);
        }
    }
}

/// [2: CNS-031] [2: CNS-032] [2: CNS-033] [2: CNS-034]
#[test]
fn a_source_goes_from_off_over_its_wire_to_the_wireless_device_which_plays_for_one() {
    const ALL: [Extra; 3] = [Extra::Telephone, Extra::Music1, Extra::Music2];
    for mut cockpit in Cockpit::each() {
        for extra in ALL {
            let lamp = Lamp::Extra(extra);
            for light in [None, WHITE, BLUE, None] {
                assert_eq!(cockpit.light(lamp), light, "{extra:?}");
                cockpit.press(Key::Extra(extra));
            }
            // It was one press too many, and two take it back over the wireless one.
            cockpit.press(Key::Extra(extra));
            assert_eq!(cockpit.light(lamp), BLUE);
            for other in ALL.into_iter().filter(|other| *other != extra) {
                for light in [None, WHITE, None, WHITE] {
                    assert_eq!(cockpit.light(Lamp::Extra(other)), light, "{other:?}");
                    cockpit.press(Key::Extra(other));
                }
                assert_eq!(cockpit.light(Lamp::Extra(other)), None);
            }
            assert_eq!(cockpit.light(lamp), BLUE);
            assert_eq!(cockpit.panel().input(extra), Input::Wireless);
            cockpit.press(Key::Extra(extra));
            assert_eq!(cockpit.light(lamp), None);
        }
    }
}

/// [2: CNS-035] [2: CNS-207]
#[test]
fn the_key_of_the_speaker_works_that_and_held_it_lets_the_crew_talk_to_the_passengers() {
    for mut cockpit in Cockpit::each() {
        // Two seconds less a step are a short press.
        cockpit.hold(Key::Speaker, HELD - STEP * 2);
        assert_eq!(cockpit.light(Lamp::Speaker), None);
        assert_eq!(cockpit.light(Lamp::Address), None);
        // The mode comes while the key is still held, and the speaker stays as it was.
        cockpit.go(&[Hand::Press(Key::Speaker)]);
        cockpit.wait(HELD - STEP);
        assert_eq!(cockpit.light(Lamp::Address), None);
        cockpit.go(&[]);
        assert_eq!(cockpit.light(Lamp::Address), WHITE);
        cockpit.wait(HELD * 2);
        assert_eq!(cockpit.light(Lamp::Address), WHITE);
        cockpit.go(&[Hand::Release(Key::Speaker)]);
        assert_eq!(cockpit.light(Lamp::Speaker), None);
        // The lamp flashes while somebody talks.
        for seat in [Seat::Pilot, Seat::Copilot] {
            cockpit.go(&[Hand::Talk(seat)]);
            assert_eq!(cockpit.light(Lamp::Address), FLASHES, "{seat:?}");
            assert!(cockpit.panel().addresses(seat));
            cockpit.go(&[Hand::Hush(seat)]);
            assert_eq!(cockpit.light(Lamp::Address), WHITE);
        }
        // The microphones are not on a radio meanwhile. Which one gets them afterwards can be chosen.
        let microphones = [Lamp::Talk(FIRST), Lamp::Talk(SECOND)];
        assert_eq!(microphones.map(|lamp| cockpit.light(lamp)), [None; 2]);
        assert_eq!(cockpit.panel().talks_on(), [false; 2]);
        cockpit.press(Key::Talk(SECOND));
        assert_eq!(microphones.map(|lamp| cockpit.light(lamp)), [None; 2]);
        // A short press works the speaker, and a long one ends the mode.
        cockpit.press(Key::Speaker);
        assert_eq!(cockpit.light(Lamp::Speaker), WHITE);
        assert_eq!(cockpit.light(Lamp::Address), WHITE);
        cockpit.hold(Key::Speaker, HELD);
        assert_eq!(cockpit.light(Lamp::Address), None);
        // The intercom of the pilot has the other key that waits for its release.
        for (time, light, records) in [(HELD - STEP * 2, None, false), (HELD, None, true)] {
            cockpit.hold(Key::Intercom(PILOT), time);
            assert_eq!(cockpit.light(Lamp::Intercom(PILOT)), light);
            assert_eq!(cockpit.panel().records_to_device(), records);
        }
        assert_eq!(microphones.map(|lamp| cockpit.light(lamp)), [None, WHITE]);
        assert_eq!(cockpit.panel().talks_on(), [false, true]);
    }
}

/// [2: CNS-213]
#[test]
fn what_flashes_is_lit_for_half_a_second_and_dark_for_another() {
    for mut cockpit in Cockpit::each() {
        cockpit.go(&[Hand::Talk(Seat::Pilot)]);
        let is_lit = |cockpit: &Cockpit, brightness, lamp| {
            let lamps = cockpit.panel().lamps(brightness);
            lamps.brightness(lamp)
        };
        let mut lit = Vec::new();
        for _ in 0..150 {
            lit.push(is_lit(&cockpit, 0.5, Lamp::Talk(FIRST)));
            // One that does not flash stays.
            assert_eq!(is_lit(&cockpit, 0.5, Lamp::Speaker), 0.5);
            assert_eq!(is_lit(&cockpit, 0.5, Lamp::Marker), 0.0);
            cockpit.go(&[]);
        }
        let runs: Vec<_> = lit.chunk_by(|one, next| one == next).collect();
        let whole = &runs[1..runs.len() - 1];
        assert!(
            whole.len() >= 4 && whole.iter().all(|run| run.len() == 25),
            "{runs:?}"
        );
        assert!(lit.iter().all(|share| [0.0, 0.5].contains(share)));
    }
}

/// Two hands in one step do what they do one after the other.
#[test]
fn hands_in_one_step_are_taken_in_their_order() {
    for mut cockpit in Cockpit::each() {
        let nav = Key::HearNav(FIRST);
        cockpit.go(&[
            Hand::Press(nav),
            Hand::Release(nav),
            Hand::Press(nav),
            Hand::Release(nav),
        ]);
        assert_eq!(cockpit.lit(), AT_FIRST);
        cockpit.go(&[
            Hand::Press(Key::Speaker),
            Hand::Press(Key::Marker),
            Hand::Release(Key::Speaker),
            Hand::Release(Key::Marker),
        ]);
        assert_eq!(cockpit.light(Lamp::Speaker), None);
        assert_eq!(cockpit.light(Lamp::Marker), WHITE);
        // The key was held by two hands, and it is let go once.
        cockpit.go(&[Hand::Press(Key::Speaker), Hand::Press(Key::Speaker)]);
        cockpit.go(&[Hand::Release(Key::Speaker), Hand::Release(Key::Speaker)]);
        assert_eq!(cockpit.light(Lamp::Speaker), WHITE);
    }
}

/// Of two cockpits that work the panel one may end: its hands are gone, and those of the other one are not.
#[test]
fn a_hand_that_is_gone_from_one_key_leaves_the_others_alone() {
    let microphones = Key::Talk(FIRST);
    let hold = [Key::Speaker, Key::Intercom(PILOT), microphones];
    for gone in hold {
        for mut cockpit in Cockpit::each() {
            cockpit.go(&hold.map(Hand::Press));
            cockpit.go(&[Hand::GoneFrom(gone), Hand::Press(Key::Talk(SECOND))]);
            let both = [gone != microphones, true];
            assert_eq!(cockpit.panel().talks_on(), both, "{gone:?}");
            cockpit.wait(HELD);
            let addresses = cockpit.light(Lamp::Address).is_some();
            let records = cockpit.panel().records_to_device();
            let held_long = [gone != Key::Speaker, gone != Key::Intercom(PILOT)];
            assert_eq!([addresses, records], held_long, "{gone:?}");
            // Nor has it done what a short press does.
            for lamp in [Lamp::Speaker, Lamp::Intercom(PILOT)] {
                assert_eq!(cockpit.light(lamp), WHITE, "{gone:?}");
            }
        }
    }
}
