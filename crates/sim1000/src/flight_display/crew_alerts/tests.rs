// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use core::num::NonZeroU8;
use core::time::Duration;

use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{Battery, Engine, Message, Readings, UnitKind};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::Time;
use sim1000_avionics::chimes::Chime;
use sim1000_avionics::crew_window::CrewWindow;
use sim1000_avionics::deck::{Deck, Hand};
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::softkeys::levels::Softkey;
use sim1000_avionics::unit::Act;

use super::*;
use crate::colours::CYAN;
use crate::scroll_bar::COLOUR as BAR_COLOUR;
use crate::seen::{At, Seen, areas, instrument, is, lines, near, texts};

/// The numbers of the scenes: that of the softkeys, and that of this window, over all the others.
const KEYS: usize = 9;
const SCENE: usize = 17;

/// An aircraft of which the oil pressure and the current of the standby battery are told.
struct Aircraft {
    deck: Box<Deck>,
    now: Time,
    psi: f64,
    amperes: f64,
}

impl Aircraft {
    /// One that has been in the air for a while, with nothing to tell the crew.
    fn in_flight() -> Self {
        let mut aircraft = Self {
            deck: Box::default(),
            now: Time::START,
            psi: 70.0,
            amperes: 1.0,
        };
        for _ in 0..20 {
            aircraft.step(&[]);
        }
        aircraft
    }

    /// Goes on by a second, which ends in the bright half of what flashes.
    fn step(&mut self, acts: &[Act]) {
        self.go(Duration::from_secs(1), acts);
    }

    fn go(&mut self, by: Duration, acts: &[Act]) {
        self.now = self.now.after(by);
        let one = NonZeroU8::MIN;
        let engine = Engine {
            speed: is(2_000.0),
            oil_pressure: is(self.psi),
            ..Engine::of(one)
        };
        let battery = Battery {
            current: is(self.amperes),
            ..Battery::of(one.saturating_add(1))
        };
        let kind = UnitKind::EngineInterface;
        let readings = Readings {
            engines: &[Message::measured(self.now, kind, 1, engine)],
            batteries: &[Message::measured(self.now, kind, 1, battery)],
            ..Readings::NONE
        };
        let on = Display::Flight;
        let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
        let handed = HandedOver::new(Events::new().last(), &readings);
        let went = self.deck.step(self.now, handed, &hands, &EmptyNavDb);
        went.unwrap();
    }

    /// One of the scenes of the flight display.
    fn seen(&self, scene: usize) -> Vec<Seen> {
        instrument(self.deck.flight_display().unwrap().unit.shown(), scene)
    }
}

const PRESS: Act = Act::Softkey(12);

fn said(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    texts(seen, colour)
        .into_iter()
        .map(|(word, _)| word)
        .collect()
}

/// The words that stand on the last softkey, in this colour.
fn key(aircraft: &Aircraft, colour: Rgba8) -> Option<String> {
    let seen = aircraft.seen(KEYS);
    let mut last = texts(&seen, colour)
        .into_iter()
        .filter(|(_, [x, _])| *x > 939.0);
    last.next().map(|(word, _)| word)
}

/// [2: ANN-001] [2: ANN-014]
#[test]
fn a_warning_stands_red_and_rings_until_its_softkey_is_pressed() {
    let mut aircraft = Aircraft::in_flight();
    assert!(aircraft.seen(SCENE).is_empty());
    aircraft.psi = 0.0;
    for _ in 0..3 {
        aircraft.step(&[]);
        assert_eq!(said(&aircraft.seen(SCENE), GAUGE_RED), ["OIL PRESSURE"]);
        assert_eq!(aircraft.deck.sounds().chime, Some(Chime::Repeats));
        assert_eq!(key(&aircraft, WHITE).unwrap(), "WARNING");
        assert_eq!(areas(&aircraft.seen(SCENE), GAUGE_RED).len(), 0);
    }
    aircraft.step(&[PRESS]);
    assert_eq!(said(&aircraft.seen(SCENE), GAUGE_RED), ["OIL PRESSURE"]);
    assert_eq!(aircraft.deck.sounds().chime, None);
    assert_eq!(key(&aircraft, BLACK).unwrap(), "Alerts");
}

