// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A hardware unit works the deck. A pseudo terminal stands for its cable.

use std::io::Write as _;
use std::sync::mpsc::{SendError, Sender, channel};

use avionics_afcs::demand::ServoDemand;
use avionics_base::readings::{Kilohertz, Percent, Unit, UnitKind};
use avionics_base::step::{Events, Pacer};
use avionics_base::time::STEP;
use avionics_base::transponder::Squawk;
use avionics_base::tuning::{Listen, Tune};
use serialport::{SerialPort as _, TTYPort};
use sim1000_avionics::audio_panel::{self, Key};
use sim1000_avionics::radios::Which;
use sim1000_cockpit::Turn;

use super::*;
use crate::demo::Aircraft;
use crate::panels::PanelPorts;

/// What the deck asks of a radio.
#[derive(Debug, PartialEq)]
enum Asked {
    Tune(Tune),
    Listen(Listen),
}

/// The demonstration, until a radio is asked for something or it has gone on for long enough.
struct Watched<'a> {
    aircraft: Aircraft,
    /// None once its plug was pulled.
    unit: Option<TTYPort>,
    /// What the unit says, once.
    says: &'static [u8],
    /// The turn in which its plug is pulled.
    pulled: Option<u32>,
    pane: &'a Pane,
    turn: u32,
    /// The turn in which it is enough.
    last: u32,
    asked: Sender<Asked>,
}

impl Watched<'_> {
    fn hear(&self, asked: Asked) -> Result<(), SendError<Asked>> {
        self.pane.close();
        self.asked.send(asked)
    }
}

/// The deck asks nothing before it has heard to what the radios are set, so the unit waits for this turn.
const FIRST: u32 = 5;

impl Simulator for Watched<'_> {
    const NAME: &'static str = Aircraft::NAME;
    const SILENT: Self::Simulation = Aircraft::SILENT;
    const HAS_SERVOS: bool = Aircraft::HAS_SERVOS;
    type Simulation = <Aircraft as Simulator>::Simulation;
    type Heard = Duration;
    type Seen = <Aircraft as Simulator>::Seen;

    /// For the deck every turn is one step long, however slowly a busy computer goes on: how long a key is held is
    /// counted in turns, and a second has fifty.
    fn turn_blocking(&mut self, now: Instant) -> Result<Duration, FlightError> {
        self.turn = self.turn.wrapping_add(1);
        if self.turn == FIRST {
            self.unit.as_mut().unwrap().write_all(self.says).unwrap();
        }
        if self.pulled == Some(self.turn) {
            self.unit = None;
        }
        if self.turn == self.last {
            self.pane.close();
        }
        self.aircraft.turn_blocking(now)?;
        Ok(STEP)
    }

    fn simulation(heard: &Self::Heard) -> Self::Simulation {
        Aircraft::simulation(heard)
    }

    fn is_paused(simulation: Self::Simulation) -> bool {
        Aircraft::is_paused(simulation)
    }

    fn turn(
        &mut self,
        heard: &Self::Heard,
        pacer: &mut Pacer,
        events: &mut Events,
    ) -> Turn<Self::Seen> {
        self.aircraft.turn(heard, pacer, events)
    }

    fn tune(&mut self, tune: &Tune, _: Instant) -> Result<(), impl std::fmt::Display> {
        self.hear(Asked::Tune(*tune))
    }

    fn listen(&mut self, listen: &Listen, _: Instant) -> Result<(), impl std::fmt::Display> {
        self.hear(Asked::Listen(*listen))
    }

    fn fly(&mut self, demand: &ServoDemand, now: Instant) {
        self.aircraft.fly(demand, now);
    }

    fn squawk(&mut self, squawk: &Squawk, now: Instant) -> Result<(), impl std::fmt::Display> {
        self.aircraft.squawk(squawk, now)
    }
}

/// The cable of a unit on the left, and who hears it.
fn plugged_in() -> (TTYPort, Panels) {
    let (unit, mut port) = TTYPort::pair().unwrap();
    port.set_exclusive(false).unwrap();
    let name = port.name().unwrap();
    drop(port);
    let wanted = Arguments {
        // A pseudo terminal has no speed.
        panels: Some(PanelPorts {
            left: Some(name),
            right: None,
            speed: 0,
        }),
        ..Arguments::default()
    };
    let panels = Panels::listen(&wanted).unwrap();
    panels.until_one_is_there_blocking();
    (unit, panels)
}

