// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
mod chimes;
mod ends;
mod mute;
mod softkey;

use avionics_base::cause::FaultKind;
use avionics_base::readings::{
    Amperes, Battery, Bus, Failure, Pounds, PoundsPerSquareInch, Quantity, Radio, Report as Fault,
    Tank,
};

use super::*;
use crate::crew_alerts::Cause::{
    self, HighVolts, LowFuelLeft, LowFuelRight, LowVolts, OilPressure, StandbyBattery,
};
use crate::crew_alerts::Level::{self, Caution, Warning};

const GALLON_LB: f64 = 6.0;

fn is<T: Quantity>(value: f64) -> Reading<T> {
    Reading::measured(value, Range::new(-1_000.0, 1_000.0).unwrap())
}

/// The unit that hears the sensors of the engine, the tanks and the batteries.
#[derive(Clone, Copy, PartialEq)]
enum Interface {
    Works,
    /// It is not there, as without power.
    Gone,
    /// It was last heard at this instant.
    Silent(Time),
    Faulty,
}

/// A deck in an aircraft whose units say this, with every value in its limits at first.
struct Aircraft {
    deck: Box<Deck>,
    now: Time,
    events: Events,
    interface: Interface,
    psi: Reading<PoundsPerSquareInch>,
    /// Gallons.
    left: Reading<Pounds>,
    right: Reading<Pounds>,
    main: Reading<Volts>,
    standby: Reading<Amperes>,
    /// What the displays get.
    supplies: [f64; 2],
    /// The radios, each with the instant at which it was heard last if it is silent.
    radios: [(UnitKind, u8, Option<Time>); 4],
    /// Those that say themselves that they have failed.
    broken: Vec<(UnitKind, u8)>,
}

impl Aircraft {
    fn new() -> Self {
        Self {
            deck: Box::default(),
            now: Time::START,
            events: Events::new(),
            interface: Interface::Works,
            psi: is(70.0),
            left: is(20.0 * GALLON_LB),
            right: is(20.0 * GALLON_LB),
            main: is(28.0),
            standby: is(1.0),
            supplies: [28.0; 2],
            radios: [
                (UnitKind::Com, 1, None),
                (UnitKind::Com, 2, None),
                (UnitKind::Nav, 1, None),
                (UnitKind::Nav, 2, None),
            ],
            broken: Vec::new(),
        }
    }

    /// One that has flown for a minute with everything in its limits.
    fn in_flight() -> Self {
        let mut aircraft = Self::new();
        aircraft.go(60);
        assert_eq!(aircraft.causes(), []);
        aircraft
    }

    /// Goes on by a step of this length, with these hands.
    fn step(&mut self, by: Duration, hands: &[Hand]) {
        self.now = self.now.after(by);
        let now = self.now;
        let one = NonZeroU8::MIN;
        let two = one.saturating_add(1);
        let measured = match self.interface {
            Interface::Silent(at) => at,
            _ => now,
        };
        let engine = Engine {
            speed: is(900.0),
            oil_pressure: self.psi,
            ..Engine::of(one)
        };
        let tank = |tank, fuel| {
            let tank = Tank {
                fuel,
                ..Tank::of(tank)
            };
            Message::measured(measured, UnitKind::EngineInterface, 1, tank)
        };
        let battery = Battery {
            current: self.standby,
            ..Battery::of(two)
        };
        let bus = Bus {
            volts: self.main,
            ..Bus::default()
        };
        let [first, second] = self.supplies;
        let supplies = [(1, first), (2, second)].map(|(number, supply)| {
            let report = Report {
                supply: volts(supply),
                ..Report::default()
            };
            Message::measured(now, UnitKind::Display, number, report)
        });
        let radios = self.radios.map(|(kind, number, since)| {
            let radio = Radio {
                active: if self.broken.contains(&(kind, number)) {
                    Reading::failed(Failure::Told)
                } else {
                    Reading::measured(118_000.0, Range::new(100_000.0, 140_000.0).unwrap())
                },
                ..Radio::default()
            };
            Message::measured(since.unwrap_or(now), kind, number, radio)
        });
        let fault = Fault {
            fault: Reading::told(FaultKind::Hardware),
        };
        let is_there = usize::from(self.interface != Interface::Gone);
        let both = if is_there == 1 { 2 } else { 0 };
        let is_faulty = usize::from(self.interface == Interface::Faulty);
        let readings = Readings {
            engines: &[Message::measured(
                measured,
                UnitKind::EngineInterface,
                1,
                engine,
            )][..is_there],
            tanks: &[tank(one, self.left), tank(two, self.right)][..both],
            batteries: &[Message::measured(
                measured,
                UnitKind::EngineInterface,
                1,
                battery,
            )][..is_there],
            buses: &[Message::measured(now, UnitKind::Bus, 1, bus)],
            faults: &[Message::measured(now, UnitKind::EngineInterface, 1, fault)][..is_faulty],
            displays: &supplies,
            radios: &radios,
            ..Readings::NONE
        };
        let handed = HandedOver::new(self.events.last(), &readings);
        self.deck.step(now, handed, hands, &EmptyNavDb).unwrap();
    }

