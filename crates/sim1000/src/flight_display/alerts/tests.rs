// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use core::iter::repeat_n;
use core::time::Duration;

use avionics_base::memory::Ident;
use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{
    AirData, Attitude, Failure, Heading, Heard, Message as Told, NavSignal, Position, Radio,
    Reading, Readings, State, Transponder, UnitKind,
};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::Time;
use sim1000_avionics::alerts::alerts;
use sim1000_avionics::alerts_window::AlertsWindow;
use sim1000_avionics::deck::{Deck, Hand};
use sim1000_avionics::flight_display::{FlightDisplay, Window};
use sim1000_avionics::messages::{Came, MOST};
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::system_messages::{About, SystemMessage};
use sim1000_avionics::unit::Act;
use sim1000_avionics::utility::Words;

use super::*;
use crate::colours::CYAN;
use crate::scroll_bar::COLOUR as BAR_COLOUR;
use crate::seen::{Seen, areas, instrument, is, texts};

/// The number of the window among the scenes of the display.
const SCENE: usize = 12;

fn crew(number: usize, words: &str) -> Came {
    let words = Words::new(words).unwrap();
    Came::Scheduled { number, words }
}

/// The window with these messages, of which this one is selected.
fn with(all: &[Came], selected: usize) -> Vec<Seen> {
    let mut messages = [None; MOST];
    for (place, came) in messages.iter_mut().zip(all) {
        *place = Some(*came);
    }
    let window = AlertsWindow { messages, selected };
    let display = FlightDisplay {
        window: Some(Window::Alerts(window)),
        ..FlightDisplay::default()
    };
    instrument(&display, SCENE)
}

fn said(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let texts = texts(seen, colour).into_iter();
    texts.map(|(word, _)| word).collect()
}

/// [2: ANN-026, SYS-372]
#[test]
fn a_message_has_a_head_and_that_of_the_selected_one_is_black_on_white() {
    let seen = with(&[crew(2, "CALL HOME"), crew(4, "SWITCH TANKS")], 1);
    assert_eq!(said(&seen, CYAN), ["Alerts"]);
    assert_eq!(said(&seen, BLACK), ["SCHEDULER 4"]);
    let white = ["SCHEDULER 2", "  - CALL HOME", "  - SWITCH TANKS"];
    assert_eq!(said(&seen, WHITE), white);
    let [upper, lower] = [(WHITE, "SCHEDULER 2"), (BLACK, "SCHEDULER 4")].map(|(colour, head)| {
        let mut texts = texts(&seen, colour).into_iter();
        texts.find(|(word, _)| word == head).unwrap().1
    });
    assert_eq!(upper, [LEFT, FIRST]);
    assert_eq!(lower, [LEFT, FIRST + PITCH]);
}

/// [2: ANN-279 normal]
#[test]
fn the_message_of_the_timer_says_what_the_guide_has() {
    let mut rows = alerts().unwrap().map(Result::unwrap);
    let row = rows.find(|alert| alert.row == "ANN-279").unwrap();
    let all = [1, 2, 3, 4].map(|number| crew(number, "CALL"));
    let seen = with(&[&all[..], &[Came::TimerExpired]].concat(), 0);
    let seen = texts(&seen, WHITE);
    let at = |word: &str| seen.iter().find(|(is, _)| is == word).unwrap().1;
    // Under four of the crew it is still inside the window.
    let [left, y] = at(row.text);
    assert_eq!([left, y], [LEFT, FIRST + 4.0 * PITCH]);
    assert!(y + SELECTED / 2.0 < FIELD.y + FIELD.h - EDGE_WIDTH);
    let [after, beside] = at(&format!("  - {}", row.detail.unwrap()));
    assert!(after > left && beside == y);
}

const fn system(about: About) -> Came {
    Came::System(SystemMessage {
        about,
        localizer: None,
    })
}

