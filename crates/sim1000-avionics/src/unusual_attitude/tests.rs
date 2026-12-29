// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::vec::Vec;

use avionics_base::readings::{Message, Quantity, Range, Reading, Readings, UnitKind};
use avionics_base::time::{STEP, Time};

use super::*;
use crate::engine_strip::Counted;
use crate::softkeys::levels::{Look, Softkey};
use crate::unit::{Act, FlightUnit};

#[test]
fn a_part_has_one_of_four_fates() {
    let fates = |text| -> Result<Vec<Fate>, PartsError> {
        read(text)?.map(|part| part.map(|part| part.fate)).collect()
    };
    let text = "row\tpart\tfate\nA\ta\tstays\nA\tb\tmay\nA\tc\tgoes\nA\td\tcloses\n";
    let expected = [Fate::Stays, Fate::May, Fate::Goes, Fate::Closes];
    assert_eq!(fates(text).unwrap(), expected);
    let text = "row\tpart\tfate\nA\ta\tstays\nA\tb\tfades\n";
    assert_eq!(fates(text), Err(PartsError::NoFate { line: 3 }));
}

fn is<Q: Quantity>(value: f64) -> Reading<Q> {
    Reading::measured(value, Range::new(value, value).unwrap())
}

fn lying(pitch: f64, bank: f64) -> Attitude {
    Attitude {
        pitch: is(pitch),
        bank: is(bank),
        ..Attitude::default()
    }
}

/// [2: PFD-209 limit]
#[test]
fn an_attitude_is_unusual_beyond_its_limits() {
    for (pitch, bank, unusual) in [
        (0.0, 0.0, false),
        (30.0, 65.0, false),
        (-20.0, -65.0, false),
        (30.1, 0.0, true),
        (-20.1, 0.0, true),
        (0.0, 65.1, true),
        (0.0, -65.1, true),
        (0.0, 180.0, true),
    ] {
        assert_eq!(
            is_unusual(&lying(pitch, bank), false),
            unusual,
            "{pitch} {bank}"
        );
    }
    // Nobody knows the one, and the other alone says enough.
    assert!(!is_unusual(&Attitude::default(), false));
    let bank_alone = Attitude {
        pitch: Reading::no_data(),
        ..lying(0.0, 70.0)
    };
    assert!(is_unusual(&bank_alone, false));
}

/// [2: PFD-256]
#[test]
fn it_is_usual_again_two_degrees_within_the_limits() {
    for (pitch, bank, unusual) in [
        (28.1, 0.0, true),
        (28.0, 0.0, false),
        (-18.1, 0.0, true),
        (-18.0, 0.0, false),
        (0.0, 63.1, true),
        (0.0, -63.1, true),
        (0.0, 63.0, false),
        (0.0, -63.0, false),
    ] {
        let lying = lying(pitch, bank);
        assert_eq!(is_unusual(&lying, true), unusual, "{pitch} {bank}");
        assert!(!is_unusual(&lying, false));
    }
    assert!(!is_unusual(&Attitude::default(), true));
}

/// The flight display and its clock.
struct Flight {
    unit: FlightUnit,
    counted: Counted,
    now: Time,
}

impl Flight {
    /// Takes a step at this pitch, in which the crew presses the key with this label, if there is one.
    fn at(&mut self, pitch: f64, label: &str) {
        self.now = self.now.after(STEP);
        let keys = self.unit.shown().softkeys.into_iter().zip(1..);
        let its = |(key, slot): (Option<Softkey>, u8)| {
            (key?.label == label).then_some(Act::Softkey(slot))
        };
        let act = keys.filter_map(its).next();
        let lies = [Message::measured(
            self.now,
            UnitKind::Attitude,
            1,
            lying(pitch, 0.0),
        )];
        let readings = Readings {
            attitude: &lies,
            ..Readings::NONE
        };
        self.unit
            .step(self.now, &readings, &mut self.counted, act)
            .unwrap();
    }

    /// The labels of the keys that can be pressed.
    fn ready(&self) -> Vec<&'static str> {
        let keys = self.unit.shown().softkeys.into_iter().flatten();
        let live = keys.filter(|key| key.look != Look::Subdued);
        live.map(|key| key.label).collect()
    }
}

/// [2: PFD-256]
#[test]
fn an_attitude_that_trembles_about_a_limit_leaves_the_window_open() {
    let mut flight = Flight {
        unit: FlightUnit::new(Time::START),
        counted: Counted::default(),
        now: Time::START,
    };
    flight.at(30.5, "");
    flight.at(30.5, "Alerts");
    for pitch in [29.5, 30.5, 28.5, 30.5] {
        flight.at(pitch, "");
        let shown = flight.unit.shown();
        assert!(shown.is_unusual && shown.alerts().is_some(), "{pitch}");
    }
    flight.at(27.9, "");
    assert!(!flight.unit.shown().is_unusual);
}

/// [2: PFD-210] [2: PFD-249]
#[test]
fn the_window_of_the_references_closes_and_cannot_be_opened() {
    let mut flight = Flight {
        unit: FlightUnit::new(Time::START),
        counted: Counted::default(),
        now: Time::START,
    };
    flight.at(0.0, "");
    flight.at(0.0, "TMR/REF");
    assert!(flight.unit.shown().references().is_some());
    flight.at(40.0, "");
    assert!(flight.unit.shown().references().is_none());
    flight.at(40.0, "TMR/REF");
    flight.at(40.0, "");
    assert!(flight.unit.shown().references().is_none());
    flight.at(0.0, "");
    flight.at(0.0, "TMR/REF");
    assert!(flight.unit.shown().references().is_some());
}

/// [2: PFD-210] [2: PFD-249]
#[test]
fn the_window_closes_and_the_keys_of_what_is_gone_do_nothing() {
    let mut flight = Flight {
        unit: FlightUnit::new(Time::START),
        counted: Counted::default(),
        now: Time::START,
    };
    flight.at(0.0, "");
    flight.at(0.0, "Alerts");
    flight.at(0.0, "PFD Opt");
    assert!(flight.unit.shown().alerts().is_some());
    assert!(flight.ready().contains(&"Bearing 1"));
    flight.at(40.0, "");
    let shown = flight.unit.shown();
    assert!(shown.is_unusual && shown.alerts().is_none());
    assert_eq!(flight.ready(), ["CDI", "Alerts"]);
    // A key that is disabled does not open its level, and the window of the alerts can be opened again.
    flight.at(40.0, "PFD Opt");
    assert_eq!(flight.ready(), ["CDI", "Alerts"]);
    flight.at(40.0, "Alerts");
    flight.at(40.0, "");
    assert!(flight.unit.shown().alerts().is_some());
    flight.at(0.0, "");
    assert!(!flight.unit.shown().is_unusual);
    assert!(flight.unit.shown().alerts().is_some());
    assert!(flight.ready().contains(&"PFD Opt"));
}
