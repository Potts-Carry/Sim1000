// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo

use avionics_base::earth::LatLon;
use avionics_base::navdata::{NavDb, NavDbError};
use avionics_base::readings::{
    AirData, Airframe, Bearing, Feet, FeetPerMinute, Heading, Knots, Message, Position, Quantity,
    Range, Reading, Readings, Track, UnitKind, Variation,
};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::{STEP, Time};
use sim1000_avionics::deck::{Deck, Hand, Lent};
use sim1000_avionics::map::Layers;
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;

use crate::{FlightFace, MultiFunctionFace};

struct RidgeDb(f64);

impl NavDb for RidgeDb {
    fn terrain_ft(&self, at: LatLon) -> Result<Option<f64>, NavDbError> {
        if (40.008..=40.04).contains(&at.lat_deg) {
            Ok(Some(self.0))
        } else {
            Ok(Some(500.0))
        }
    }
}

fn is<Q: Quantity>(value: f64) -> Reading<Q> {
    Reading::measured(value, Range::new(value, value).unwrap())
}

fn run_step(deck: &mut Deck, layers: &mut Layers, db: &dyn NavDb, hands: &[Hand]) {
    let now = Time::START.after(STEP);
    let pos = [Message::measured(
        now,
        UnitKind::SatelliteReceiver,
        1,
        Position {
            latitude: is(40.0),
            longitude: is(-75.0),
            height_above_sea: is::<Feet>(2_400.0),
            ..Position::default()
        },
    )];
    let heading = [Message::measured(
        now,
        UnitKind::Attitude,
        1,
        Heading {
            magnetic: is::<Bearing>(0.0),
            ..Heading::default()
        },
    )];
    let track = [Message::measured(
        now,
        UnitKind::SatelliteReceiver,
        1,
        Track {
            true_track: is::<Bearing>(0.0),
            ground_speed: is::<Knots>(120.0),
        },
    )];
    let air = [Message::measured(
        now,
        UnitKind::AirData,
        1,
        AirData {
            pressure_altitude: is::<Feet>(2_400.0),
            vertical_speed: is::<FeetPerMinute>(0.0),
            ..AirData::default()
        },
    )];
    finish_step(deck, layers, db, hands, now, (&pos, &heading, &track, &air));
}

type SensorQuad<'a> = (
    &'a [Message<Position>],
    &'a [Message<Heading>],
    &'a [Message<Track>],
    &'a [Message<AirData>],
);

fn finish_step(
    deck: &mut Deck,
    layers: &mut Layers,
    db: &dyn NavDb,
    hands: &[Hand],
    now: Time,
    (pos, heading, track, air): SensorQuad<'_>,
) {
    let var = Message::measured(
        now,
        UnitKind::SatelliteReceiver,
        1,
        Variation { east: is(0.0) },
    );
    let displays = [
        Message::measured(now, UnitKind::Display, 1, Default::default()),
        Message::measured(now, UnitKind::Display, 2, Default::default()),
    ];
    let airframe = Message::measured(
        now,
        UnitKind::EngineInterface,
        1,
        Airframe {
            on_ground: Reading::told(false),
            ..Airframe::default()
        },
    );
    let readings = Readings {
        position: pos,
        heading,
        track,
        air,
        variation: Some(var),
        displays: &displays,
        airframe: Some(airframe),
        ..Readings::NONE
    };
    let lent = Lent {
        layers: Some(layers),
        ..Lent::default()
    };
    deck.step_with(
        now,
        HandedOver::new(Events::new().last(), &readings),
        hands,
        db,
        lent,
    )
    .unwrap();
}

#[test]
fn renders_terrain_page_warning_and_overlay_badge() {
    let db = RidgeDb(2_500.0);
    let mut deck = Deck::default();
    let mut layers = Layers::NONE;
    let hands = [
        Hand {
            on: Display::MultiFunction,
            act: Act::SmallFms(5),
        },
        Hand {
            on: Display::Flight,
            act: Act::Softkey(2),
        },
        Hand {
            on: Display::Flight,
            act: Act::Softkey(4),
        },
        Hand {
            on: Display::Flight,
            act: Act::Softkey(4),
        },
        Hand {
            on: Display::Flight,
            act: Act::Softkey(1),
        },
        Hand {
            on: Display::Flight,
            act: Act::Softkey(2),
        },
    ];
    run_step(&mut deck, &mut layers, &db, &hands);
    let mut mfd_face = MultiFunctionFace::new().unwrap();
    let mut pfd_face = FlightFace::new().unwrap();
    let mfd = deck.multi_function_display().unwrap().unit.shown();
    assert!(mfd.map.unwrap().is_terrain);
    assert!(!mfd_face.frame(mfd, &layers).unwrap().sheets.is_empty());
    let pfd = deck.flight_display().unwrap().unit.shown();
    assert!(pfd.over_ground.map.unwrap().terrain.is_some());
    assert!(!pfd_face.frame(pfd, &layers).unwrap().sheets.is_empty());
}
