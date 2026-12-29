// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{
    Deflection, Display as Supply, Fact, Failure, Heading, Message, Quantity, Range, Reading, Volts,
};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::STEP;
use std::vec::Vec;

use super::*;
use crate::deck::{Deck, Hand, Screen};

mod at_stop;
mod failure;
use crate::glideslope::Glideslope;
use crate::setup::{North, Setup};
use crate::softkeys::Display;
use crate::unit::Act;

mod retuned;

const VOR: f64 = 113_900.0;
const LOCALIZER: f64 = 110_300.0;

fn is<Q: Quantity>(value: f64) -> Reading<Q> {
    Reading::measured(value, Range::new(value - 1.0, value + 1.0).unwrap())
}

fn yes<F: Fact>(fact: F) -> Reading<F> {
    Reading::told(fact)
}

impl Deviation {
    /// How far the bar stands to the right, when it is not at its stop.
    pub(crate) fn right(self) -> f64 {
        let Self::Right(right) = self else {
            panic!("{self:?}")
        };
        right
    }
}

/// A radio that is received on this radial.
fn on_radial(khz: f64, radial: f64) -> NavSignal {
    NavSignal {
        khz: is(khz),
        heard: yes(Heard::Vor),
        radial: is(radial),
        ..NavSignal::default()
    }
}

/// A localizer with this course inbound.
fn on_localizer(khz: f64, inbound: f64, beam: f64) -> NavSignal {
    NavSignal {
        khz: is(khz),
        heard: yes(Heard::Localizer),
        inbound: is(inbound),
        beam: Deflection {
            by: is(beam),
            is_least: false,
        },
        ..NavSignal::default()
    }
}

/// The deck with two radios for navigation, and what they hear.
struct Flight {
    deck: Deck,
    events: Events,
    now: Time,
    /// What the radios are tuned to.
    tuned: [f64; 2],
    /// What waits in both of them.
    standby: f64,
    /// The magnetic heading, if one is told.
    heading: Option<f64>,
    signals: Vec<(u8, NavSignal)>,
    /// What the flight display has for a supply.
    volts: f64,
    /// And what the other one has.
    other_volts: f64,
}

impl Flight {
    fn new() -> Self {
        Self {
            deck: Deck::default(),
            events: Events::new(),
            now: Time::START,
            tuned: [VOR; 2],
            standby: 108_000.0,
            heading: None,
            signals: Vec::new(),
            volts: 28.0,
            other_volts: 28.0,
        }
    }

    /// One whose first radio is the source, tuned to what `signal` was heard on.
    fn by(signal: NavSignal) -> Self {
        let mut flight = Self::new();
        let khz = signal.khz.valid().unwrap().0;
        flight.tuned = [khz; 2];
        flight.signals.push((1, signal));
        flight.work(&[Act::Softkey(6)]);
        flight
    }

    /// Takes a step with these hands on the left bezel.
    fn work(&mut self, acts: &[Act]) -> Course {
        self.work_on(Display::Flight, acts)
    }

    fn work_on(&mut self, on: Display, acts: &[Act]) -> Course {
        self.now = self.now.after(STEP);
        let now = self.now;
        let radios = [(1, self.tuned[0]), (2, self.tuned[1])].map(|(number, khz)| {
            let radio = Radio {
                active: is(khz),
                standby: is(self.standby),
                ..Radio::default()
            };
            Message::measured(now, UnitKind::Nav, number, radio)
        });
        let signals = self.signals.iter();
        let signals: Vec<_> = signals
            .map(|(number, signal)| Message::measured(now, UnitKind::Nav, *number, *signal))
            .collect();
        let displays = [(1, self.volts), (2, self.other_volts)].map(|(number, volts)| {
            let supply = Reading::<Volts>::measured(volts, Range::new(0.0, 40.0).unwrap());
            let supply = Supply {
                supply,
                ..Supply::default()
            };
            Message::measured(now, UnitKind::Display, number, supply)
        });
        let heading = self.heading.map(|degrees| Heading {
            magnetic: is(degrees),
            ..Heading::default()
        });
        let heading = heading.map(|heading| Message::measured(now, UnitKind::Attitude, 1, heading));
        let readings = Readings {
            heading: heading.as_slice(),
            radios: &radios,
            signals: &signals,
            displays: &displays,
            ..Readings::NONE
        };
        let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
        let handed = HandedOver::new(self.events.last(), &readings);
        self.deck.step(now, handed, &hands, &EmptyNavDb).unwrap();
        self.course().unwrap_or_default()
    }

    fn course(&self) -> Option<Course> {
        let flight = self.deck.flight_display()?;
        flight.unit.shown().course.measured()
    }

