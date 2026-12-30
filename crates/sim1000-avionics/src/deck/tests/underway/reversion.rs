// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! One display fails, is cut off or is switched over, and the other one shows what the crew flies by.

use core::time::Duration;

use avionics_base::cause::FaultKind;
use avionics_base::readings::{
    Cylinder, Display as Told, Engine, Picture, Radio, Report as Fault, Transponder, Volts,
};
use avionics_base::step::Happening;
use avionics_base::transponder::{Code, Mode};

use super::*;
use crate::engine_strip::is_dark;
use crate::multi_function_display::MultiFunctionDisplay;
use crate::nearest::tests::{Around, around};

const LEFT: Display = Display::Flight;
const RIGHT: Display = Display::MultiFunction;

/// How a display stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Works,
    /// Nobody says anything of it.
    Untold,
    NoPower,
    /// It has power and shows nothing.
    Stopped,
}
use State::{NoPower, Stopped, Untold, Works};

/// The two displays and what flies them.
struct Cockpit {
    flight: Flight,
    /// From the left.
    displays: [State; 2],
    /// The display of this number is reported as silent.
    silent: Option<u8>,
    /// The pressure of the oil, as told by the unit of the engine.
    psi: f64,
    /// How hot the exhausts are in degrees Celsius. None: nobody says anything of them.
    exhausts: Option<f64>,
    /// Which radio the crew talks on, and the frequency of both. None: nobody says anything of them.
    talks_on: Option<(u8, u32)>,
    /// What is around the airplane, and how often that was asked for.
    database: Around,
    /// The codes that the transponder was asked for.
    codes: Vec<Code>,
}

impl Cockpit {
    fn new() -> Self {
        let mut cockpit = Self::of(Flight::new(&[&two_points]));
        cockpit.flight.says.altitude_ft = Some(2_000.0);
        cockpit.go(&[]);
        cockpit
    }

    fn of(flight: Flight) -> Self {
        Self {
            flight,
            displays: [Works; 2],
            silent: None,
            psi: 70.0,
            exhausts: None,
            talks_on: None,
            database: around(Vec::new(), Vec::new()),
            codes: Vec::new(),
        }
    }

    /// Takes a step in which these hands do something.
    fn go(&mut self, hands: &[Hand]) {
        self.flight.now = self.flight.now.after(STEP);
        self.step(hands);
    }

    /// Goes on by so many steps in which nobody does anything.
    fn wait(&mut self, time: Duration) {
        let until = self.flight.now.after(time);
        while self.flight.now < until {
            self.go(&[]);
        }
    }

    fn step(&mut self, hands: &[Hand]) {
        let flight = &mut self.flight;
        let (now, deck, last) = (flight.now, &mut flight.deck, flight.events.last());
        let volts = |volts| Reading::<Volts>::measured(volts, Range::new(0.0, 40.0).unwrap());
        let mut displays = Vec::new();
        for (state, number) in self.displays.into_iter().zip([1, 2]) {
            let (supply, picture) = match state {
                Works => (volts(28.0), Reading::told(Picture::Shown)),
                NoPower => (volts(0.0), Reading::no_data()),
                Stopped => (volts(28.0), Reading::told(Picture::Dark)),
                Untold => continue,
            };
            let told = Told { picture, supply };
            displays.push(Message::measured(now, UnitKind::Display, number, told));
        }
        let silent = Fault {
            fault: Reading::told(FaultKind::Silent),
        };
        let silent = |number| Message::measured(now, UnitKind::Display, number, silent);
        let faults = self.silent.map(silent);
        let transponder = Transponder {
            code: Reading::told(Code::VISUAL),
            mode: Reading::told(Mode::Altitude),
            ..Transponder::default()
        };
        let engine = Engine {
            speed: is(Some(2_400.0), 0.0, 5_000.0),
            oil_pressure: is(Some(self.psi), 0.0, 200.0),
            ..Engine::of(NonZeroU8::MIN)
        };
        let exhausts = self.exhausts.map(|celsius| heated(now, celsius));
        let radio = |(transmits, khz): (u8, u32), number: u8| {
            let khz = is(Some(f64::from(khz)), 100_000.0, 140_000.0);
            let radio = Radio {
                active: khz,
                standby: khz,
                selected_to_transmit: Reading::told(number == transmits),
                ..Radio::default()
            };
            Message::measured(now, UnitKind::Com, number, radio)
        };
        let radios = self
            .talks_on
            .map(|on| [1, 2].map(|number| radio(on, number)));
        let radios = radios.as_ref().map_or(&[][..], |radios| &radios[..]);
        flight.says.hand(flight.at, now, |base| {
            let readings = Readings {
                radios,
                engines: &[Message::measured(now, UnitKind::EngineInterface, 1, engine)],
                cylinders: exhausts.as_slice(),
                transponders: &[Message::measured(
                    now,
                    UnitKind::Transponder,
                    1,
                    transponder,
                )],
                displays: &displays,
                faults: faults.as_slice(),
                ..*base
            };
            let handed = HandedOver::new(last, &readings);
            deck.step(now, handed, hands, &self.database).unwrap();
        });
        let asked = flight.deck.squawks().and_then(|squawk| squawk.code);
        self.codes.extend(asked);
        // Never are there no flight instruments while a display works.
        let is_one = self
            .displays
            .iter()
            .any(|state| matches!(state, Works | Untold));
        let shows = Display::ALL
            .iter()
            .any(|which| self.instruments(*which).is_some());
        assert_eq!(shows, is_one, "{:?}", self.displays);
    }