/// What a radio is asked for when the left unit `says` this: from the line on the cable, through the deck, to the radio.
/// Its plug may be `pulled` after so many turns, and after `last` turns it is enough.
fn asked_by(says: &'static [u8], pulled: Option<u32>, last: u32) -> Option<Asked> {
    let pane = Pane::new(&[]);
    let nobody = ([127, 0, 0, 1], 0).into();
    let (unit, panels) = plugged_in();
    let mut kept = Kept::read_blocking(&arguments(nobody)).unwrap();
    let mut serving = Serving::new(nobody, [Black, Black], || {}).unwrap();
    let (sent, asked) = channel();
    let watched = Watched {
        aircraft: Aircraft::new(),
        unit: Some(unit),
        says,
        pulled,
        pane: &pane,
        turn: 0,
        last,
        asked: sent,
    };
    let cabin = Cabin {
        panels,
        ..cabin(&pane, Speaker::default())
    };
    go_on_blocking(
        watched,
        &mut serving,
        &mut kept,
        cabin,
        &mut FlightData::default(),
        Pace::new(PICTURE),
        None,
    )
    .unwrap();
    asked.try_recv().ok()
}

/// More turns than any of this takes, also on a busy computer.
const LONG: u32 = 3_000;

const fn first(kind: UnitKind) -> Unit {
    Unit { kind, number: 1 }
}

/// Both radios of the demonstration have something to exchange.
fn com(active: f64, standby: Option<f64>) -> Asked {
    Asked::Tune(Tune {
        radio: first(UnitKind::Com),
        active: Some(Kilohertz(active)),
        standby: standby.map(Kilohertz),
    })
}

/// [2: SYS-033]
#[test]
fn the_transfer_key_of_a_unit_exchanges_the_frequencies() {
    let asked = asked_by(b"BTN_COM_FF=1\nBTN_COM_FF=0\n", None, LONG);
    assert_eq!(asked, Some(com(121_900.0, Some(118_300.0))));
}

/// Held for two seconds the key sets the frequency for emergencies. A plug that is pulled before that lets nobody
/// have done anything, neither that nor the exchange that a release brings.
///
/// [2: SYS-034] [2: SYS-033 failure]
#[test]
fn a_key_that_is_held_counts_only_for_as_long_as_its_unit_is_there() {
    let held = asked_by(b"BTN_COM_FF=1\n", None, LONG);
    assert_eq!(held, Some(com(121_500.0, None)));
    let pulled = asked_by(b"BTN_COM_FF=1\n", Some(FIRST + 20), FIRST + 150);
    assert_eq!(pulled, None);
}

/// [2: SYS-018]
#[test]
fn the_knob_of_a_unit_makes_a_radio_lower() {
    let lower = Asked::Listen(Listen {
        radio: first(UnitKind::Nav),
        volume: Some(Percent(49.0)),
        squelch_off: None,
        ident_audio: None,
    });
    assert_eq!(asked_by(b"ENC_NAV_VOL_DN\n", None, LONG), Some(lower));
}

/// A key for the microphones that is held gives each pilot a radio with the next one, and with its plug pulled the unit
/// holds none.
#[test]
fn a_unit_that_is_gone_holds_no_key_of_the_audio_panel() {
    let pane = Pane::new(&[]);
    let (mut unit, panels) = plugged_in();
    let mut cabin = Cabin {
        panels,
        ..cabin(&pane, Speaker::default())
    };
    let mut aircraft = Aircraft::new();
    let mut beside = Beside::new();
    let mut go_on = || {
        aircraft.turn_blocking(Instant::now()).unwrap();
        cabin.work(&mut beside);
        let turn = |pacer: &mut Pacer, events: &mut Events| aircraft.turn(&STEP, pacer, events);
        beside.go_on(turn).unwrap();
        let talks_on = beside.audio_panel().talks_on();
        beside.has_acted().then_some(talks_on)
    };
    // What is done before there is an aircraft is lost.
    for _ in 0..FIRST {
        assert_eq!(go_on(), None);
    }
    let mut then_talks_on = || {
        let end = Instant::now() + Duration::from_secs(30);
        std::iter::repeat_with(&mut go_on)
            .take_while(|_| Instant::now() < end)
            .find_map(|heard| heard)
    };
    let press_the_other = || {
        let key = Key::Talk(Which::Second);
        pane.work(Hand {
            on: Display::Flight,
            act: Act::Audio(audio_panel::Hand::Press(key)),
        });
    };
    unit.write_all(b"BTN_MIC1=1\n").unwrap();
    assert_eq!(then_talks_on(), Some([true, false]));
    press_the_other();
    assert_eq!(then_talks_on(), Some([true, true]));
    drop(unit);
    assert_eq!(then_talks_on(), Some([true, true]), "the plug is pulled");
    press_the_other();
    assert_eq!(then_talks_on(), Some([false, true]));
}