    /// The radio in the box and the one that is green, on both displays.
    fn radios(&self) -> [(Which, [bool; 2]); 2] {
        let left = self.deck.flight_display().unwrap().unit.shown();
        let right = self.deck.multi_function_display().unwrap().unit.shown();
        [left.navigation_radios, right.navigation_radios]
            .map(|radios| (radios.tuned, radios.selected))
    }
}

/// [2: SYS-200, PFD-120, PFD-121] [2: CNS-074, CNS-079, CNS-080]
#[test]
fn the_softkey_goes_from_source_to_source_and_takes_the_box_along() {
    let (first, second) = (Which::First, Which::Second);
    let mut flight = Flight::new();
    assert_eq!(flight.work(&[]), Course::without_a_leg());
    assert_eq!(flight.radios(), [(first, [false; 2]); 2]);
    // The knob has the second radio in the box before the first one is the source.
    let push = Act::Radios(crate::tuning::Hand::Push(crate::tuning::Kind::Nav));
    flight.work(&[push]);
    for (source, radios) in [
        (Source::Radio(first), (first, [true, false])),
        (Source::Radio(second), (second, [false, true])),
        (Source::Satellites, (second, [false; 2])),
        (Source::Radio(first), (first, [true, false])),
    ] {
        assert_eq!(flight.work(&[Act::Softkey(6)]).source, source);
        assert_eq!(flight.radios(), [radios; 2], "{source:?}");
    }
    // The crew may put another one in the box afterwards.
    flight.work(&[push]);
    flight.work(&[]);
    assert_eq!(flight.radios(), [(second, [true, false]); 2]);
}

/// [2: PFD-243]
#[test]
fn displays_that_were_both_without_power_begin_with_the_satellites() {
    let mut flight = Flight::by(on_radial(VOR, 90.0));
    let before = flight.work(&[Act::SelectedCourse(5)]);
    assert_eq!(
        (before.source, before.degrees),
        (Source::Radio(Which::First), Some(5))
    );
    flight.volts = 0.0;
    flight.work(&[]);
    assert_eq!(flight.course(), None);
    flight.volts = 28.0;
    assert_eq!(flight.work(&[]), before);
    (flight.volts, flight.other_volts) = (0.0, 0.0);
    flight.work(&[]);
    (flight.volts, flight.other_volts) = (28.0, 28.0);
    assert_eq!(flight.work(&[]), Course::without_a_leg());
    assert_eq!(flight.radios()[1].1, [false; 2]);
    assert_eq!(flight.work(&[Act::Softkey(6)]).degrees, Some(360));
}

/// [2: SYS-028] [2: PFD-243]
#[test]
fn the_knob_turns_the_course_of_the_radio_that_is_the_source() {
    let mut flight = Flight::new();
    // The course of a flight plan is not the crew's.
    let turned = flight.work(&[Act::SelectedCourse(9), Act::PushCourse]);
    assert_eq!(turned.degrees, Some(360));
    let source = Act::Softkey(6);
    assert_eq!(flight.work(&[source]).degrees, Some(360));
    assert_eq!(flight.work(&[Act::SelectedCourse(1)]).degrees, Some(1));
    assert_eq!(flight.work(&[Act::SelectedCourse(-2)]).degrees, Some(359));
    assert_eq!(flight.work(&[source]).degrees, Some(360));
    assert_eq!(flight.work(&[Act::SelectedCourse(90)]).degrees, Some(90));
    assert_eq!(flight.work(&[source, source]).degrees, Some(359));
    assert_eq!(flight.work(&[source]).degrees, Some(90));
}

/// [2: SYS-028, SYS-029]
#[test]
fn the_knob_of_the_other_display_does_the_same() {
    let mut flight = Flight::by(on_radial(VOR, 90.0));
    let on = Display::MultiFunction;
    let shown = flight.work_on(on, &[Act::SelectedCourse(3)]);
    assert_eq!(shown.degrees, Some(3));
    assert_eq!(flight.work_on(on, &[Act::PushCourse]).degrees, Some(270));
}

/// [2: SYS-029]
#[test]
fn a_push_selects_the_course_straight_to_the_station() {
    for (radial, course) in [(90.0, 270), (180.4, 360), (270.6, 91), (359.8, 180)] {
        let mut flight = Flight::by(on_radial(VOR, radial));
        let shown = flight.work(&[Act::PushCourse]);
        assert_eq!(shown.degrees, Some(course), "{radial}");
        assert!(shown.deviation.unwrap().right().abs() < 0.051);
        assert_eq!(shown.leads, Some(Leads::To));
    }
    // There is nothing to go by: a localizer, even with a radial, no station, a station on another frequency.
    let elsewhere = on_radial(112_000.0, 90.0);
    let nothing = NavSignal {
        heard: yes(Heard::Nothing),
        ..on_radial(VOR, 90.0)
    };
    let localizer = NavSignal {
        radial: is(90.0),
        ..on_localizer(LOCALIZER, 90.0, 0.0)
    };
    for signal in [localizer, elsewhere, nothing] {
        let mut flight = Flight::by(signal);
        flight.work(&[Act::SelectedCourse(7)]);
        if signal == elsewhere {
            flight.tuned = [VOR; 2];
        }
        assert_eq!(
            flight.work(&[Act::PushCourse]).degrees,
            Some(7),
            "{signal:?}"
        );
    }
}

