// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use avionics_base::earth::LatLon;
use avionics_base::navdata::{NavDb, NavDbError};
use avionics_base::readings::{
    AirData, Airframe, Bearing, Feet, FeetPerMinute, Heading, Knots, Message, Position, Quantity,
    Range, Reading, Readings, Track, UnitKind, Variation,
};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::{STEP, Time};

use super::*;
use crate::deck::{Deck, Hand, Lent};
use crate::map::Layers;
use crate::softkeys::Display;
use crate::softkeys::levels::Look;
use crate::unit::Act;
use crate::voices::Saying;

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

fn ownship(altitude_ft: f64, vs_fpm: f64) -> Ownship {
    Ownship {
        at: LatLon::new(40.0, -75.0),
        altitude_ft: Some(altitude_ft),
        above_ground_ft: Some(altitude_ft - 500.0),
        track_deg: 0.0,
        ground_speed_kt: 120.0,
        vertical_fpm: Some(vs_fpm),
        air_vs_fpm: vs_fpm,
        on_ground: false,
        terrain_failed: false,
    }
}

fn step_deck(
    deck: &mut Deck,
    now: Time,
    hands: &[Hand],
    db: &dyn NavDb,
    layers: &mut Layers,
    gps_alt_ft: f64,
) {
    let pos = [Message::measured(
        now,
        UnitKind::SatelliteReceiver,
        1,
        Position {
            latitude: is(40.0),
            longitude: is(-75.0),
            height_above_sea: is::<Feet>(gps_alt_ft),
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
            pressure_altitude: is::<Feet>(10_000.0),
            vertical_speed: is::<FeetPerMinute>(0.0),
            ..AirData::default()
        },
    )];
    let sensors = DeckSensors {
        pos: &pos,
        heading: &heading,
        track: &track,
        air: &air,
    };
    step_rest(deck, now, hands, db, layers, sensors);
}

struct DeckSensors<'a> {
    pos: &'a [Message<Position>],
    heading: &'a [Message<Heading>],
    track: &'a [Message<Track>],
    air: &'a [Message<AirData>],
}

