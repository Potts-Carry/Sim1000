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

struct EmptyTerrainDb;

impl NavDb for EmptyTerrainDb {
    fn terrain_ft(&self, _at: LatLon) -> Result<Option<f64>, NavDbError> {
        Err(NavDbError::Missing)
    }
}

#[test]
fn terrain_svs_page_renders_dem_relief_and_no_data_notice() {
    let open = [Hand {
        on: Display::MultiFunction,
        act: Act::SmallFms(5),
    }];
    let mut face = MultiFunctionFace::new().unwrap();

    let mut deck_ok = Deck::default();
    let mut layers_ok = Layers::NONE;
    run_step(&mut deck_ok, &mut layers_ok, &RidgeDb(2_500.0), &open);
    assert!(layers_ok.terrain.has_data);
    let mfd_ok = deck_ok.multi_function_display().unwrap().unit.shown();
    let badge_ok = mfd_ok.map.unwrap().terrain.unwrap();
    assert!(badge_ok.has_data);
    assert_eq!(badge_ok.ground_ft, Some(500));
    assert_eq!(badge_ok.clearance_ft, Some(1_900));
    let frame_ok = face.frame(mfd_ok, &layers_ok).unwrap();

    let mut deck_empty = Deck::default();
    let mut layers_empty = Layers::NONE;
    run_step(&mut deck_empty, &mut layers_empty, &EmptyTerrainDb, &open);
    assert!(!layers_empty.terrain.has_data);
    let mfd_empty = deck_empty.multi_function_display().unwrap().unit.shown();
    assert!(!mfd_empty.map.unwrap().terrain.unwrap().has_data);
    let frame_empty = face.frame(mfd_empty, &layers_empty).unwrap();
    assert_ne!(frame_ok, frame_empty);
}

#[test]
fn host_maps_skips_coarse_topo_grid_while_keeping_relative_and_terrain_page() {
    use sim1000_avionics::terrain::{TerrainBadge, TerrainGrid, TerrainOverlayMode};

    let mut grid = TerrainGrid::EMPTY;
    grid.has_data = true;
    let map_with = |overlay, is_terrain| sim1000_avionics::map::Map {
        terrain: Some(TerrainBadge {
            overlay,
            alert: None,
            is_silenced: false,
            is_inhibited: false,
            uncharted: false,
            testing: false,
            on_ground: false,
            ground_ft: None,
            clearance_ft: None,
            has_data: true,
        }),
        is_terrain,
        ..sim1000_avionics::map::Map::default()
    };
    let topo_nav = map_with(TerrainOverlayMode::Topo, false);
    let rel_nav = map_with(TerrainOverlayMode::Relative, false);
    let topo_page = map_with(TerrainOverlayMode::Topo, true);
    let off_nav = map_with(TerrainOverlayMode::Off, false);

    assert!(super::should_draw_grid(&topo_nav, &grid, false));
    assert!(!super::should_draw_grid(&topo_nav, &grid, true));
    assert!(super::should_draw_grid(&rel_nav, &grid, true));
    assert!(super::should_draw_grid(&topo_page, &grid, true));
    assert!(!super::should_draw_grid(&off_nav, &grid, false));
    assert!(!super::should_draw_grid(&off_nav, &grid, true));
}
