// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What becomes of the instruments when the units behind them fail.
use core::time::Duration;

use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{
    AirData, Attitude, Failure, Heading, Message, Reading, Readings, State, Transponder, UnitKind,
};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::Time;
use avionics_base::transponder::{Code, Mode};
use sim1000_avionics::deck::{Deck, Hand};
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;

use super::*;
use crate::colours::{BLACK, CYAN, GAUGE_RED, LOST, WHITE};
use crate::seen::{Seen, areas, instrument, is, lines, near, seen, texts};

const ALERTS: Act = Act::Softkey(12);
/// The scenes of the altitude, of the vertical speed and of the window of the messages.
const ALTITUDE: usize = 3;
const VERTICAL_SPEED: usize = 4;
const MESSAGES: usize = 12;

/// The left upper corners of what is crossed out when the unit fails.
const ATTITUDE: [f32; 2] = [266.0, 67.0];
const AIRSPEED: [f32; 2] = [154.5, 115.0];
const ALTIMETER: [f32; 2] = [703.5, 115.0];
const CLIMB: [f32; 2] = [808.5, 132.5];
const HEADING: [f32; 2] = [426.3, 396.0];
const CODE: [f32; 2] = [719.0, 715.0];

struct Aircraft {
    deck: Box<Deck>,
    now: Time,
    /// The one that says nothing any more.
    silent: Option<UnitKind>,
    transponder: Transponder,
    magnetometer: State,
}

impl Aircraft {
    /// One in which all units have worked for a while, with the window of the messages open.
    fn new() -> Self {
        let mut aircraft = Self {
            deck: Box::default(),
            now: Time::START,
            silent: None,
            transponder: Transponder {
                is_on: Reading::told(true),
                code: Reading::told(Code::VISUAL),
                mode: Reading::told(Mode::Altitude),
                ..Transponder::default()
            },
            magnetometer: State::Valid,
        };
        aircraft.go(5, &[]);
        aircraft.go(1, &[ALERTS]);
        aircraft
    }

    fn go(&mut self, seconds: usize, acts: &[Act]) {
        for _ in 0..seconds {
            self.now = self.now.after(Duration::from_secs(1));
            self.step(acts);
        }
    }

    fn step(&mut self, acts: &[Act]) {
        let (now, silent) = (self.now, self.silent);
        let says = |kind| silent != Some(kind);
        let level = Attitude {
            pitch: is(0.0),
            bank: is(0.0),
            ..Attitude::default()
        };
        // Without its magnetometer the unit has no heading.
        let nose = Heading {
            magnetic: if self.magnetometer == State::Valid {
                is(90.0)
            } else {
                Reading::failed(Failure::Told)
            },
            magnetometer: self.magnetometer,
        };
        let air = AirData {
            airspeed: is(110.0),
            mach: is(0.2),
            pressure_altitude: is(4_000.0),
            vertical_speed: is(0.0),
            outside_temperature: is(15.0),
        };
        let [ahrs, adc, answers] = [UnitKind::Attitude, UnitKind::AirData, UnitKind::Transponder];
        let attitude = [Message::measured(now, ahrs, 1, level)];
        let heading = [Message::measured(now, ahrs, 1, nose)];
        let air = [Message::measured(now, adc, 1, air)];
        let transponders = [Message::measured(now, answers, 1, self.transponder)];
        let readings = Readings {
            attitude: if says(ahrs) { &attitude } else { &[] },
            heading: if says(ahrs) { &heading } else { &[] },
            air: if says(adc) { &air } else { &[] },
            transponders: &transponders,
            ..Readings::NONE
        };
        let on = Display::Flight;
        let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
        let handed = HandedOver::new(Events::new().last(), &readings);
        let went = self.deck.step(now, handed, &hands, &EmptyNavDb);
        went.unwrap();
    }

    fn shown(&self) -> &FlightDisplay {
        self.deck.flight_display().unwrap().unit.shown()
    }

    /// The left upper corner of each cross.
    fn crosses(&self) -> Vec<[f32; 2]> {
        let all = lines(&seen(self.shown()), GAUGE_RED, 1.5).into_iter();
        all.step_by(2).map(|[from, _]| from).collect()
    }

    /// The words of the messages, of any colour.
    fn messages(&self) -> String {
        let seen = instrument(self.shown(), MESSAGES);
        let of = |colour| texts(&seen, colour).into_iter().map(|(word, _)| word);
        let mut all: Vec<_> = of(WHITE).collect();
        all.extend(of(BLACK));
        all.join(" ")
    }
}

