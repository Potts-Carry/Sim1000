// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use core::time::Duration;
use std::boxed::Box;
use std::vec::Vec;

use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{
    Airframe, Degrees, Failure, Message, Quantity, Range, Reading, Report,
};
use avionics_base::step::{Events, HandedOver};

use super::*;
use crate::deck::Deck;

/// An aircraft on its wheels whose attitude unit says this.
struct Aircraft {
    deck: Box<Deck>,
    events: Events,
    now: Time,
    /// What the unit has said last, if it was ever heard, and how long ago.
    said: Option<(Attitude, Duration)>,
    on_ground: Option<bool>,
    reports: Vec<(UnitKind, FaultKind)>,
    /// The number of the unit that speaks, and of those with a report.
    number: u8,
    reporting: u8,
}

fn is<Q: Quantity>(value: f64) -> Reading<Q> {
    Reading::measured(value, Range::new(value - 1.0, value + 1.0).unwrap())
}

fn lying(pitch: Reading<Degrees>, bank: Reading<Degrees>) -> Attitude {
    Attitude {
        pitch,
        bank,
        ..Attitude::default()
    }
}

impl Aircraft {
    fn new(said: Attitude) -> Self {
        Self {
            deck: Box::default(),
            events: Events::new(),
            now: Time::START.after(Duration::from_secs(10)),
            said: Some((said, Duration::ZERO)),
            on_ground: Some(true),
            reports: Vec::new(),
            number: 1,
            reporting: 1,
        }
    }

    /// What the display says of the unit after a step.
    fn tells(&mut self) -> Option<AttitudeNotice> {
        let before = self.now;
        self.now = before.after(Duration::from_millis(20));
        let ago = |ago: Duration| {
            let passed = self.now.since(Time::START).unwrap();
            Time::START.after(passed.checked_sub(ago).unwrap())
        };
        let said = self
            .said
            .map(|(said, old)| Message::measured(ago(old), UnitKind::Attitude, self.number, said));
        let airframe = Airframe {
            on_ground: self.on_ground.map_or(Reading::no_data(), Reading::told),
            ..Airframe::default()
        };
        let reports = self.reports.iter().map(|(kind, fault)| {
            let fault = Reading::told(*fault);
            Message::measured(self.now, *kind, self.reporting, Report { fault })
        });
        let reports: Vec<_> = reports.collect();
        let readings = Readings {
            attitude: said.as_slice(),
            airframe: Some(Message::measured(self.now, UnitKind::Airframe, 1, airframe)),
            faults: &reports,
            ..Readings::NONE
        };
        let handed = HandedOver::new(self.events.last(), &readings);
        self.deck.step(self.now, handed, &[], &EmptyNavDb).unwrap();
        let shown = self.deck.flight_display().unwrap().unit.shown();
        shown.attitude_notice
    }
}

/// [2: SYS-453]
#[test]
fn a_unit_without_an_attitude_yet_aligns_and_a_lost_one_does_not() {
    let level = lying(is(0.0), is(0.0));
    let mut aircraft = Aircraft::new(Attitude::default());
    assert_eq!(aircraft.tells(), Some(AttitudeNotice::StandStill));
    for ground in [Some(false), None] {
        aircraft.on_ground = ground;
        assert_eq!(aircraft.tells(), Some(AttitudeNotice::WingsLevel));
    }
    // It has found out how it lies.
    aircraft.said = Some((level, Duration::ZERO));
    assert_eq!(aircraft.tells(), None);
    let failed = Reading::failed(Failure::Told);
    for lost in [
        // One that is no longer heard has said once that it aligns, or how it lies.
        Some((Attitude::default(), Duration::from_millis(300))),
        Some((level, Duration::from_millis(300))),
        Some((lying(failed, failed), Duration::ZERO)),
        Some((lying(is(0.0), Reading::no_data()), Duration::ZERO)),
        Some((lying(Reading::no_data(), is(0.0)), Duration::ZERO)),
        None,
    ] {
        aircraft.said = lost;
        assert_eq!(aircraft.tells(), None, "{lost:?}");
    }
    // Another unit that aligns is not the one that the display goes by.
    aircraft.said = Some((Attitude::default(), Duration::ZERO));
    aircraft.number = 2;
    assert_eq!(aircraft.tells(), None);
}

/// Whatever it says beside that. The scale of the attitude and the compass have the red X then.
///
/// [2: SYS-453 failure]
#[test]
fn a_unit_that_reports_that_it_has_broken_does_not_align_and_gives_nothing() {
    for said in [Attitude::default(), lying(is(0.0), is(0.0))] {
        let mut aircraft = Aircraft::new(said);
        let has_failed = State::Failed(Failure::Told);
        let broken = (UnitKind::Attitude, FaultKind::Hardware);
        // A unit with several faults has a report for each, and this need not be the first.
        let after_another = [(UnitKind::Attitude, FaultKind::Temperature), broken];
        for reports in [&[broken][..], &after_another] {
            aircraft.reports = reports.to_vec();
            assert_eq!(aircraft.tells(), None);
            let shown = aircraft.deck.flight_display().unwrap().unit.shown();
            let lies = [shown.attitude.pitch, shown.attitude.bank].map(|it| it.state());
            assert_eq!(lies, [has_failed; 2]);
            assert_eq!(shown.heading.state(), has_failed);
        }
        // The fault of another unit is none of this one.
        for (other, number) in [((UnitKind::AirData, FaultKind::Hardware), 1), (broken, 2)] {
            aircraft.reports = [other].to_vec();
            aircraft.reporting = number;
            aircraft.tells();
            let shown = aircraft.deck.flight_display().unwrap().unit.shown();
            assert_ne!(shown.attitude.pitch.state(), has_failed);
        }
    }
}

/// [2: SYS-453]
#[test]
fn the_unit_has_to_be_calibrated_after_these_faults_and_no_others() {
    let calibrate = Some(AttitudeNotice::Calibrate);
    let new = || Aircraft::new(lying(is(0.0), is(0.0)));
    for (unit, fault, tells) in [
        (UnitKind::Attitude, FaultKind::NotCalibrated, calibrate),
        (
            UnitKind::Attitude,
            FaultKind::MagnetometerNotCalibrated,
            calibrate,
        ),
        (UnitKind::Magnetometer, FaultKind::NotCalibrated, calibrate),
        (
            UnitKind::Attitude,
            FaultKind::ConfigurationMissing,
            calibrate,
        ),
        (
            UnitKind::Display,
            FaultKind::ConfigurationMissing,
            calibrate,
        ),
        (UnitKind::Display, FaultKind::Temperature, None),
        (UnitKind::Com, FaultKind::NotCalibrated, None),
        (UnitKind::Attitude, FaultKind::FieldModelOutOfDate, None),
    ] {
        let mut aircraft = new();
        aircraft.reports = [(unit, fault)].to_vec();
        assert_eq!(aircraft.tells(), tells, "{unit:?} {fault:?}");
        // While it aligns itself that is what counts.
        aircraft.said = Some((Attitude::default(), Duration::ZERO));
        assert_eq!(aircraft.tells(), Some(AttitudeNotice::StandStill));
    }
    // A host that reports with the words of the list says the same.
    for head in TO_CALIBRATE {
        let mut aircraft = new();
        aircraft
            .deck
            .take_faults(Faults::of(|fault| fault.head == head));
        assert_eq!(aircraft.tells(), calibrate, "{head}");
        aircraft.deck.take_faults(Faults::NONE);
        assert_eq!(aircraft.tells(), None);
    }
}