/// [2: PFD-089, PFD-119] [2: PFD-244]
#[test]
fn along_a_radial_the_needle_is_an_angle_and_the_mark_says_to_or_from() {
    for (radial, deviation, leads) in [
        (355.0, 0.5, Some(Leads::From)),
        (10.0, -1.0, Some(Leads::From)),
        (175.0, -0.5, Some(Leads::To)),
        (200.0, 2.0, Some(Leads::To)),
        (90.5, -8.95, None),
        (91.5, -8.85, Some(Leads::To)),
        (88.5, -8.85, Some(Leads::From)),
    ] {
        let mut flight = Flight::by(on_radial(VOR, radial));
        let shown = flight.work(&[]);
        let by = shown.deviation.unwrap().right();
        assert!((by - deviation).abs() < 1e-6, "{radial}: {by}");
        assert_eq!(shown.leads, leads, "{radial}");
        assert!(!shown.is_localizer);
    }
}

/// [2: PFD-119] [2: PFD-244]
#[test]
fn the_beam_of_a_localizer_moves_the_bar_whatever_course_is_selected() {
    for inbound in [350.0, 270.0, 180.0] {
        let mut flight = Flight::by(on_localizer(LOCALIZER, inbound, 0.4));
        let shown = flight.work(&[]);
        assert!(
            (shown.deviation.unwrap().right() - 0.4).abs() < 1e-6,
            "{inbound}"
        );
        assert_eq!(shown.leads, None);
        assert!(shown.is_localizer);
    }
}

/// [2: PFD-116 invalid]
#[test]
fn what_was_heard_on_another_frequency_is_not_shown() {
    let mut flight = Flight::by(on_radial(VOR, 10.0));
    assert!(flight.work(&[]).deviation.is_some());
    // One that listens on two frequencies tells of both, in any order.
    flight.signals.insert(0, (1, on_radial(112_000.0, 5.0)));
    let shown = flight.work(&[]).deviation;
    assert!((shown.unwrap().right() + 1.0).abs() < 1e-6);
    flight.tuned = [112_000.0, VOR];
    let shown = flight.work(&[]).deviation;
    assert!((shown.unwrap().right() + 0.5).abs() < 1e-6);
    flight.tuned = [114_000.0, VOR];
    let shown = flight.work(&[]);
    assert_eq!((shown.deviation, shown.leads), (None, None));
    // What the first radio hears says nothing of the second one.
    flight.tuned = [VOR; 2];
    let shown = flight.work(&[Act::Softkey(6)]);
    assert_eq!((shown.deviation, shown.leads), (None, None));
}

/// [2: CNS-077]
#[test]
fn the_letters_of_the_station_stand_at_its_frequency_and_nowhere_else() {
    let letters = |flight: &Flight| {
        let left = flight.deck.flight_display().unwrap().unit.shown();
        let right = flight.deck.multi_function_display().unwrap().unit.shown();
        assert_eq!(left.navigation_radios, right.navigation_radios);
        let radios = left.navigation_radios;
        [radios.first.station, radios.second.station]
    };
    let ident = |letters| Ident::new(letters).unwrap();
    let mut flight = Flight::new();
    let mut first = on_radial(VOR, 10.0);
    flight.signals.push((1, first));
    flight.work(&[]);
    assert_eq!(letters(&flight), [Ident::default(); 2]);
    // They are decoded some time later.
    first.letters = yes(ident("ABC"));
    let second = NavSignal {
        letters: yes(ident("IXYZ")),
        ..on_localizer(LOCALIZER, 90.0, 0.0)
    };
    flight.signals = std::vec![(1, first), (2, second)];
    flight.work(&[]);
    assert_eq!(letters(&flight), [ident("ABC"), Ident::default()]);
    flight.tuned = [VOR, LOCALIZER];
    flight.work(&[]);
    assert_eq!(letters(&flight), [ident("ABC"), ident("IXYZ")]);
    // The radio is still on the old frequency when the display already shows the new one.
    let transfer = crate::tuning::Hand::Press(crate::tuning::Kind::Nav);
    flight.work(&[Act::Radios(transfer)]);
    assert_eq!(letters(&flight), [Ident::default(), ident("IXYZ")]);
}

