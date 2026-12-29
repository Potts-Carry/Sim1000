// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Each unit judged by all that it says and reports.

use core::num::NonZeroU8;

use avionics_base::cause::FaultKind;
use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{
    AirData, Engine, Failure, Heading, NavSignal, Position, State, Transponder,
};

use super::super::*;
use crate::deck::Given;
use crate::faults::Faults;
use crate::system_page::units::{COUNT, in_sight};

/// What the units say of which each works.
struct Said {
    attitude: Attitude,
    heading: Heading,
    air: AirData,
    position: Position,
    transponder: Transponder,
    radio: Radio,
    signal: NavSignal,
    engine: Engine,
    faults: Vec<(UnitKind, u8, FaultKind)>,
    /// How long ago that was.
    since: Duration,
    /// The heads of the messages that a host has for faults.
    heads: Vec<&'static str>,
}

const FAILED: State = State::Failed(Failure::Told);

fn failed<Q: Quantity>() -> Reading<Q> {
    Reading::failed(Failure::Told)
}

impl Said {
    fn new() -> Self {
        Self {
            attitude: Attitude {
                pitch: is(0.0),
                bank: is(0.0),
                side_force: is(0.0),
                ..Attitude::default()
            },
            heading: Heading {
                magnetic: is(90.0),
                magnetometer: State::Valid,
            },
            air: AirData {
                airspeed: is(100.0),
                pressure_altitude: is(3_000.0),
                vertical_speed: is(0.0),
                ..AirData::default()
            },
            position: Position {
                latitude: is(37.0),
                longitude: is(-122.0),
                ..Position::default()
            },
            transponder: Transponder {
                is_on: Reading::told(true),
                ..Transponder::default()
            },
            radio: Radio {
                active: is(118_000.0),
                standby: is(119_000.0),
                ..Radio::default()
            },
            signal: NavSignal {
                hears_slope: Reading::told(false),
                ..NavSignal::default()
            },
            engine: Engine {
                speed: is(2_400.0),
                ..Engine::of(NonZeroU8::MIN)
            },
            faults: Vec::new(),
            since: Duration::ZERO,
            heads: Vec::new(),
        }
    }

    /// The units that do not work.
    fn crossed(&self) -> Vec<&'static str> {
        let now = Time::START.after(self.since);
        // The second radio of each kind and the second receiver say what the first says that is at work.
        let good = Self::new();
        let radio = |kind, number, radio| Message::measured(now, kind, number, radio);
        let place =
            |number, place| Message::measured(now, UnitKind::SatelliteReceiver, number, place);
        let faults = self.faults.iter().map(|(kind, number, fault)| {
            let fault = Reading::told(*fault);
            let report = avionics_base::readings::Report { fault };
            Message::measured(Time::START, *kind, *number, report)
        });
        let readings = Readings {
            attitude: &[Message::measured(now, UnitKind::Attitude, 1, self.attitude)],
            heading: &[Message::measured(now, UnitKind::Attitude, 1, self.heading)],
            air: &[Message::measured(now, UnitKind::AirData, 1, self.air)],
            position: &[place(1, self.position), place(2, good.position)],
            transponders: &[Message::measured(
                now,
                UnitKind::Transponder,
                1,
                self.transponder,
            )],
            radios: &[
                radio(UnitKind::Com, 1, self.radio),
                radio(UnitKind::Com, 2, good.radio),
                radio(UnitKind::Nav, 1, good.radio),
                radio(UnitKind::Nav, 2, good.radio),
            ],
            signals: &[Message::measured(now, UnitKind::Nav, 1, self.signal)],
            engines: &[Message::measured(
                now,
                UnitKind::EngineInterface,
                1,
                self.engine,
            )],
            faults: &faults.collect::<Vec<_>>(),
            ..Readings::NONE
        };
        let given = Given {
            now,
            readings: &readings,
            database: &EmptyNavDb,
        };
        let listed = Faults::of(|fault| self.heads.contains(&fault.head));
        assert_eq!(listed.iter().count(), self.heads.len());
        let both = [0, LINES].map(|above| in_sight(given, listed, above));
        let units: Vec<_> = both.into_iter().flatten().flatten().collect();
        assert_eq!(units.len(), COUNT);
        let crossed = units.into_iter().filter(|unit| !unit.works);
        crossed.map(|unit| unit.name).collect()
    }
}

/// What goes wrong with one unit.
type Fails = fn(&mut Said);

/// [2: SYS-094 normal] [2: SYS-454 normal] [2: SYS-454 failure]
#[test]
fn one_failed_value_is_enough_for_the_cross() {
    assert_eq!(Said::new().crossed(), Vec::<&str>::new());
    let cases: [(Fails, &str); 14] = [
        (|said| said.attitude.pitch = failed(), "AHRS1"),
        (|said| said.attitude.bank = failed(), "AHRS1"),
        (|said| said.attitude.side_force = failed(), "AHRS1"),
        (|said| said.heading.magnetometer = FAILED, "MAG1"),
        (|said| said.air.airspeed = failed(), "ADC1"),
        (|said| said.air.pressure_altitude = failed(), "ADC1"),
        (|said| said.air.vertical_speed = failed(), "ADC1"),
        (|said| said.position.latitude = failed(), "GPS1"),
        (|said| said.position.longitude = failed(), "GPS1"),
        (
            |said| said.transponder.is_on = Reading::failed(Failure::Told),
            "XPDR1",
        ),
        (
            |said| said.transponder.code = Reading::failed(Failure::Told),
            "XPDR1",
        ),
        (|said| said.radio.active = failed(), "COM1"),
        (|said| said.radio.standby = failed(), "COM1"),
        (
            |said| said.signal.hears_slope = Reading::failed(Failure::Told),
            "GS1",
        ),
    ];
    for (number, (fail, name)) in cases.into_iter().enumerate() {
        let mut said = Said::new();
        fail(&mut said);
        assert_eq!(said.crossed(), [name], "{number}");
    }
}