#[test]
fn a_long_message_goes_on_in_a_second_row() {
    let seen = with(&[system(About::NotSure), system(About::PathFailed)], 1);
    let white = texts(&seen, WHITE);
    let [head, first, second, below, ..] = &white[..] else {
        panic!("{white:?}");
    };
    assert_eq!((head.0.as_str(), head.1), ("LOI", [LEFT, FIRST]));
    assert_eq!(first.1[1], FIRST);
    assert_eq!(second.1, [LEFT, FIRST + ROW]);
    assert_eq!(below.1[1], FIRST + ROW + PITCH);
    let mut buffers = sim_glass::CanvasBuffers::new(sim_glass::Faces::load().unwrap());
    let scene = buffers.scene(|canvas| {
        for (words, [left, _]) in &white {
            assert!(left + canvas.width(WORDS, words) <= RIGHT, "{words}");
        }
    });
    scene.unwrap();
    let line = areas(&seen, BETWEEN);
    assert_eq!(line[0][0], [LINE[1], FIRST + ROW + PITCH - LINE[0]]);
}

#[test]
fn a_list_that_is_too_long_is_scrolled_to_the_selected_message() {
    let all: Vec<_> = repeat_n(system(About::NotSure), MOST).collect();
    let mut tops = Vec::new();
    for selected in 0..MOST {
        let seen = with(&all, selected);
        // The selected one is there with all its rows, and none is outside the window.
        let [(_, [_, y])] = texts(&seen, BLACK)[..] else {
            panic!("{selected}");
        };
        assert!(y + ROW <= LAST, "{selected}");
        assert!(texts(&seen, WHITE).iter().all(|(_, [_, y])| *y <= LAST));
        let bar = areas(&seen, BAR_COLOUR);
        tops.push(bar[1][0][1]);
    }
    assert!(tops.is_sorted() && tops[MOST - 1] > tops[0]);
    let short = with(&all[..2], 1);
    assert!(areas(&short, BAR_COLOUR).is_empty());
}

const KHZ: f64 = 110_300.0;

/// What the units of an aircraft say.
struct Units {
    heading: Heading,
    air: AirData,
    position: Position,
    /// Whether the crew talks on either radio.
    talks: [bool; 2],
    signals: [NavSignal; 2],
    transponder: Transponder,
    /// This radio for navigation says nothing any more.
    silent: Option<u8>,
}

impl Units {
    fn new() -> Self {
        Self {
            heading: Heading {
                magnetometer: State::Valid,
                ..Heading::default()
            },
            air: AirData {
                mach: is(0.2),
                outside_temperature: is(15.0),
                pressure_altitude: is(4_000.0),
                ..AirData::default()
            },
            position: Position {
                latitude: is(47.0),
                longitude: is(8.0),
                ..Position::default()
            },
            talks: [false; 2],
            signals: [NavSignal::default(); 2],
            transponder: Transponder {
                is_on: Reading::told(true),
                ..Transponder::default()
            },
            silent: None,
        }
    }

    /// Steps the deck to `now` with what these units say, and with these hands.
    fn step(&self, deck: &mut Deck, now: Time, acts: &[Act]) {
        use UnitKind::{AirData, Com, Nav, SatelliteReceiver, Transponder};
        let ahrs = UnitKind::Attitude;
        let level = Attitude {
            pitch: is(0.0),
            ..Attitude::default()
        };
        let when = |kind, number| {
            let is_silent = kind == Nav && self.silent == Some(number);
            if is_silent { Time::START } else { now }
        };
        let [first, second] = self.talks;
        let radio = |kind, number, talks| {
            let radio = Radio {
                active: is(KHZ),
                transmitting: Reading::told(talks),
                ..Radio::default()
            };
            Told::measured(when(kind, number), kind, number, radio)
        };
        let [upper, lower] = self.signals;
        let readings = Readings {
            attitude: &[Told::measured(now, ahrs, 1, level)],
            heading: &[Told::measured(now, ahrs, 1, self.heading)],
            air: &[Told::measured(now, AirData, 1, self.air)],
            position: &[Told::measured(now, SatelliteReceiver, 1, self.position)],
            radios: &[
                radio(Com, 1, first),
                radio(Com, 2, second),
                radio(Nav, 1, false),
                radio(Nav, 2, false),
            ],
            signals: &[
                Told::measured(when(Nav, 1), Nav, 1, upper),
                Told::measured(when(Nav, 2), Nav, 2, lower),
            ],
            transponders: &[Told::measured(now, Transponder, 1, self.transponder)],
            ..Readings::NONE
        };
        let on = Display::Flight;
        let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
        let handed = HandedOver::new(Events::new().last(), &readings);
        deck.step(now, handed, &hands, &EmptyNavDb).unwrap();
    }
}

