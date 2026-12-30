// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A deck that flies, whose crew has set its maps.

use std::num::NonZeroU8;

use avionics_base::laws;
use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{
    AirData, Attitude, Celsius, Engine, Heading, Mach, Message, Position, Quantity, Range, Reading,
    Readings, Track, UnitKind, Variation,
};
use avionics_base::step::{EventNumber, HandedOver};
use avionics_base::time::{STEP, Time};
use sim1000_avionics::deck::{Deck, Hand};
use sim1000_avionics::map::{MapSetup, VectorSetup};
use sim1000_avionics::setup::Setup;
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;

use super::*;

/// What the units say of an aircraft over [`HERE`] whose nose is to the north, at 5000 feet.
#[derive(Clone, Copy)]
pub(super) struct Says {
    /// Knots and degrees.
    pub(super) ground: [f64; 2],
    pub(super) turn_deg_s: Option<f64>,
    pub(super) climb_fpm: Option<f64>,
    /// Gallons an hour.
    pub(super) flow: Option<f64>,
}

/// How fast it is through the air, knots.
pub(super) fn through_air() -> f64 {
    laws::true_airspeed(Mach(0.2), Celsius(15.0)).unwrap().0
}

/// Against a wind from the north of ten knots.
pub(super) fn against_the_wind() -> Says {
    Says {
        ground: [through_air() - 10.0, 0.0],
        turn_deg_s: Some(0.0),
        climb_fpm: Some(0.0),
        flow: Some(10.0),
    }
}

fn told<Q: Quantity>(value: Option<f64>) -> Reading<Q> {
    let range = Range::new(-100_000.0, 100_000.0).unwrap();
    value.map_or_else(Reading::no_data, |value| Reading::measured(value, range))
}

/// The map of a page after these hands on its keys and knobs, and what is seen there.
pub(super) fn flown(vectors: VectorSetup, says: Says, acts: &[Act]) -> (Map, Vec<Seen>) {
    let (map, layers) = deck(vectors, says, acts);
    let map = map.over_ground(Display::MultiFunction);
    (map, shows(&map, &layers))
}

pub(super) struct Shown(Box<Deck>);

impl Shown {
    pub(super) fn over_ground(&self, on: Display) -> Map {
        let map = match on {
            Display::Flight => {
                let running = self.0.flight_display().unwrap();
                running.unit.shown().over_ground.map
            }
            Display::MultiFunction => self.0.multi_function_display().unwrap().unit.shown().map,
        };
        map.unwrap()
    }
}

/// The deck itself. On the flight display the inset map is open.
pub(super) fn deck(vectors: VectorSetup, says: Says, acts: &[Act]) -> (Shown, Layers) {
    let mut deck = Box::<Deck>::default();
    deck.take_setup(Setup {
        map: MapSetup {
            vectors,
            ..MapSetup::default()
        },
        ..Setup::default()
    });
    let mut now = Time::START;
    let inset = [2, 1, 2].map(|key| (Display::Flight, Act::Softkey(key)));
    let acts = acts.iter().map(|act| (Display::MultiFunction, *act));
    let hands = inset.into_iter().chain(acts);
    let hands: Vec<_> = hands.map(|(on, act)| Hand { on, act }).collect();
    for hands in [&hands[..], &[], &[]] {
        now = now.after(STEP);
        step(&mut deck, now, says, hands);
    }
    (Shown(deck), Layers::NONE)
}

fn step(deck: &mut Deck, now: Time, says: Says, hands: &[Hand]) {
    const RECEIVER: UnitKind = UnitKind::SatelliteReceiver;
    let [ground, track] = says.ground;
    let position = Position {
        latitude: told(Some(HERE.lat_deg)),
        longitude: told(Some(HERE.lon_deg)),
        ..Position::default()
    };
    let track = Track {
        true_track: told(Some(track)),
        ground_speed: told(Some(ground)),
    };
    let heading = Heading {
        magnetic: told(Some(0.0)),
        ..Heading::default()
    };
    let attitude = Attitude {
        turn: told(says.turn_deg_s),
        ..Attitude::default()
    };
    let air = AirData {
        mach: told(Some(0.2)),
        pressure_altitude: told(Some(5_000.0)),
        vertical_speed: told(says.climb_fpm),
        outside_temperature: told(Some(15.0)),
        ..AirData::default()
    };
    let engine = Engine {
        fuel_flow: told(says.flow.map(|gallons| gallons * 6.0)),
        ..Engine::of(NonZeroU8::MIN)
    };
    let east = Variation {
        east: told(Some(0.0)),
    };
    let readings = Readings {
        position: &[Message::measured(now, RECEIVER, 1, position)],
        track: &[Message::measured(now, RECEIVER, 1, track)],
        heading: &[Message::measured(now, UnitKind::Attitude, 1, heading)],
        attitude: &[Message::measured(now, UnitKind::Attitude, 1, attitude)],
        air: &[Message::measured(now, UnitKind::AirData, 1, air)],
        engines: &[Message::measured(now, UnitKind::EngineInterface, 1, engine)],
        variation: Some(Message::measured(now, RECEIVER, 1, east)),
        ..Readings::NONE
    };
    let handed = HandedOver::new(EventNumber::default(), &readings);
    deck.step(now, handed, hands, &EmptyNavDb).unwrap();
}