/// The probe for the temperature, and the heading that rests on the magnetometer, are other parts than the unit that
/// tells of them. A receiver that looks for satellites has no place yet and works.
///
/// [2: SYS-454 limit]
#[test]
fn what_is_not_the_fault_of_a_unit_leaves_its_check_mark() {
    let mut said = Said::new();
    said.air.outside_temperature = failed();
    said.heading.magnetic = failed();
    said.position = Position::default();
    // One that tests itself works.
    said.attitude.pitch = Reading::test(5.0, Range::new(-90.0, 90.0).unwrap());
    assert_eq!(said.crossed(), Vec::<&str>::new());
}

/// [2: SYS-454 failure]
#[test]
fn a_unit_with_which_all_sensors_have_failed_has_the_cross_and_not_that_of_a_single_one() {
    let mut said = Said::new();
    said.engine.oil_pressure = is(50.0);
    said.engine.speed = failed();
    assert_eq!(said.crossed(), Vec::<&str>::new());
    said.engine.oil_pressure = failed();
    assert_eq!(said.crossed(), ["EAU1"]);
    // The others that never said anything do not count, and any other one that works does.
    let works: [Fails; 2] = [
        |said| said.engine.oil_temperature = is(80.0),
        |said| said.engine.fuel_flow = is(50.0),
    ];
    for works in works {
        let mut said = Said::new();
        said.engine.speed = failed();
        works(&mut said);
        assert_eq!(said.crossed(), Vec::<&str>::new());
    }
}

/// A host can say that there is a fault in the words of its message, which then says of the unit what the page does.
///
/// [2: SYS-454 failure]
#[test]
fn a_unit_that_a_message_calls_inoperative_has_the_cross() {
    let cases: [(&str, &[&str]); 10] = [
        ("COM #1 INOP - VOLT", &["COM1"]),
        ("COM #2 INOP - SYNTH", &["COM2"]),
        ("NAV #2 INOP - INTRL", &["GS2", "NAV2"]),
        ("GPS #2 INOP - CAL", &["GPS2"]),
        ("EAU #1 INOP - SENS", &["EAU1"]),
        ("IAU #1 INOP - VOLT", &["IAU1"]),
        ("IAU #2 INOP - SERL", &["IAU2"]),
        // The module with the settings of a unit is another part.
        ("EAU #1 CM INOP - COMM", &[]),
        ("COM1 TEMP", &[]),
        ("AHRS1 CAL", &[]),
    ];
    for (head, names) in cases {
        let mut said = Said::new();
        said.heads.push(head);
        assert_eq!(said.crossed(), names, "{head}");
    }
}

/// [2: SYS-454 limit]
#[test]
fn a_report_that_is_not_sent_any_more_is_over() {
    for (kind, fault) in [
        (UnitKind::AirData, FaultKind::Hardware),
        (UnitKind::Com, FaultKind::PowerSupply),
    ] {
        let mut said = Said::new();
        said.faults.push((kind, 1, fault));
        said.since = Duration::from_secs(2);
        assert_eq!(said.crossed().len(), 1, "{kind:?}");
        said.since = Duration::from_secs(3);
        assert_eq!(said.crossed(), Vec::<&str>::new(), "{kind:?}");
    }
}

/// [2: SYS-454 failure]
#[test]
fn a_unit_that_calls_itself_inoperative_has_the_cross() {
    let cases: [(UnitKind, u8, FaultKind, &[&str]); 13] = [
        // What it speaks for is not reached either.
        (
            UnitKind::Attitude,
            1,
            FaultKind::Hardware,
            &["AHRS1", "MAG1"],
        ),
        (UnitKind::Attitude, 1, FaultKind::NotCalibrated, &[]),
        (UnitKind::Magnetometer, 1, FaultKind::Hardware, &["MAG1"]),
        (UnitKind::AirData, 1, FaultKind::Hardware, &["ADC1"]),
        (UnitKind::Com, 1, FaultKind::PowerSupply, &["COM1"]),
        (UnitKind::Com, 2, FaultKind::NotCalibrated, &["COM2"]),
        (UnitKind::Com, 1, FaultKind::Temperature, &[]),
        (
            UnitKind::Nav,
            2,
            FaultKind::ConfigurationError,
            &["GS2", "NAV2"],
        ),
        (
            UnitKind::SatelliteReceiver,
            2,
            FaultKind::NotCalibrated,
            &["GPS2"],
        ),
        (
            UnitKind::EngineInterface,
            1,
            FaultKind::Temperature,
            &["EAU1"],
        ),
        (UnitKind::Transponder, 1, FaultKind::Hardware, &["XPDR1"]),
        (UnitKind::Display, 1, FaultKind::Hardware, &["PFD1"]),
        (UnitKind::Display, 2, FaultKind::Temperature, &[]),
    ];
    for (kind, number, fault, names) in cases {
        let mut said = Said::new();
        // The one that matters need not be told first.
        said.faults = [
            (kind, number, FaultKind::BackupInterface),
            (kind, number, fault),
        ]
        .to_vec();
        assert_eq!(said.crossed(), names, "{kind:?} {number} {fault:?}");
    }
    // An avionics unit has the cross once both radios in it have.
    let mut said = Said::new();
    said.faults = [UnitKind::Com, UnitKind::Nav]
        .map(|kind| (kind, 1, FaultKind::Hardware))
        .to_vec();
    assert_eq!(said.crossed(), ["COM1", "GS1", "IAU1", "NAV1"]);
}
