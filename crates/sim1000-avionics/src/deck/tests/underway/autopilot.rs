// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The autopilot that is bound to this deck: what the hands, the yoke, the radios and the plan do to it, and what the
//! deck does of its answers. How it flies is tested where it is written.

use core::time::Duration;

use avionics_afcs::modes::{Lateral, Vertical};
use avionics_afcs::shown::{Reference, ServoTest, Shown};
use avionics_base::readings::{
    Axis, Display as Supply, NavSignal, Report, Servo, TrimSwitch, Volts, Yoke,
};

use super::direct_to::Crew;
use super::*;
use crate::autopilot::installation::{OF_172S, read};
use crate::autopilot::{AutopilotKey, Sign};

mod displays;
mod keys;
mod led;
mod protections;
mod reads;
mod review;
mod sounds;
mod yoke;

/// So long the test of the servos takes, and a step more.
const TESTED: Duration = Duration::from_millis(8_040);

/// Which buttons of the yoke are held.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Held {
    disconnect: bool,
    go_around: bool,
    arm: bool,
}

const DISCONNECT: Held = Held {
    disconnect: true,
    go_around: false,
    arm: false,
};
const GO_AROUND: Held = Held {
    disconnect: false,
    go_around: true,
    arm: false,
};
const ARM: Held = Held {
    disconnect: false,
    go_around: false,
    arm: true,
};

fn servos(now: Time, is_ready: bool) -> [Message<Servo>; 3] {
    [Axis::Roll, Axis::Pitch, Axis::PitchTrim].map(|axis| {
        let body = Servo {
            is_ready: Reading::told(is_ready),
            ..Servo::default()
        };
        Message::measured(now, UnitKind::Servo(axis), 1, body)
    })
}

fn yoke(at: Time, held: Held) -> Message<Yoke> {
    let trim = TrimSwitch {
        arm: held.arm,
        up: false,
        down: false,
    };
    let body = Yoke {
        disconnect: Reading::told(held.disconnect),
        go_around: Reading::told(held.go_around),
        trim: Reading::told(trim),
        ..Yoke::default()
    };
    Message::measured(at, UnitKind::Yoke, 1, body)
}

fn supply(now: Time, number: u8, is_on: bool) -> Message<Supply> {
    let volts = if is_on { 28.0 } else { 0.0 };
    let body = Supply {
        supply: Reading::<Volts>::measured(volts, Range::new(0.0, 40.0).unwrap()),
        ..Supply::default()
    };
    Message::measured(now, UnitKind::Display, number, body)
}

/// An aircraft high in the air with the autopilot of its data file.
struct Aboard {
    crew: Crew,
    /// What the servos say of themselves. None: they say nothing.
    are_ready: Option<bool>,
    airspeed_kt: f64,
    climbs_fpm: f64,
    bank_deg: f64,
    held: Held,
    /// These were held for less than a step.
    was_held: Option<Held>,
    signals: [Option<NavSignal>; 2],
    /// Whether the displays have power, from the left.
    powered: [bool; 2],
    /// What the units say of themselves that has failed.
    faults: Vec<Message<Report>>,
}

impl Aboard {
    /// With this crew, and an autopilot that has just been given power.
    fn of(mut crew: Crew) -> Self {
        let installed = read(OF_172S).unwrap().installation.checked().unwrap();
        crew.flight.deck.install_autopilot(installed);
        crew.flight.says.altitude_ft = Some(4_000.0);
        crew.flight.says.pitch_deg = Some(2.0);
        crew.flight.says.nose_deg = Some(0.0);
        crew.flight.says.east_deg = Some(0.0);
        Self {
            crew,
            are_ready: Some(true),
            airspeed_kt: 110.0,
            climbs_fpm: 0.0,
            bank_deg: 0.0,
            held: Held::default(),
            was_held: None,
            signals: [None; 2],
            powered: [true; 2],
            faults: Vec::new(),
        }
    }

    /// On the way along the plan to ONE, with servos that have passed their test.
    fn new() -> Self {
        let mut crew = Crew::with(Display::Flight, &[&two_points]);
        crew.flight.activate(1);
        let mut aboard = Self::of(crew);
        aboard.goes_on(TESTED);
        assert_eq!(aboard.autopilot().servos.test, ServoTest::Passed);
        aboard
    }