    /// Goes on for so many seconds, a second at a time.
    fn go(&mut self, seconds: u32) {
        for _ in 0..seconds {
            self.step(Duration::from_secs(1), &[]);
        }
    }

    fn causes(&self) -> Vec<Cause> {
        let all = self.deck.crew_alerts().all();
        all.map(|alert| alert.cause).collect()
    }

    /// The levels of those that wait for the crew.
    fn waiting(&self) -> Vec<Level> {
        let all = self.deck.crew_alerts().all();
        all.filter(|alert| !alert.is_acknowledged)
            .map(|alert| alert.level)
            .collect()
    }

    /// Whether the alert is there after one more step.
    fn next_has(&mut self, cause: Cause) -> bool {
        self.step(STEP, &[]);
        self.causes().contains(&cause)
    }
}

/// [2: ANN-332 limit]
#[test]
fn the_oil_pressure_in_either_red_band_is_a_warning() {
    for (psi, warns) in [
        (0.0, true),
        (20.0, true),
        (20.1, false),
        (50.0, false),
        (114.9, false),
        (115.0, true),
        // Beyond the scale the pointer stands at its end.
        (150.0, true),
    ] {
        let mut aircraft = Aircraft::in_flight();
        aircraft.psi = is(psi);
        assert_eq!(aircraft.next_has(OilPressure), warns, "{psi}");
        let expected: &[Level] = if warns { &[Warning] } else { &[] };
        assert_eq!(aircraft.waiting(), expected);
    }
}

/// [2: ANN-333 limit]
#[test]
fn the_main_bus_warns_below_one_voltage_and_from_another_one_on() {
    for (value, causes) in [
        (0.0, &[LowVolts][..]),
        (24.4, &[LowVolts]),
        (24.5, &[]),
        (28.0, &[]),
        (31.4, &[]),
        (31.5, &[HighVolts]),
        (40.0, &[HighVolts]),
    ] {
        let mut aircraft = Aircraft::in_flight();
        aircraft.main = is(value);
        aircraft.step(STEP, &[]);
        assert_eq!(aircraft.causes(), causes, "{value}");
        assert!(aircraft.waiting().iter().all(|level| *level == Warning));
    }
}

/// [2: ANN-334 limit] [2: EIS-060]
#[test]
fn a_tank_is_low_once_it_was_low_for_a_minute() {
    let mut aircraft = Aircraft::in_flight();
    aircraft.right = is(5.1 * GALLON_LB);
    aircraft.left = is(5.0 * GALLON_LB);
    aircraft.step(STEP, &[]);
    aircraft.go(59);
    assert_eq!(aircraft.causes(), []);
    // It moved in the tank: the minute begins anew.
    aircraft.left = is(5.1 * GALLON_LB);
    aircraft.step(STEP, &[]);
    aircraft.left = is(0.0);
    aircraft.step(STEP, &[]);
    aircraft.go(59);
    assert_eq!(aircraft.causes(), []);
    aircraft.go(1);
    assert_eq!(aircraft.causes(), [LowFuelLeft]);
    assert_eq!(aircraft.waiting(), [Caution]);
    aircraft.right = is(1.0 * GALLON_LB);
    aircraft.step(STEP, &[]);
    aircraft.go(60);
    assert_eq!(aircraft.causes(), [LowFuelRight, LowFuelLeft]);
}

/// [2: ANN-335 limit]
#[test]
fn a_standby_battery_that_gives_current_is_a_caution() {
    for (amperes, warns) in [(1.0, false), (0.0, false), (-0.5, false), (-0.6, true)] {
        let mut aircraft = Aircraft::in_flight();
        aircraft.standby = is(amperes);
        assert_eq!(aircraft.next_has(StandbyBattery), warns, "{amperes}");
    }
}