/// [2: ANN-015] [2: ANN-016]
#[test]
fn a_caution_stands_black_on_amber_until_its_softkey_is_pressed_and_amber_until_it_ends() {
    let mut aircraft = Aircraft::in_flight();
    aircraft.amperes = -4.0;
    aircraft.step(&[]);
    let seen = aircraft.seen(SCENE);
    assert_eq!(said(&seen, BLACK), ["STBY BATT"]);
    assert_eq!(areas(&seen, GAUGE_AMBER).len(), 1);
    assert_eq!(aircraft.deck.sounds().chime, Some(Chime::Once));
    assert_eq!(key(&aircraft, BLACK).unwrap(), "CAUTION");
    aircraft.step(&[PRESS]);
    assert_eq!(key(&aircraft, BLACK).unwrap(), "Alerts");
    for _ in 0..10 {
        let seen = aircraft.seen(SCENE);
        assert_eq!(said(&seen, GAUGE_AMBER), ["STBY BATT"]);
        assert!(areas(&seen, GAUGE_AMBER).is_empty());
        assert_eq!(aircraft.deck.sounds().chime, None);
        aircraft.step(&[]);
    }
    aircraft.amperes = 1.0;
    for _ in 0..6 {
        aircraft.step(&[]);
    }
    assert!(aircraft.seen(SCENE).is_empty());
}

/// A window with these lines.
fn with(lines: &[(Level, bool)], away: [usize; 2]) -> Vec<Seen> {
    let display = FlightDisplay {
        crew: window(lines, away),
        ..FlightDisplay::default()
    };
    instrument(&display, SCENE)
}

fn window(lines: &[(Level, bool)], away: [usize; 2]) -> CrewWindow {
    let mut window = CrewWindow {
        away,
        ..CrewWindow::default()
    };
    for (place, (level, is_acknowledged)) in window.lines.iter_mut().zip(lines) {
        *place = Some(CrewLine {
            words: "OIL PRESSURE",
            level: *level,
            is_acknowledged: *is_acknowledged,
            is_dark: false,
        });
    }
    window
}

/// The title of the other window can be read whole over two alerts.
///
/// [2: ANN-350]
#[test]
fn from_three_alerts_on_the_window_covers_the_head_of_the_one_below_it() {
    let mut aircraft = Aircraft::in_flight();
    let keys = aircraft
        .deck
        .flight_display()
        .unwrap()
        .unit
        .shown()
        .softkeys;
    let is_meant = |key: &Option<Softkey>| key.is_some_and(|key| key.label == "TMR/REF");
    let slot = keys.iter().position(is_meant).unwrap() + 1;
    let slot = u8::try_from(slot).unwrap();
    aircraft.step(&[Act::Softkey(slot)]);
    for (count, is_covered) in [(1, false), (2, false), (3, true), (LINES, true)] {
        let shown = aircraft.deck.flight_display().unwrap().unit.shown();
        let display = FlightDisplay {
            crew: window(&[(Level::Caution, true); LINES][..count], [0, 0]),
            ..*shown
        };
        let title = |scene| {
            let mut all = texts(&instrument(&display, scene), CYAN).into_iter();
            all.rfind(|(word, _)| word == "References")
        };
        // The scenes are drawn in the order of their numbers.
        let (_, [middle, y]) = (0..SCENE).find_map(title).unwrap();
        let ground = &areas(&instrument(&display, SCENE), GROUND)[0];
        assert!(ground[0][0] > middle, "the left half can be read");
        assert_eq!(ground[2][1] > y, is_covered, "{count}");
    }
}

/// How high each line across the window lies, of those in this colour.
fn across(seen: &[Seen], colour: Rgba8) -> Vec<f32> {
    let all = areas(seen, colour).into_iter();
    let thin = all.filter(|area| (area[2][1] - area[0][1] - 1.0).abs() < 0.01);
    thin.map(|area| area[0][1] + 0.5).collect()
}

