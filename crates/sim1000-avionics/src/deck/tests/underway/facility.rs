// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The name of the airport that answers on the frequency of the radio that transmits.

use std::{format, vec};

use avionics_base::navdata::{FrequencyUse, NavDbError};
use avionics_base::readings::Radio;

use super::*;
use crate::audio_panel;
use crate::facility::Facility;
use crate::nearest::tests::{Around, Field, Mood, around, field};

pub(super) const TOWER: u32 = 118_300;
pub(super) const OTHER: u32 = 121_900;

/// An aircraft on the equator that flies to the north, where the airports are.
struct Trip {
    flight: Flight,
    database: Around,
    /// The active frequency of both radios, and whether each is selected to transmit.
    radios: [(Option<u32>, bool); 2],
    /// What a hand does on the audio panel in the next step.
    hand: Option<audio_panel::Hand>,
}

/// An airport so far to the north, with these services.
pub(super) fn with(ident: &str, north_nm: f64, services: &[(&'static str, u32)]) -> Field {
    let mut field = field(ident, north_nm, 5_000.0);
    field.services = services
        .iter()
        .map(|(name, khz)| (*name, *khz, FrequencyUse::TalkAndListen))
        .collect();
    field
}

impl Trip {
    fn new(fields: Vec<Field>) -> Self {
        Self {
            flight: Flight::new(&[]),
            database: around(fields, Vec::new()),
            radios: [(Some(TOWER), true), (Some(OTHER), false)],
            hand: None,
        }
    }

    fn step(&mut self) {
        let flight = &mut self.flight;
        flight.now = flight.now.after(STEP);
        let (now, deck, last) = (flight.now, &mut flight.deck, flight.events.last());
        let [first, second] = self.radios;
        let radios = [(1, first), (2, second)].map(|(number, (khz, transmits))| {
            let radio = Radio {
                active: is(khz.map(f64::from), 100_000.0, 140_000.0),
                standby: is(khz.map(f64::from), 100_000.0, 140_000.0),
                selected_to_transmit: Reading::told(transmits),
                ..Radio::default()
            };
            Message::measured(now, UnitKind::Com, number, radio)
        });
        let hand = self.hand.take().map(|hand| Hand {
            on: Display::Flight,
            act: Act::Audio(hand),
        });
        flight.says.hand(flight.at, now, |readings| {
            let readings = Readings {
                radios: &radios,
                ..*readings
            };
            let handed = HandedOver::new(last, &readings);
            deck.step(now, handed, hand.as_slice(), &self.database)
                .unwrap();
        });
    }

    /// Who answers after so many steps, with a plus when others have the frequency too.
    fn after(&mut self, steps: usize) -> String {
        for _ in 0..steps {
            self.step();
        }
        let shown = self.flight.deck.flight_display().unwrap().unit.shown();
        shown.heard.facility.map_or(String::new(), |its| {
            let Facility {
                airport,
                service,
                has_others,
            } = its;
            let sign = if has_others { "+" } else { "" };
            format!("{airport} {service}{sign}")
        })
    }
}

fn three() -> Vec<Field> {
    vec![
        with("KAAA", 40.0, &[("Ground", OTHER), ("Tower", TOWER)]),
        with("KBBB", 10.0, &[("Unicom", 122_800)]),
        with("KCCC", 20.0, &[("CTAF", TOWER), ("Clearance", 119_000)]),
    ]
}

/// [2: CNS-010] [2: CNS-202]
#[test]
fn the_nearest_airport_with_the_frequency_of_the_radio_that_transmits_is_named() {
    let mut trip = Trip::new(three());
    assert_eq!(trip.after(1), "KCCC CTAF+");
    // The other radio transmits, whose frequency one airport alone has.
    trip.radios = [(Some(TOWER), false), (Some(OTHER), true)];
    assert_eq!(trip.after(1), "KAAA Ground");
    // The frequency goes to one that nobody has.
    trip.radios[1].0 = Some(123_450);
    assert_eq!(trip.after(1), "");
    trip.radios[1].0 = Some(TOWER);
    assert_eq!(trip.after(1), "KCCC CTAF+");
    // Nobody talks on any, and then each pilot on one of them.
    for (both, name) in [(false, ""), (true, "KAAA Ground")] {
        trip.radios = [(Some(OTHER), both), (Some(TOWER), both)];
        assert_eq!(trip.after(1), name);
    }
}

/// [2: CNS-218]
#[test]
fn with_a_radio_for_each_pilot_the_airport_is_that_of_the_first_and_with_the_passengers_there_is_none()
 {
    let mut trip = Trip::new(three());
    trip.radios = [(Some(OTHER), true), (Some(TOWER), true)];
    assert_eq!(trip.after(1), "KAAA Ground");
    // The key is held until the crew talks to the passengers, and again until it does not.
    for name in ["", "KAAA Ground"] {
        trip.hand = Some(audio_panel::Hand::Press(audio_panel::Key::Speaker));
        assert_eq!(trip.after(150), name);
        trip.hand = Some(audio_panel::Hand::Release(audio_panel::Key::Speaker));
        assert_eq!(trip.after(1), name);
    }
}

/// [2: CNS-202 limit]
#[test]
fn an_airport_answers_from_fifty_miles_on_and_the_nearest_one_changes() {
    let far = [("KFAR", 51.5), ("KFAS", 125.0)];
    let fields = far.map(|(ident, north_nm)| with(ident, north_nm, &[("Tower", TOWER)]));
    let mut trip = Trip::new(fields.into());
    assert_eq!(trip.after(1), "");
    let north = |nm: f64| Some(LatLon::new(nm / 60.0, 0.0));
    trip.flight.at = north(2.0);
    assert_eq!(trip.after(1), "KFAR Tower");
    for (nm, name) in [
        (76.0, "KFAR Tower+"),
        (87.0, "KFAR Tower+"),
        (90.0, "KFAS Tower+"),
    ] {
        trip.flight.at = north(nm);
        assert_eq!(trip.after(1), name, "{nm}");
    }
    trip.flight.at = north(110.0);
    assert_eq!(trip.after(1), "KFAS Tower");
}

/// The frequency of a landing aid is none to talk on, though the radio has it.
///
/// [2: CNS-010 invalid]
#[test]
fn an_airport_that_only_sends_on_the_frequency_does_not_answer() {
    let mut fields = three();
    let (_, _, usable) = &mut fields[2].services[0];
    *usable = FrequencyUse::Navigate;
    assert_eq!(Trip::new(fields).after(1), "KAAA Tower");
}

/// The one that was left out may be nearer and have the frequency too.
///
/// [2: CNS-202 invalid]
#[test]
fn nobody_is_named_while_the_database_has_left_an_airport_out() {
    let mut trip = Trip::new(three());
    trip.database.mood.set(Mood::LeavesOut);
    assert_eq!(trip.after(1), "");
}

/// [2: CNS-010 invalid] [2: CNS-010 failure] [2: CNS-202]
#[test]
fn without_a_place_a_frequency_or_a_database_nobody_is_named() {
    let mut trip = Trip::new(three());
    trip.flight.at = None;
    assert_eq!(trip.after(1), "");
    trip.flight.at = Some(LatLon::new(0.0, 0.0));
    assert_eq!(trip.after(1), "KCCC CTAF+");
    trip.radios[0].0 = None;
    // What a radio had is shown for a moment after it is lost.
    assert_eq!(trip.after(100), "");
    // One that cannot be read is asked again after a second.
    trip.database.mood.set(Mood::Fails(NavDbError::Unreadable));
    trip.radios[0].0 = Some(TOWER);
    assert_eq!(trip.after(1), "");
    trip.database.mood.set(Mood::Tells);
    assert_eq!(trip.after(1), "");
    let second = Duration::from_secs(1)
        .as_micros()
        .div_euclid(STEP.as_micros());
    assert_eq!(trip.after(second as usize), "KCCC CTAF+");
    // What was found stays while the aircraft goes less than a mile.
    trip.database.mood.set(Mood::Fails(NavDbError::Unreadable));
    assert_eq!(trip.after(100), "KCCC CTAF+");
    trip.flight.at = Some(LatLon::new(1.1 / 60.0, 0.0));
    assert_eq!(trip.after(1), "");
}