/// What breaks, and the rows of the messages that come of it, in their order.
type Case = (fn(&mut Units), &'static [&'static str]);

fn off_course() -> NavSignal {
    NavSignal {
        khz: is(KHZ),
        heard: Reading::told(Heard::Localizer),
        letters: Reading::told(Ident::new("IABC").unwrap()),
        inbound: is(95.0),
        ..NavSignal::default()
    }
}

fn without_slope() -> NavSignal {
    NavSignal {
        khz: is(KHZ),
        hears_slope: Reading::failed(Failure::Told),
        ..NavSignal::default()
    }
}

const CASES: [Case; 18] = [
    (
        |units| units.heading.magnetometer = State::Failed(Failure::Told),
        &["ANN-180"],
    ),
    (|units| units.position.latitude = is(80.0), &["ANN-144"]),
    (|units| units.air.mach = Reading::no_data(), &["ANN-075"]),
    (
        |units| units.position.latitude = Reading::failed(Failure::Told),
        &["ANN-071", "ANN-172", "ANN-289"],
    ),
    (
        |units| units.position.latitude = Reading::no_data(),
        &["ANN-071", "ANN-188", "ANN-289"],
    ),
    (
        |units| units.position.is_vouched_for = Reading::told(false),
        &["ANN-187"],
    ),
    (|units| units.signals[0] = off_course(), &["ANN-083"]),
    (|units| units.signals[1] = off_course(), &["ANN-084"]),
    (|units| units.signals[0] = without_slope(), &["ANN-126"]),
    (|units| units.signals[1] = without_slope(), &["ANN-128"]),
    (|units| units.silent = Some(1), &["ANN-233", "ANN-120"]),
    (|units| units.silent = Some(2), &["ANN-233", "ANN-120"]),
    (|units| units.talks = [true, false], &["ANN-095"]),
    (|units| units.talks = [false, true], &["ANN-102"]),
    (
        |units| units.transponder.is_on = Reading::failed(Failure::Told),
        &["ANN-295"],
    ),
    (
        |units| units.air.pressure_altitude = Reading::no_data(),
        &["ANN-300"],
    ),
    (
        |units| units.transponder.testing = Reading::told(true),
        &["ANN-302"],
    ),
    (|_| {}, &[]),
];

/// The head and the sentence of a message of the table, with its blanks filled in.
fn of_the_table(row: &str, silent: Option<u8>) -> String {
    let mut all = alerts().unwrap().map(Result::unwrap);
    let alert = all.find(|alert| alert.row == row).unwrap();
    let unit = silent.unwrap_or_default().to_string();
    let filled = format!("{} - {}", alert.text, alert.detail.unwrap());
    let filled = filled.replace("{unit}", &unit);
    filled
        .replace("{station}", "IABC")
        .replace("{course}", "095")
}

/// [2: ANN-071, ANN-075, ANN-083, ANN-084, ANN-095, ANN-102, ANN-126, ANN-128, ANN-144, ANN-172]
/// [2: ANN-180, ANN-187, ANN-188, ANN-233, ANN-289, ANN-295, ANN-300, ANN-302]
#[test]
fn what_a_unit_says_comes_into_the_window_with_the_words_of_the_guide() {
    const ALERTS: Act = Act::Softkey(12);
    for (number, (breaks, rows)) in CASES.into_iter().enumerate() {
        let mut deck = Box::<Deck>::default();
        let mut units = Units::new();
        let mut now = Time::START;
        let mut go = |units: &Units, deck: &mut Deck, seconds: usize, acts: &[Act]| {
            for _ in 0..seconds {
                now = now.after(Duration::from_secs(1));
                units.step(deck, now, acts);
            }
        };
        go(&units, &mut deck, 1, &[ALERTS]);
        breaks(&mut units);
        go(&units, &mut deck, 40, &[]);
        let seen = instrument(deck.flight_display().unwrap().unit.shown(), SCENE);
        // The head of the selected one is black, and all the others are white.
        let mut words = said(&seen, BLACK).concat();
        words.push_str(&said(&seen, WHITE).join(" "));
        let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
        let expected = rows.iter().map(|row| of_the_table(row, units.silent));
        let expected = expected.collect::<Vec<_>>().join(" ");
        assert_eq!(words, expected, "{number}");
    }
}