    /// Goes on with the displays in these states.
    fn with(&mut self, displays: [State; 2]) {
        self.displays = displays;
        self.go(&[]);
    }

    /// Presses the button of the audio panel.
    fn press(&mut self) {
        self.go(&[BACKUP]);
    }

    /// Which displays are in reversion, from the left. Each of them has the engine strip beside the instruments.
    fn mode(&self) -> [bool; 2] {
        Display::ALL.map(|which| {
            let is_on = self.flight.deck.is_in_reversion(which);
            let shown = self.instruments(which);
            assert_eq!(shown.is_some_and(|shown| shown.engine.is_some()), is_on);
            is_on
        })
    }

    /// The flight instruments on this display, if it shows them.
    fn instruments(&self, which: Display) -> Option<&FlightDisplay> {
        match self.flight.deck.screen(which)? {
            Screen::Flight(running) => Some(running.unit.shown()),
            Screen::Start(_) | Screen::Pages(_) => None,
        }
    }

    /// The pages of the other display, if it shows them.
    fn pages(&self) -> Option<&MultiFunctionDisplay> {
        let running = self.flight.deck.multi_function_display()?;
        Some(running.unit.shown())
    }
}

/// How hot the first exhaust is.
fn heated(now: Time, celsius: f64) -> Message<Cylinder> {
    let first = Cylinder {
        exhaust: is(Some(celsius), 0.0, 2_000.0),
        ..Cylinder::of(NonZeroU8::MIN, NonZeroU8::MIN)
    };
    Message::measured(now, UnitKind::EngineInterface, 1, first)
}

/// The button is on neither display, so the side does not matter.
const BACKUP: Hand = Hand {
    on: LEFT,
    act: Act::DisplayBackup,
};

/// [2: SYS-075]
#[test]
fn a_display_that_fails_puts_the_other_one_into_reversion_by_itself() {
    let mut cockpit = Cockpit::new();
    assert_eq!(cockpit.mode(), [false, false]);
    for fails in [NoPower, Stopped] {
        cockpit.with([fails, Works]);
        assert_eq!(cockpit.mode(), [false, true], "{fails:?}");
        cockpit.with([Works, fails]);
        assert_eq!(cockpit.mode(), [true, false], "{fails:?}");
        cockpit.with([Works, Works]);
        assert_eq!(cockpit.mode(), [false, false], "{fails:?}");
    }
}

/// [2: SYS-405]
#[test]
fn the_flight_display_that_no_longer_hears_the_other_one_goes_into_reversion_alone() {
    let mut cockpit = Cockpit::new();
    cockpit.silent = Some(2);
    for other in [Works, Untold, NoPower, Stopped] {
        cockpit.with([Works, other]);
        assert_eq!(cockpit.mode(), [true, false], "{other:?}");
    }
    cockpit.with([NoPower, Works]);
    assert_eq!(cockpit.mode(), [false, true]);
    cockpit.silent = None;
    cockpit.with([Works, Works]);
    assert_eq!(cockpit.mode(), [false, false]);
    // Of itself nobody tells it that.
    cockpit.silent = Some(1);
    cockpit.with([Works, Works]);
    assert_eq!(cockpit.mode(), [false, false]);
}