/// [2: ANN-018, ANN-024, ANN-027]
#[test]
fn the_lines_have_the_colours_of_their_levels_and_the_places_of_the_figure() {
    let levels = [
        (Level::Warning, GAUGE_RED),
        (Level::Caution, GAUGE_AMBER),
        (Level::Advisory, WHITE),
        (Level::Safe, GREEN),
    ];
    let seen = with(&levels.map(|(level, _)| (level, true)), [2, 3]);
    let whole = &areas(&seen, GROUND)[0];
    assert!(near(whole[0], [877.0, 424.0]) && near(whole[2], [1023.0, 524.0]));
    for (line, (level, colour)) in levels.into_iter().enumerate() {
        let y = PITCH.mul_add(line as f32, 434.0);
        let expected: (String, At) = ("OIL PRESSURE".into(), [LEFT, y]);
        assert_eq!(texts(&seen, colour), [expected], "{level:?}");
    }
    let foot = texts(&seen, FAINT);
    let words: Vec<_> = foot.iter().map(|(word, _)| word.as_str()).collect();
    assert_eq!(words, ["CAS", "2", "3"]);
    assert!(foot.iter().all(|(_, [_, y])| (y - 514.0).abs() < 0.01));
    // Each arrow has a shaft and two strokes at its tip, which is above for what is away above.
    let strokes = lines(&seen, FAINT, 1.5);
    let [up, .., down, _, _] = &strokes[..] else {
        panic!("{strokes:?}");
    };
    assert_eq!(strokes.len(), 6);
    assert!(up[1][1] < up[0][1] && down[1][1] > down[0][1]);
}

/// [2: ANN-017]
#[test]
fn a_new_advisory_stands_black_on_white_and_nothing_else_does() {
    for (level, ground) in [
        (Level::Warning, None),
        (Level::Caution, Some(GAUGE_AMBER)),
        (Level::Advisory, Some(WHITE)),
    ] {
        let seen = with(&[(level, false)], [0, 0]);
        let of = |colour| {
            let all = areas(&seen, colour).into_iter();
            all.filter(|area| area[2][1] - area[0][1] > 19.0).count()
        };
        for colour in [GAUGE_AMBER, WHITE] {
            let expected = usize::from(ground == Some(colour));
            assert_eq!(of(colour), expected, "{level:?}");
        }
        assert_eq!(said(&seen, BLACK).len(), usize::from(ground.is_some()));
    }
}

/// [2: ANN-004] [2: ANN-339]
#[test]
fn a_white_line_lies_between_what_is_acknowledged_and_what_is_not() {
    let [warning, caution] = [Level::Warning, Level::Caution];
    let mixed = [
        (warning, false),
        (warning, true),
        (caution, false),
        (caution, true),
        (caution, true),
    ];
    let borders = [444.0, 464.0, 484.0];
    assert_eq!(across(&with(&mixed, [0, 0]), WHITE), borders);
    for all in [true, false] {
        let seen = with(&[(warning, all), (warning, all)], [0, 0]);
        assert!(across(&seen, WHITE).is_empty(), "{all}");
    }
}

/// [2: ANN-013]
#[test]
fn a_bar_stands_beside_the_list_while_some_of_it_is_away() {
    let twelve = [(Level::Caution, true); LINES];
    for (away, is_there) in [([0, 0], false), ([0, 1], true), ([2, 0], true)] {
        let seen = with(&twelve, away);
        assert_eq!(!areas(&seen, BAR_COLOUR).is_empty(), is_there, "{away:?}");
    }
}

#[test]
fn a_line_in_its_dark_half_has_no_words() {
    let mut window = CrewWindow::default();
    window.lines[0] = Some(CrewLine {
        words: "OIL PRESSURE",
        level: Level::Warning,
        is_acknowledged: false,
        is_dark: true,
    });
    let display = FlightDisplay {
        crew: window,
        ..FlightDisplay::default()
    };
    let seen = instrument(&display, SCENE);
    assert!(texts(&seen, GAUGE_RED).is_empty() && !areas(&seen, GROUND).is_empty());
}

/// Warnings and cautions stand at their full size, and nothing is set smaller than three quarters of it.
#[test]
fn every_text_has_room_in_its_line() {
    use sim1000_avionics::alerts::{Kind, alerts};
    let room = BAR_X - LEFT - 3.0;
    let mut buffers = sim_glass::CanvasBuffers::new(sim_glass::Faces::load().unwrap());
    for alert in alerts().unwrap().map(Result::unwrap) {
        let most = match alert.kind {
            Kind::Warning | Kind::Caution => room,
            Kind::Advisory | Kind::Safe => room / 0.75,
            Kind::Message | Kind::Standby => continue,
        };
        let scene = buffers.scene(|canvas| {
            let wide = canvas.width(WORDS, alert.text);
            assert!(wide < most, "{}: {wide}", alert.text);
        });
        scene.unwrap();
    }
}
