// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The needles while a radio is on its way to another frequency.

use super::*;
use crate::bearings::{Name, Pointer};
use crate::dead_reckoning::Placed;
use crate::tuning::{Hand as Radios, Kind};

const TRANSFER: Act = Act::Radios(Radios::Press(Kind::Nav));

fn first_pointer(flight: &Flight) -> Option<Pointer> {
    flight.deck.flight_display()?.unit.shown().stations.pointers[0]
}

impl Flight {
    /// Presses the softkey with this label.
    fn press(&mut self, label: &str) -> Course {
        let keys = self.deck.flight_display().unwrap().unit.shown().softkeys;
        let slots = (1..).zip(keys);
        let mut its = slots.filter(|(_, key)| key.is_some_and(|key| key.label == label));
        let (slot, _) = its.next().unwrap();
        self.work(&[Act::Softkey(slot)])
    }
}

/// The display shows the new frequency at once. What the radio heard on the one before does not stand beside
/// it, and comes back when the radio stays where it was.
///
/// [2: PFD-116 invalid]
#[test]
fn a_needle_does_not_stand_beside_a_frequency_that_it_is_not_of() {
    let mut flight = Flight::by(on_radial(VOR, 10.0));
    // Pressed once, the key of the pointer chooses the first radio.
    flight.press("PFD Opt");
    let shown = flight.press("Bearing 1");
    assert!(shown.deviation.is_some() && shown.leads.is_some());
    let before = first_pointer(&flight).unwrap();
    assert_eq!(before.to, Some(Placed::Measured(190.0)));

    let shown = flight.work(&[TRANSFER]);
    assert_eq!((shown.deviation, shown.leads), (None, None));
    let pointer = first_pointer(&flight).unwrap();
    assert_eq!(pointer.name, Some(Name::Frequency(108_000)));
    assert_eq!(pointer.to, None);

    // It never does what it was asked for.
    for _ in 0..60 {
        flight.work(&[]);
    }
    assert!(flight.course().unwrap().deviation.is_some());
    assert_eq!(first_pointer(&flight), Some(before));
}

/// [2: PFD-060 invalid]
#[test]
fn a_glideslope_goes_with_the_frequency_of_its_localizer() {
    let sloping = NavSignal {
        hears_slope: yes(true),
        slope: Deflection {
            by: is(0.4),
            is_least: false,
        },
        ..on_localizer(LOCALIZER, 90.0, 0.2)
    };
    let mut flight = Flight::by(sloping);
    flight.heading = Some(20.0);
    let shown = flight.work(&[]);
    assert!(shown.is_localizer && shown.deviation.is_some());
    let glideslope = |flight: &Flight| {
        let flight = flight.deck.flight_display().unwrap();
        flight.unit.shown().glideslope
    };
    assert_eq!(glideslope(&flight), Some(Glideslope::Above(0.4)));
    // The other frequency is that of no localizer.
    let shown = flight.work(&[TRANSFER]);
    assert!(!shown.is_localizer);
    assert_eq!((shown.deviation, glideslope(&flight)), (None, None));
}

/// The scale is there with the frequency of the localizer, and without a diamond until a glideslope is heard.
/// It says so the whole time: on the way of the radio, and while that has the frequency and hears nothing yet.
///
/// [2: PFD-060 invalid]
#[test]
fn no_glideslope_is_there_before_the_localizer_is_heard() {
    let mut flight = Flight::by(on_radial(VOR, 90.0));
    flight.standby = LOCALIZER;
    flight.heading = Some(90.0);
    flight.work(&[]);
    let shown = flight.work(&[TRANSFER]);
    let glideslope = |flight: &Flight| {
        let flight = flight.deck.flight_display().unwrap();
        flight.unit.shown().glideslope
    };
    assert!(shown.is_localizer);
    assert_eq!(glideslope(&flight), Some(Glideslope::Missing));
    (flight.tuned, flight.standby) = ([LOCALIZER, VOR], VOR);
    let silent = NavSignal {
        khz: is(LOCALIZER),
        is_on: yes(true),
        ..NavSignal::default()
    };
    flight.signals = Vec::from([(1, silent)]);
    flight.work(&[]);
    assert_eq!(glideslope(&flight), Some(Glideslope::Missing));
    let sloping = NavSignal {
        hears_slope: yes(true),
        slope: Deflection {
            by: is(0.4),
            is_least: false,
        },
        ..on_localizer(LOCALIZER, 90.0, 0.2)
    };
    flight.signals = Vec::from([(1, sloping)]);
    flight.work(&[]);
    assert_eq!(glideslope(&flight), Some(Glideslope::Above(0.4)));
}

/// The knob does not turn the course to a station whose needle is gone already, nor in the step in which it
/// goes.
///
/// [2: PFD-116 invalid]
#[test]
fn a_push_does_not_go_by_the_station_before() {
    for together in [false, true] {
        let mut flight = Flight::by(on_radial(VOR, 10.0));
        let before = flight.work(&[]).degrees;
        if together {
            flight.work(&[TRANSFER, Act::PushCourse]);
        } else {
            flight.work(&[TRANSFER]);
            flight.work(&[Act::PushCourse]);
        }
        assert_eq!(flight.course().unwrap().degrees, before, "{together}");
        // It counts once the radio stays where it was.
        for _ in 0..60 {
            flight.work(&[]);
        }
        assert_ne!(flight.work(&[Act::PushCourse]).degrees, before);
    }
}