/// [2: SYS-079, CNS-047, CNS-196]
#[test]
fn the_button_puts_both_displays_into_reversion_at_once() {
    for on in Display::ALL {
        let mut cockpit = Cockpit::new();
        cockpit.go(&[Hand { on, ..BACKUP }]);
        assert_eq!(cockpit.mode(), [true, true]);
        cockpit.wait(Duration::from_secs(8));
        assert_eq!(cockpit.mode(), [true, true]);
        cockpit.go(&[Hand { on, ..BACKUP }]);
        cockpit.wait(Duration::from_secs(6));
        assert_eq!(cockpit.mode(), [false, false]);
    }
    // With one display dark it counts too, and shows when that one is back.
    let mut cockpit = Cockpit::new();
    cockpit.with([NoPower, Works]);
    cockpit.press();
    assert_eq!(cockpit.mode(), [false, true]);
    cockpit.with([Works, Works]);
    assert_eq!(cockpit.mode(), [true, true]);
}

/// [2: SYS-406 limit]
#[test]
fn the_button_ends_the_mode_after_five_seconds() {
    let mut cockpit = Cockpit::new();
    cockpit.press();
    cockpit.press();
    let almost = Duration::from_secs(5) - STEP;
    cockpit.wait(almost);
    assert_eq!(cockpit.mode(), [true, true]);
    cockpit.go(&[]);
    assert_eq!(cockpit.mode(), [false, false]);
    // Pressed again within the time it begins that anew.
    cockpit.press();
    cockpit.press();
    cockpit.wait(almost);
    cockpit.press();
    cockpit.wait(almost);
    assert_eq!(cockpit.mode(), [true, true]);
    cockpit.go(&[]);
    assert_eq!(cockpit.mode(), [false, false]);
    // Two presses count as two in one step, too.
    cockpit.go(&[BACKUP, BACKUP]);
    assert_eq!(cockpit.mode(), [true, true]);
    cockpit.wait(Duration::from_secs(5));
    assert_eq!(cockpit.mode(), [false, false]);
}

/// A display that failed keeps the other one in reversion, whatever the button says.
#[test]
fn the_button_does_not_end_the_reversion_of_a_failure() {
    let mut cockpit = Cockpit::new();
    cockpit.with([Works, NoPower]);
    for _ in 0..2 {
        cockpit.press();
    }
    cockpit.wait(Duration::from_secs(6));
    assert_eq!(cockpit.mode(), [true, false]);
}

/// The time to the end begins anew with a clock that was set back, and does not wait for the old instant.
#[test]
fn a_clock_that_is_set_back_does_not_hold_the_mode() {
    let mut cockpit = Cockpit::new();
    cockpit.wait(Duration::from_secs(8));
    cockpit.press();
    cockpit.press();
    let flight = &mut cockpit.flight;
    flight.now = Time::START;
    let set = flight
        .events
        .happen(flight.now, Of::Deck, Happening::ClockSet);
    flight.deck.hear(&set).unwrap();
    cockpit.wait(Duration::from_secs(4));
    assert_eq!(cockpit.mode(), [true, true]);
    cockpit.wait(Duration::from_secs(2));
    assert_eq!(cockpit.mode(), [false, false]);
}

/// [2: SYS-450]
#[test]
fn a_display_has_failed_when_it_is_told_and_the_button_is_forgotten_with_the_power_of_both() {
    let mut cockpit = Cockpit::new();
    // Nobody knows of a display: it works.
    for displays in [[Untold, Works], [Works, Untold], [Untold, Untold]] {
        cockpit.with(displays);
        assert_eq!(cockpit.mode(), [false, false], "{displays:?}");
    }
    // One that says itself that its screen is dark does not.
    cockpit.with([Stopped, Works]);
    assert!(cockpit.flight.deck.flight_display().is_none());
    cockpit.with([Works, Stopped]);
    assert!(cockpit.flight.deck.multi_function_display().is_none());
    cockpit.with([Works, Works]);
    cockpit.press();
    for dark in [[NoPower, Works], [Works, NoPower], [Works, Works]] {
        cockpit.with(dark);
    }
    assert_eq!(cockpit.mode(), [true, true]);
    cockpit.with([NoPower, NoPower]);
    assert_eq!(cockpit.mode(), [false, false]);
    cockpit.with([Works, Works]);
    assert_eq!(cockpit.mode(), [false, false]);
}

mod change;
mod flight_display;
mod once;
