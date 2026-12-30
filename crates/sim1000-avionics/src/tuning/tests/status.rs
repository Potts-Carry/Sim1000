// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Radio signs, selected transmitter highlighting, and temporary volume displays.

use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::Percent;

use super::*;
use crate::radios::ComSign;

struct StatusFlight {
    deck: Deck,
    events: Events,
    now: Time,
    radios: [(UnitKind, u8, Radio); 4],
}

impl StatusFlight {
    fn new() -> Self {
        let freq = |khz: f64| Reading::measured(khz, Range::new(100_000.0, 140_000.0).unwrap());
        let base = |active, standby| Radio {
            active: freq(active),
            standby: freq(standby),
            ..Radio::default()
        };
        let mut flight = Self {
            deck: Deck::default(),
            events: Events::new(),
            now: Time::START,
            radios: [
                (UnitKind::Com, 1, base(118_000.0, 121_800.0)),
                (UnitKind::Com, 2, base(119_000.0, 122_800.0)),
                (UnitKind::Nav, 1, base(108_000.0, 110_500.0)),
                (UnitKind::Nav, 2, base(109_000.0, 113_900.0)),
            ],
        };
        flight.step(&[]);
        flight
    }

    fn radio_mut(&mut self, kind: UnitKind, number: u8) -> &mut Radio {
        &mut self
            .radios
            .iter_mut()
            .find(|(k, n, _)| *k == kind && *n == number)
            .unwrap()
            .2
    }

    fn step(&mut self, hands: &[Hand]) {
        self.now = self.now.after(STEP);
        let now = self.now;
        let messages = self
            .radios
            .map(|(kind, number, radio)| Message::measured(now, kind, number, radio));
        let readings = Readings {
            radios: &messages,
            ..Readings::NONE
        };
        let hands: Vec<_> = hands
            .iter()
            .map(|hand| deck::Hand {
                on: LEFT,
                act: Act::Radios(*hand),
            })
            .collect();
        let handed = HandedOver::new(self.events.last(), &readings);
        self.deck.step(now, handed, &hands, &EmptyNavDb).unwrap();
    }

    fn wait(&mut self, duration: Duration) {
        let steps = duration.as_micros().div_euclid(STEP.as_micros());
        for _ in 0..steps {
            self.step(&[]);
        }
    }

    fn com(&self) -> Radios<ComRadio> {
        self.deck.flight_display().unwrap().unit.shown().com_radios
    }

    fn nav(&self) -> Radios<NavRadio> {
        self.deck
            .flight_display()
            .unwrap()
            .unit
            .shown()
            .navigation_radios
    }
}

fn pct(value: f64) -> Reading<Percent> {
    Reading::measured(value, Range::new(0.0, 100.0).unwrap())
}

/// [2: CNS-050]
#[test]
fn com_selected_for_transmitting_follows_radio_readings() {
    let mut flight = StatusFlight::new();
    assert_eq!(flight.com().selected, [true, false]);

    flight.radio_mut(UnitKind::Com, 2).selected_to_transmit = Reading::told(false);
    flight.radio_mut(UnitKind::Com, 1).selected_to_transmit = Reading::told(true);
    flight.step(&[]);
    assert_eq!(flight.com().selected, [true, false]);

    flight.radio_mut(UnitKind::Com, 1).selected_to_transmit = Reading::told(false);
    flight.radio_mut(UnitKind::Com, 2).selected_to_transmit = Reading::told(true);
    flight.step(&[]);
    assert_eq!(flight.com().selected, [false, true]);

    flight.radio_mut(UnitKind::Com, 1).selected_to_transmit = Reading::told(true);
    flight.step(&[]);
    assert_eq!(flight.com().selected, [true, true]);

    flight.radio_mut(UnitKind::Com, 1).selected_to_transmit = Reading::told(false);
    flight.radio_mut(UnitKind::Com, 2).selected_to_transmit = Reading::told(false);
    flight.step(&[]);
    assert_eq!(flight.com().selected, [false, false]);
}