fn step_rest(
    deck: &mut Deck,
    now: Time,
    hands: &[Hand],
    db: &dyn NavDb,
    layers: &mut Layers,
    sensors: DeckSensors<'_>,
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
        position: sensors.pos,
        heading: sensors.heading,
        track: sensors.track,
        air: sensors.air,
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

/// [2: TER-005] [2: TER-008] [2: TER-035] [2: TER-036]
#[test]
fn system_raises_warning_and_caution_and_mutes_or_inhibits() {
    let mut sys = TerrainSystem::new();
    let mut prefs = TerrainPrefs::default();
    let db = RidgeDb(2_500.0);
    let t0 = Time::START.after(STEP);
    // Impacting ridge -> warning.
    sys.follow(t0, Some(&ownship(2_400.0, 0.0)), &db, prefs);
    assert_eq!(sys.alert().unwrap().level, AlertLevel::Warning);
    assert_eq!(sys.pending_saying(), Some(Saying::TerrainPullUp));
    assert!(sys.is_telling_alert());

    // Mute silences warning voice without clearing alert.
    assert!(sys.press(MUTE_KEY, t0, &mut prefs));
    assert!(!sys.is_telling_alert());
    assert!(sys.alert().is_some());

    // Inhibit clears forward-looking alert.
    assert!(sys.press(INHIBIT_KEY, t0, &mut prefs));
    assert!(prefs.inhibited);
    sys.follow(t0.after(STEP), Some(&ownship(2_400.0, 0.0)), &db, prefs);
    assert!(sys.alert().is_none());
    assert_eq!(sys.badge(prefs).status_plate(), Some("TER INH"));
}

#[test]
fn test_mode_suppresses_alerts_and_expires() {
    let mut sys = TerrainSystem::new();
    let mut prefs = TerrainPrefs::default();
    let db = RidgeDb(2_500.0);
    let t0 = Time::START.after(STEP);
    assert!(sys.press(TEST_KEY, t0, &mut prefs));
    sys.follow(t0.after(STEP), Some(&ownship(2_400.0, 0.0)), &db, prefs);
    assert!(sys.is_testing());
    assert!(sys.alert().is_none());
    assert_eq!(sys.badge(prefs).status_plate(), Some("TER TEST"));

    // After TEST_DURATION self-test ends and live alerting resumes.
    sys.follow(
        t0.after(TEST_DURATION),
        Some(&ownship(2_400.0, 0.0)),
        &db,
        prefs,
    );
    assert!(!sys.is_testing());
    assert!(sys.alert().is_some());
}

/// [2: TER-008] [2: TER-038] [2: TER-048] [2: SYS-170]
#[test]
fn deck_uses_gps_altitude_wires_ter_softkey_and_terrain_page() {
    let mut deck = Deck::default();
    let mut layers = Layers::NONE;
    let db = RidgeDb(2_500.0);
    let mut now = Time::START.after(STEP);
    // Baro altitude in step_deck is 10,000 ft, but GPS altitude is 2,400 ft -> warning fires!
    step_deck(&mut deck, now, &[], &db, &mut layers, 2_400.0);
    assert_eq!(deck.sounds().says, Some(Saying::TerrainPullUp));

    // Open MFD Map - Terrain-SVS (small knob 5 clicks: open + 4 steps past Nav/Charts/Traffic/WX).
    now = now.after(STEP);
    step_deck(
        &mut deck,
        now,
        &[Hand {
            on: Display::MultiFunction,
            act: Act::SmallFms(5),
        }],
        &db,
        &mut layers,
        2_400.0,
    );
    let mfd = deck.multi_function_display().unwrap().unit.shown();
    assert_eq!(mfd.page, "Terrain-SVS");
    assert!(mfd.map.unwrap().is_terrain);
    assert_eq!(
        mfd.map.unwrap().terrain.unwrap().overlay,
        TerrainOverlayMode::Relative
    );
    let mute = mfd.softkeys[9].unwrap();
    assert_eq!((mute.label, mute.look), (MUTE_KEY, Look::Plain));

    // PFD Map/HSI -> TER cycles Off -> Topo -> REL.
    now = now.after(STEP);
    step_deck(
        &mut deck,
        now,
        &[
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
        ],
        &db,
        &mut layers,
        2_400.0,
    );
    let ter_key = deck.flight_display().unwrap().unit.shown().softkeys[3].unwrap();
    assert_eq!((ter_key.label, ter_key.choice), (TER_KEY, Some("REL")));
}

/// [2: MAP-120]
#[test]
fn mfd_map_opt_ter_cycles_overlay_modes() {
    let mut deck = Deck::default();
    let mut layers = Layers::NONE;
    let db = RidgeDb(2_500.0);
    let mut now = Time::START.after(STEP);

    // Well above the ridge so no active alert keeps the terrain badge attached when overlay is Off.
    step_deck(&mut deck, now, &[], &db, &mut layers, 10_000.0);

    // Open Map Opt (slot 3) on MFD Map - Navigation Map.
    now = now.after(STEP);
    step_deck(
        &mut deck,
        now,
        &[Hand {
            on: Display::MultiFunction,
            act: Act::Softkey(3),
        }],
        &db,
        &mut layers,
        10_000.0,
    );
    let mfd = deck.multi_function_display().unwrap().unit.shown();
    assert_eq!(mfd.page, "Navigation Map");
    let ter = mfd.softkeys[3].unwrap();
    assert_eq!((ter.label, ter.choice), (TER_KEY, Some("Off")));
    assert!(mfd.map.unwrap().terrain.is_none());

    // Press TER (slot 4): Off -> Topo -> REL -> Off.
    for (expected_label, expected_mode) in [
        ("Topo", Some(TerrainOverlayMode::Topo)),
        ("REL", Some(TerrainOverlayMode::Relative)),
        ("Off", None),
    ] {
        now = now.after(STEP);
        step_deck(
            &mut deck,
            now,
            &[Hand {
                on: Display::MultiFunction,
                act: Act::Softkey(4),
            }],
            &db,
            &mut layers,
            10_000.0,
        );
        let mfd = deck.multi_function_display().unwrap().unit.shown();
        let ter = mfd.softkeys[3].unwrap();
        assert_eq!((ter.label, ter.choice), (TER_KEY, Some(expected_label)));
        assert_eq!(
            mfd.map.unwrap().terrain.map(|badge| badge.overlay),
            expected_mode
        );
    }
}

#[test]
fn power_loss_clears_terrain_state() {
    let mut counted = Counted::default();
    let db = RidgeDb(2_500.0);
    let now = Time::START.after(STEP);
    counted.terrain.follow(
        now,
        Some(&ownship(2_400.0, 0.0)),
        &db,
        TerrainPrefs::default(),
    );
    assert!(counted.terrain.alert().is_some());
    let mut prefs = TerrainPrefs::default();
    assert!(counted.terrain.press(TEST_KEY, now, &mut prefs));
    assert!(counted.terrain.is_testing());
    counted.lose_power();
    assert!(counted.terrain.alert().is_none());
    assert!(!counted.terrain.is_testing());
}