    /// Hands `work` what the units of the aircraft say now.
    fn says<T>(&mut self, work: impl FnOnce(&mut Crew, &Readings<'_>) -> T) -> T {
        let Flight { now, at, says, .. } = self.crew.flight;
        // In the middle of the step that ends now.
        let within = Time::from_micros(now.micros().saturating_sub(10_000));
        let servos = self.are_ready.map(|is_ready| servos(now, is_ready));
        let was_held = self.was_held.take().map(|held| yoke(within, held));
        let yokes: Vec<_> = was_held.into_iter().chain([yoke(now, self.held)]).collect();
        let heard = self.signals.into_iter().zip(1..);
        let heard = heard.filter_map(|(signal, number)| Some((signal?, number)));
        let signals: Vec<_> = heard
            .map(|(signal, number)| Message::measured(now, UnitKind::Nav, number, signal))
            .collect();
        let [left, right] = self.powered;
        let displays = [supply(now, 1, left), supply(now, 2, right)];
        let air = AirData {
            airspeed: is(Some(self.airspeed_kt), 0.0, 300.0),
            vertical_speed: is(Some(self.climbs_fpm), -9_000.0, 9_000.0),
            ..says.air()
        };
        let attitude = Attitude {
            pitch: is(says.pitch_deg, -90.0, 90.0),
            bank: is(Some(self.bank_deg), -180.0, 180.0),
            ..Attitude::default()
        };
        let crew = &mut self.crew;
        says.hand(at, now, |base| {
            let readings = Readings {
                servos: servos.as_ref().map_or(&[], |servos| &servos[..]),
                yokes: &yokes,
                signals: &signals,
                displays: &displays,
                faults: &self.faults,
                air: &[Message::measured(now, UnitKind::AirData, 1, air)],
                attitude: &[Message::measured(now, UnitKind::Attitude, 1, attitude)],
                ..*base
            };
            work(crew, &readings)
        })
    }

    /// Takes a step in which these hands do something.
    fn hands(&mut self, hands: &[Hand]) -> Result<(), DeckError> {
        let flight = &mut self.crew.flight;
        flight.now = flight.now.after(STEP);
        self.says(|crew, readings| {
            let Crew {
                flight, database, ..
            } = crew;
            let handed = HandedOver::new(flight.events.last(), readings);
            flight.deck.step(flight.now, handed, hands, &**database)
        })
    }

    /// Takes a step in which this is done on one of the displays.
    fn works_on(&mut self, on: Display, acts: &[Act]) {
        let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
        self.hands(&hands).unwrap();
    }

    fn works(&mut self, acts: &[Act]) {
        self.works_on(Display::Flight, acts);
    }

    /// Presses a key of the autopilot.
    fn presses(&mut self, key: AutopilotKey) {
        self.works(&[Act::Autopilot(key)]);
    }

    /// These buttons of the yoke are held for less than a step.
    fn taps(&mut self, held: Held) {
        self.was_held = Some(held);
        self.works(&[]);
    }

    fn goes_on(&mut self, time: Duration) {
        let until = self.crew.flight.now.after(time);
        while self.crew.flight.now < until {
            self.works(&[]);
        }
    }

    /// What the flight display shows of the autopilot.
    fn seen(&self) -> crate::autopilot::Autopilot {
        let display = self.crew.flight.deck.flight_display().unwrap();
        display.unit.shown().autopilot
    }

    /// What the autopilot says of itself.
    fn autopilot(&self) -> Shown {
        self.crew.flight.deck.coupled.shown().unwrap()
    }

    /// The modes that are active while the director is on.
    fn modes(&self) -> Option<(Lateral, Vertical)> {
        let director = self.autopilot().director?;
        Some((director.lateral, director.vertical))
    }

    /// The bank for which the servos are asked.
    fn banks(&self) -> f64 {
        let demand = self.crew.flight.deck.servo_demand().unwrap();
        demand.follow.unwrap().roll_deg
    }
}