/// [2: CNS-054, CNS-055, CNS-056, CNS-075, CNS-198]
#[test]
fn com_signs_follow_tx_rx_sq_precedence_and_nav_shows_id() {
    let mut flight = StatusFlight::new();
    assert_eq!(flight.com().first.sign, None);
    assert!(!flight.nav().first.heard);

    let com1 = flight.radio_mut(UnitKind::Com, 1);
    com1.squelch_off = Reading::told(true);
    flight.step(&[]);
    assert_eq!(flight.com().first.sign, Some(ComSign::SquelchOff));

    flight.radio_mut(UnitKind::Com, 1).receiving = Reading::told(true);
    flight.step(&[]);
    assert_eq!(flight.com().first.sign, Some(ComSign::Receiving));

    flight.radio_mut(UnitKind::Com, 1).transmitting = Reading::told(true);
    flight.step(&[]);
    assert_eq!(flight.com().first.sign, Some(ComSign::Transmitting));

    flight.radio_mut(UnitKind::Com, 1).transmitting = Reading::told(false);
    flight.step(&[]);
    assert_eq!(flight.com().first.sign, Some(ComSign::Receiving));

    flight.radio_mut(UnitKind::Com, 1).receiving = Reading::told(false);
    flight.step(&[]);
    assert_eq!(flight.com().first.sign, Some(ComSign::SquelchOff));

    flight.radio_mut(UnitKind::Com, 1).squelch_off = Reading::told(false);
    flight.step(&[]);
    assert_eq!(flight.com().first.sign, None);

    flight.radio_mut(UnitKind::Nav, 2).ident_audio = Reading::told(true);
    flight.step(&[]);
    assert!(!flight.nav().first.heard);
    assert!(flight.nav().second.heard);
}

/// [2: CNS-078]
#[test]
fn nav_volume_shows_for_two_seconds_after_change_and_not_initially() {
    let mut flight = StatusFlight::new();
    flight.radio_mut(UnitKind::Nav, 1).volume = pct(40.0);
    flight.step(&[]);
    assert_eq!(flight.nav().volume, None);

    flight.radio_mut(UnitKind::Nav, 1).volume = pct(42.0);
    flight.step(&[]);
    assert_eq!(flight.nav().volume, Some(42));

    flight.wait(Duration::from_secs(2) - STEP);
    assert_eq!(flight.nav().volume, Some(42));

    flight.step(&[]);
    assert_eq!(flight.nav().volume, None);

    // Changing the untuned radio's volume does not replace the tuned radio's standby.
    flight.radio_mut(UnitKind::Nav, 2).volume = pct(10.0);
    flight.step(&[]);
    flight.radio_mut(UnitKind::Nav, 2).volume = pct(25.0);
    flight.step(&[]);
    assert_eq!(flight.nav().volume, None);
    flight.step(&[Hand::Push(Kind::Nav)]);
    assert_eq!(flight.nav().volume, Some(25));
}

/// The same when the radio itself is turned.
#[test]
fn com_volume_shows_for_two_seconds_after_change_and_clears_on_event() {
    let mut flight = StatusFlight::new();
    flight.radio_mut(UnitKind::Com, 1).volume = pct(30.0);
    flight.step(&[]);
    assert_eq!(flight.com().volume, None);

    flight.radio_mut(UnitKind::Com, 1).volume = pct(35.4);
    flight.step(&[]);
    assert_eq!(flight.com().volume, Some(35));

    // Tiny float jitter within the same rounded percent does not restart the timer.
    flight.wait(Duration::from_secs(1));
    flight.radio_mut(UnitKind::Com, 1).volume = pct(35.2);
    flight.step(&[]);
    flight.wait(Duration::from_secs(1));
    assert_eq!(flight.com().volume, None);

    flight.radio_mut(UnitKind::Com, 1).volume = pct(60.0);
    flight.step(&[]);
    assert_eq!(flight.com().volume, Some(60));
    let event = flight
        .events
        .happen(flight.now, Of::Deck, Happening::Rewind);
    flight.deck.hear(&event).unwrap();
    flight.step(&[]);
    assert_eq!(flight.com().volume, None);
}