/// Whether `now` has the crosses of `before` and these.
fn has_also(now: &[[f32; 2]], before: &[[f32; 2]], new: &[[f32; 2]]) -> bool {
    let has = |all: &[[f32; 2]], one| all.iter().any(|it| near(*it, one));
    now.len() == before.len() + new.len()
        && before.iter().chain(new).all(|one| has(now, *one))
        && new.iter().all(|one| !has(before, *one))
}

/// [2: ANN-009 normal]
#[test]
fn a_cross_covers_each_instrument_of_a_unit_that_has_failed() {
    let cases: [(UnitKind, &[[f32; 2]]); 2] = [
        (UnitKind::Attitude, &[ATTITUDE, HEADING]),
        (UnitKind::AirData, &[AIRSPEED, ALTIMETER, CLIMB]),
    ];
    for (kind, new) in cases {
        let mut aircraft = Aircraft::new();
        let before = aircraft.crosses();
        aircraft.silent = Some(kind);
        aircraft.go(6, &[]);
        let now = aircraft.crosses();
        let also: Vec<_> = now
            .iter()
            .filter(|one| new.iter().any(|new| near(**one, *new)))
            .collect();
        assert_eq!(also.len(), new.len(), "{kind:?}: {now:?}");
        assert!(
            !before
                .iter()
                .any(|one| new.iter().any(|new| near(*one, *new)))
        );
        // It comes back with the unit.
        aircraft.silent = None;
        aircraft.go(3, &[]);
        assert_eq!(aircraft.crosses(), before, "{kind:?}");
    }
}

/// [2: ANN-061]
#[test]
fn a_message_about_a_failed_unit_comes_with_the_cross_over_what_it_gave() {
    let mut aircraft = Aircraft::new();
    let before = aircraft.crosses();
    aircraft.transponder = Transponder {
        is_on: Reading::failed(Failure::Told),
        ..Transponder::default()
    };
    aircraft.go(6, &[]);
    assert!(aircraft.messages().contains("XPDR1 FAIL"));
    assert!(has_also(&aircraft.crosses(), &before, &[CODE]));

    let mut aircraft = Aircraft::new();
    aircraft.magnetometer = State::Failed(Failure::Told);
    aircraft.go(6, &[]);
    assert!(aircraft.messages().contains("HDG FAULT"));
    assert!(has_also(&aircraft.crosses(), &before, &[HEADING]));
}

/// [2: ANN-062]
#[test]
fn a_failed_altimeter_is_dark_red_and_what_stands_above_and_below_it_is_not() {
    let mut aircraft = Aircraft::new();
    aircraft.go(1, &[Act::LargeAltitude(3)]);
    let around = |aircraft: &Aircraft| -> Vec<Vec<(String, [f32; 2])>> {
        let seen = instrument(aircraft.shown(), ALTITUDE);
        let of = |colour| {
            let all = texts(&seen, colour).into_iter();
            all.filter(|(_, [_, y])| !(115.0..455.0).contains(y))
                .collect()
        };
        [CYAN, WHITE].map(of).to_vec()
    };
    let before = around(&aircraft);
    assert!(before.iter().any(|all| all.len() > 1), "{before:?}");
    aircraft.silent = Some(UnitKind::AirData);
    aircraft.go(6, &[]);
    assert_eq!(around(&aircraft), before);
    let ground = LOST.over(BLACK);
    let whole: [(usize, [f32; 2], [f32; 2]); 2] = [
        (ALTITUDE, ALTIMETER, [808.5, 455.0]),
        (VERTICAL_SPEED, CLIMB, [855.0, 437.5]),
    ];
    for (scene, from, to) in whole {
        let seen: Vec<Seen> = instrument(aircraft.shown(), scene);
        let tinted = areas(&seen, ground);
        let covers = |area: &Vec<[f32; 2]>| near(area[0], from) && near(area[2], to);
        assert!(tinted.iter().any(covers), "{tinted:?}");
        let cross = lines(&seen, GAUGE_RED, 1.5);
        assert_eq!(cross.len(), 2);
        assert!(near(cross[0][0], from) && near(cross[0][1], to));
        assert!(near(cross[1][0], [to[0], from[1]]) && near(cross[1][1], [from[0], to[1]]));
    }
}