/// [2: PFD-060, PFD-061]
#[test]
fn the_glideslope_is_that_of_the_radio_that_is_the_source() {
    let silent = on_localizer(LOCALIZER, 90.0, 0.0);
    let sloping = NavSignal {
        hears_slope: yes(true),
        slope: Deflection {
            by: is(0.4),
            is_least: false,
        },
        ..silent
    };
    let mut flight = Flight::by(silent);
    flight.signals.push((2, sloping));
    flight.heading = Some(20.0);
    let glideslope = |flight: &Flight| {
        let flight = flight.deck.flight_display().unwrap();
        flight.unit.shown().glideslope
    };
    flight.work(&[]);
    assert_eq!(glideslope(&flight), Some(Glideslope::Missing));
    flight.work(&[Act::Softkey(6)]);
    assert_eq!(glideslope(&flight), Some(Glideslope::Above(0.4)));
    // Course and heading are both told from magnetic north, however far that is from the true one.
    let mut setup = Setup::default();
    setup.units.north = North::True;
    flight.deck.take_setup(setup);
    flight.work(&[]);
    assert_eq!(glideslope(&flight), Some(Glideslope::Above(0.4)));
    flight.work(&[Act::Softkey(6)]);
    assert_eq!(glideslope(&flight), None);
}

#[test]
fn a_localizer_has_an_odd_tenth_below_112() {
    for (khz, yes) in [
        (108_000.0, false),
        (108_050.0, false),
        (108_100.0, true),
        (108_150.0, true),
        (108_200.0, false),
        (109_799.9, false),
        (109_900.0, true),
        (111_799.7, false),
        (111_950.0, true),
        (112_000.0, false),
        (112_100.0, false),
        (117_950.0, false),
    ] {
        assert_eq!(is_localizer(Some(Kilohertz(khz))), yes, "{khz}");
    }
    // It has been reckoned a little too low.
    assert!(is_localizer(Some(Kilohertz(108_099.9))));
    assert!(!is_localizer(None));
}

/// Hands in one step execute in slice order: CDI then NAV transfer or push matches two steps,
/// and push then CDI matches two steps.
///
/// [2: CNS-079] [2: PFD-121] [2: CNS-080]
#[test]
fn cdi_and_nav_radio_hands_execute_in_slice_order() {
    let push = Act::Radios(crate::tuning::Hand::Push(crate::tuning::Kind::Nav));
    let press = Act::Radios(crate::tuning::Hand::Press(crate::tuning::Kind::Nav));
    let run = |start_on_nav2: bool, acts: &[Act], together: bool| {
        let mut flight = Flight::new();
        flight.work(&[]);
        if start_on_nav2 {
            flight.work(&[push]);
        }
        if together {
            flight.work(acts);
        } else {
            for act in acts {
                flight.work(&[*act]);
            }
        }
        let asks: std::vec::Vec<_> = flight.deck.asks().map(|tune| tune.radio.number).collect();
        (flight.radios()[0], asks)
    };
    let nav1 = (Which::First, [true, false]);
    let nav2_box_nav1_sel = (Which::Second, [true, false]);
    assert_eq!(
        run(true, &[Act::Softkey(6), press], false),
        (nav1, std::vec![1])
    );
    assert_eq!(
        run(true, &[Act::Softkey(6), press], true),
        (nav1, std::vec![1])
    );
    assert_eq!(
        run(false, &[Act::Softkey(6), push], false),
        (nav2_box_nav1_sel, std::vec![])
    );
    assert_eq!(
        run(false, &[Act::Softkey(6), push], true),
        (nav2_box_nav1_sel, std::vec![])
    );
    assert_eq!(
        run(false, &[push, Act::Softkey(6)], false),
        (nav1, std::vec![])
    );
    assert_eq!(
        run(false, &[push, Act::Softkey(6)], true),
        (nav1, std::vec![])
    );
}

/// The second radio is lost with the other display, and its needle with it. The first one stays.
///
/// [2: SYS-077 failure]
#[test]
fn a_radio_that_is_lost_with_the_other_display_moves_no_needle() {
    for (which, stays) in [(Which::First, true), (Which::Second, false)] {
        let mut flight = Flight::new();
        flight.signals = [1, 2].map(|number| (number, on_radial(VOR, 185.0))).into();
        let presses = [Act::Softkey(6); 2];
        flight.work(&presses[..=usize::from(which == Which::Second)]);
        flight.work(&[Act::PushCourse]);
        let course = flight.work(&[]);
        assert_eq!(course.source, Source::Radio(which));
        assert!(course.deviation.is_some() && course.leads.is_some());
        flight.other_volts = 0.0;
        let course = flight.work(&[]);
        assert_eq!(course.source, Source::Radio(which));
        assert_eq!(course.deviation.is_some(), stays, "{which:?}");
        assert_eq!(course.leads.is_some(), stays, "{which:?}");
    }
}