/// [2: ANN-010] [2: ANN-337]
#[test]
fn what_is_there_when_the_power_comes_needs_no_acknowledgement() {
    let mut aircraft = Aircraft::new();
    aircraft.psi = is(0.0);
    aircraft.left = is(0.0);
    aircraft.interface = Interface::Gone;
    // The unit that hears the sensors begins some seconds after the displays.
    aircraft.go(5);
    assert_eq!(aircraft.causes(), []);
    aircraft.interface = Interface::Works;
    aircraft.step(STEP, &[]);
    assert_eq!(aircraft.causes(), [OilPressure, LowFuelLeft]);
    assert_eq!(aircraft.waiting(), []);
    assert_eq!(aircraft.deck.crew_alerts().came(), None);
    // What comes after it does.
    aircraft.main = is(20.0);
    aircraft.step(STEP, &[]);
    assert_eq!(aircraft.waiting(), [Warning]);
}

/// [2: ANN-337 limit]
#[test]
fn what_a_sensor_tells_first_long_after_the_power_came_is_new() {
    for (seconds, expected) in [(10, &[][..]), (11, &[Warning])] {
        let mut aircraft = Aircraft::new();
        aircraft.psi = Reading::no_data();
        // The first step takes no time.
        aircraft.step(STEP, &[]);
        aircraft.go(seconds - 1);
        aircraft.psi = is(0.0);
        aircraft.go(1);
        assert_eq!(aircraft.causes(), [OilPressure]);
        assert_eq!(aircraft.waiting(), expected, "{seconds}");
    }
}

/// A flight in which everything was wrong, with nothing acknowledged, and then a new one.
///
/// [2: ANN-337] [2: ANN-337 failure]
#[test]
fn a_new_flight_takes_no_alert_over_from_the_one_before() {
    let after_a_bad_flight = || {
        let mut aircraft = Aircraft::in_flight();
        aircraft.psi = is(0.0);
        aircraft.left = is(0.0);
        aircraft.main = is(20.0);
        aircraft.standby = is(-5.0);
        aircraft.go(61);
        assert_eq!(aircraft.waiting(), [Warning, Warning, Caution, Caution]);
        aircraft.deck.new_flight();
        assert_eq!(aircraft.causes(), []);
        aircraft
    };
    // All is well in it.
    let mut aircraft = after_a_bad_flight();
    let well = Aircraft::new();
    (aircraft.psi, aircraft.left) = (well.psi, well.left);
    (aircraft.main, aircraft.standby) = (well.main, well.standby);
    for _ in 0..70 {
        aircraft.go(1);
        assert_eq!(aircraft.causes(), []);
        assert_eq!(aircraft.deck.crew_alerts().came(), None);
    }
    aircraft.psi = is(0.0);
    aircraft.step(STEP, &[]);
    assert_eq!(aircraft.waiting(), [Warning]);

    // What is wrong in it was so when it began, also where its sensor tells that some seconds later.
    let mut aircraft = after_a_bad_flight();
    aircraft.left = Reading::no_data();
    aircraft.go(1);
    assert_eq!(aircraft.causes(), [LowVolts, OilPressure, StandbyBattery]);
    aircraft.go(8);
    aircraft.left = is(0.0);
    aircraft.go(1);
    assert_eq!(aircraft.causes().len(), 4);
    assert_eq!(aircraft.waiting(), []);
    assert_eq!(aircraft.deck.crew_alerts().came(), None);

    // A sensor that has failed tells nothing of the flight before.
    let mut aircraft = after_a_bad_flight();
    aircraft.psi = Reading::no_data();
    aircraft.interface = Interface::Faulty;
    aircraft.go(70);
    assert_eq!(aircraft.causes(), []);
}

/// The alerts are those of the system: one display that loses its power takes none with it.
#[test]
fn the_alerts_go_when_neither_display_has_power_and_not_before() {
    let mut aircraft = Aircraft::in_flight();
    aircraft.psi = is(0.0);
    aircraft.step(STEP, &[]);
    for supplies in [[0.0, 28.0], [28.0, 28.0], [28.0, 0.0]] {
        aircraft.supplies = supplies;
        aircraft.step(STEP, &[]);
        assert_eq!(aircraft.waiting(), [Warning], "{supplies:?}");
    }
    aircraft.supplies = [0.0; 2];
    aircraft.step(STEP, &[]);
    assert_eq!(aircraft.causes(), []);
    aircraft.supplies = [28.0; 2];
    aircraft.step(STEP, &[]);
    assert_eq!(aircraft.causes(), [OilPressure]);
    assert_eq!(aircraft.waiting(), []);
}
