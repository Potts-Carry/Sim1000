// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use core::num::NonZeroU8;

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::readings::{
    AirData, Airframe, Bearing, Feet, FeetPerMinute, Heading, Knots, Message, Position, Quantity,
    Range, Reading, Readings, Track, UnitKind, Variation,
};
use avionics_base::time::{STEP, Time};

use super::*;
use crate::deck::{Deck, Hand, Lent};
use crate::map::{Layers, Orientation};
use crate::softkeys::Display;
use crate::softkeys::levels::Look;
use crate::unit::Act;
use crate::voices::Saying;

fn is<Q: Quantity>(value: f64) -> Reading<Q> {
    Reading::measured(value, Range::new(value, value).unwrap())
}

fn ident(text: &str) -> Ident {
    Ident::new(text).unwrap()
}

fn ownship_at(on_ground: bool) -> Ownship {
    Ownship {
        at: LatLon::new(40.0, -75.0),
        pressure_altitude_ft: Some(5_000.0),
        gps_altitude_ft: Some(5_000.0),
        vs_fpm: 0.0,
        gps_vertical_fpm: Some(0.0),
        track_deg: 0.0,
        ground_speed_kt: 110.0,
        on_ground,
    }
}

fn target(name: &str, lat_deg: f64, lon_deg: f64, alt_ft: f64, track: f64, spd: f64) -> Traffic {
    Traffic {
        ident: ident(name),
        at: LatLon::new(lat_deg, lon_deg),
        altitude_ft: Some(alt_ft),
        geometric_ft: Some(alt_ft),
        vs_fpm: 0.0,
        track_deg: Some(track),
        ground_speed_kt: spd,
        on_ground: false,
        vehicle: false,
        age_s: 0.0,
    }
}

struct Sensors<'a> {
    pos: &'a [Message<Position>],
    heading: &'a [Message<Heading>],
    track: &'a [Message<Track>],
    air: &'a [Message<AirData>],
}

fn step_deck(
    deck: &mut Deck,
    now: Time,
    hands: &[Hand],
    feed: Option<&TrafficFeed<'_>>,
    layers: &mut Layers,
    on_ground: bool,
) {
    let pos = [Message::measured(
        now,
        UnitKind::SatelliteReceiver,
        1,
        Position {
            latitude: is(40.0),
            longitude: is(-75.0),
            height_above_sea: is::<Feet>(5_000.0),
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
            ground_speed: is::<Knots>(110.0),
        },
    )];
    let air = [Message::measured(
        now,
        UnitKind::AirData,
        1,
        AirData {
            pressure_altitude: is::<Feet>(5_000.0),
            vertical_speed: is::<FeetPerMinute>(0.0),
            ..AirData::default()
        },
    )];
    let sensors = Sensors {
        pos: &pos,
        heading: &heading,
        track: &track,
        air: &air,
    };
    step_with_sensors(deck, now, hands, feed, layers, on_ground, sensors);
}

fn step_with_sensors(
    deck: &mut Deck,
    now: Time,
    hands: &[Hand],
    feed: Option<&TrafficFeed<'_>>,
    layers: &mut Layers,
    on_ground: bool,
    sensors: Sensors<'_>,
) {
    let var = Message::measured(
        now,
        UnitKind::SatelliteReceiver,
        1,
        Variation { east: is(0.0) },
    );
    let display = [
        Message::measured(now, UnitKind::Display, 1, Default::default()),
        Message::measured(now, UnitKind::Display, 2, Default::default()),
    ];
    let airframe = Message::measured(
        now,
        UnitKind::EngineInterface,
        NonZeroU8::MIN.get(),
        Airframe {
            on_ground: Reading::told(on_ground),
            ..Airframe::default()
        },
    );
    let readings = Readings {
        position: sensors.pos,
        heading: sensors.heading,
        track: sensors.track,
        air: sensors.air,
        variation: Some(var),
        displays: &display,
        airframe: Some(airframe),
        ..Readings::NONE
    };
    let lent = Lent {
        layers: Some(layers),
        traffic: feed,
        ..Lent::default()
    };
    let handed =
        avionics_base::step::HandedOver::new(avionics_base::step::Events::new().last(), &readings);
    deck.step_with(
        now,
        handed,
        hands,
        &avionics_base::navdata::EmptyNavDb,
        lent,
    )
    .unwrap();
}

/// [2: TFC-076] [2: TFC-077] [2: TFC-087]
#[test]
fn system_classifies_targets_and_emits_alert_and_lost_calls() {
    let mut sys = TrafficSystem::new();
    let prefs = TrafficPrefs::default();
    let own = ownship_at(false);
    let now = Time::START.after(STEP);
    // Closing head-on target inside 0.35 NM / 30 s look-ahead triggers TA.
    let targets = [
        target("ALERT1", 40.008, -75.0, 5_000.0, 180.0, 120.0),
        target("NEAR1", 40.05, -75.0, 5_500.0, 90.0, 90.0),
        target("OTHER1", 40.15, -75.0, 6_000.0, 270.0, 90.0),
        Traffic {
            ident: ident("GND1"),
            at: LatLon::new(40.02, -75.0),
            altitude_ft: Some(5_000.0),
            on_ground: true,
            ..Traffic::default()
        },
    ];
    let feed = TrafficFeed {
        receiver: ReceiverState::Operating,
        service: TrafficService::Full,
        targets: &targets,
    };
    sys.follow(now, Some(&own), Some(&feed), prefs);
    assert_eq!(sys.pending_call(), Some(Call::Traffic));
    assert!(sys.is_telling_alert());
    // Airborne snapshot hides ground target.
    let snap = sys.snapshot(prefs, true);
    assert_eq!(snap.tracks.len(), 3);
    assert_eq!(snap.tracks.items()[0].threat, Threat::Alert);
    assert_eq!(snap.tracks.items()[1].threat, Threat::Near);
    assert_eq!(snap.tracks.items()[2].threat, Threat::Other);

    // Muting silences the alert without hiding the TA symbol.
    let mut p = prefs;
    assert!(sys.press(MUTE_KEY, now, &mut p));
    assert!(!sys.is_telling_alert());
    assert!(sys.has_alert());

    // Dropping the feed calls TrafficLost once.
    sys.follow(now.after(STEP), Some(&own), None, prefs);
    assert_eq!(sys.pending_call(), Some(Call::TrafficLost));
    assert_eq!(sys.receiver(), ReceiverState::Failed);
    assert!(sys.snapshot(prefs, true).tracks.is_empty());
}

/// [2: TFC-072] [2: TFC-073] [2: TFC-134] [2: TFC-135] [2: TFC-136]
#[test]
fn snapshot_filters_ground_and_threat_modes() {
    let mut sys = TrafficSystem::new();
    let own = ownship_at(true);
    let now = Time::START.after(STEP);
    let targets = [
        target("NEAR1", 40.04, -75.0, 5_100.0, 90.0, 90.0),
        target("OTHER1", 40.15, -75.0, 6_000.0, 270.0, 90.0),
        Traffic {
            ident: ident("GND1"),
            at: LatLon::new(40.01, -75.0),
            altitude_ft: Some(5_000.0),
            on_ground: true,
            ..Traffic::default()
        },
    ];
    let feed = TrafficFeed {
        receiver: ReceiverState::Operating,
        service: TrafficService::Full,
        targets: &targets,
    };
    let mut prefs = TrafficPrefs {
        filter: TrafficFilter::All,
        ..TrafficPrefs::default()
    };
    sys.follow(now, Some(&own), Some(&feed), prefs);
    // On ground, all 3 appear on overlay with All Traffic.
    assert_eq!(sys.snapshot(prefs, false).tracks.len(), 3);
    prefs.filter = TrafficFilter::TaPa;
    assert_eq!(sys.snapshot(prefs, false).tracks.len(), 1);
    prefs.filter = TrafficFilter::TaOnly;
    assert_eq!(sys.snapshot(prefs, false).tracks.len(), 0);
    // Dedicated page ignores overlay filter.
    assert_eq!(sys.snapshot(prefs, true).tracks.len(), 3);
}

#[test]
fn standby_and_test_modes_behave_and_expire() {
    let mut sys = TrafficSystem::new();
    let mut prefs = TrafficPrefs::default();
    let own = ownship_at(false);
    let t0 = Time::START.after(STEP);
    let targets = [target("T1", 40.04, -75.0, 5_000.0, 90.0, 90.0)];
    let feed = TrafficFeed {
        receiver: ReceiverState::Operating,
        service: TrafficService::Full,
        targets: &targets,
    };
    assert!(sys.press(STANDBY_KEY, t0, &mut prefs));
    sys.follow(t0, Some(&own), Some(&feed), prefs);
    assert_eq!(sys.mode(), TrafficMode::Standby);
    assert!(sys.snapshot(prefs, true).tracks.is_empty());

    assert!(sys.press(TEST_KEY, t0, &mut prefs));
    sys.follow(t0.after(STEP), Some(&own), Some(&feed), prefs);
    assert_eq!(sys.mode(), TrafficMode::Test);
    assert!(sys.snapshot(prefs, true).tracks.is_empty());

    // After TEST_DURATION it returns to Operating automatically.
    sys.follow(t0.after(TEST_DURATION), Some(&own), Some(&feed), prefs);
    assert_eq!(sys.mode(), TrafficMode::Operating);
    assert_eq!(sys.snapshot(prefs, true).tracks.len(), 1);

    // ALT Mode and Motion keys cycle through every value.
    assert!(sys.press(ALT_MODE_KEY, t0, &mut prefs));
    assert_eq!(prefs.altitude, AltitudeMode::Above);
    assert!(sys.press(MOTION_KEY, t0, &mut prefs));
    assert_eq!(prefs.vectors, VectorMode::Absolute);
    assert!(sys.press(MOTION_KEY, t0, &mut prefs));
    assert_eq!(prefs.vectors, VectorMode::Relative);
    assert!(sys.press(MOTION_KEY, t0, &mut prefs));
    assert_eq!(prefs.vectors, VectorMode::Off);
    assert!(!sys.press("Unknown", t0, &mut prefs));
}

/// [2: TFC-014] [2: TFC-016] [2: TFC-140] [2: TFC-141] [2: TFC-142] [2: TFC-143] [2: ANN-051]
#[test]
fn deck_wires_traffic_page_softkeys_and_voice_calls() {
    let mut deck = Deck::default();
    let mut layers = Layers::NONE;
    let mut now = Time::START.after(STEP);
    let targets = [target("ALERT1", 40.008, -75.0, 5_000.0, 180.0, 120.0)];
    let feed = TrafficFeed {
        receiver: ReceiverState::Operating,
        service: TrafficService::Full,
        targets: &targets,
    };
    step_deck(&mut deck, now, &[], Some(&feed), &mut layers, false);
    assert_eq!(deck.sounds().says, Some(Saying::Traffic));
    assert_eq!(layers.traffic.tracks.len(), 1);

    // PFD TFC Map opens heading-up inset traffic map; pressing again closes it.
    now = now.after(STEP);
    let press_tfc = [Hand {
        on: Display::Flight,
        act: Act::Softkey(3),
    }];
    step_deck(&mut deck, now, &press_tfc, Some(&feed), &mut layers, false);
    let pfd_map = deck
        .flight_display()
        .unwrap()
        .unit
        .shown()
        .over_ground
        .map
        .unwrap();
    assert!(pfd_map.is_traffic);
    assert_eq!(pfd_map.orientation, Orientation::Heading);
    assert!(pfd_map.traffic.is_some());

    now = now.after(STEP);
    step_deck(&mut deck, now, &press_tfc, Some(&feed), &mut layers, false);
    assert!(
        deck.flight_display()
            .unwrap()
            .unit
            .shown()
            .over_ground
            .map
            .is_none()
    );

    // MFD opens Map - Traffic Map via small knob (3 clicks: open window + 2 steps).
    now = now.after(STEP);
    let open_page = [Hand {
        on: Display::MultiFunction,
        act: Act::SmallFms(3),
    }];
    step_deck(&mut deck, now, &open_page, Some(&feed), &mut layers, false);
    let mfd = deck.multi_function_display().unwrap().unit.shown();
    assert_eq!(mfd.page, "Traffic Map");
    let mfd_map = mfd.map.unwrap();
    assert!(mfd_map.is_traffic);
    assert_eq!(mfd_map.orientation, Orientation::Heading);
    let mute = mfd.softkeys[9].unwrap();
    assert_eq!((mute.label, mute.look), (MUTE_KEY, Look::Plain));

    // Drop feed -> TrafficNotAvailable voice call.
    now = now.after(STEP);
    step_deck(&mut deck, now, &[], None, &mut layers, false);
    assert_eq!(deck.sounds().says, Some(Saying::TrafficNotAvailable));
}

#[test]
fn power_loss_clears_traffic_state() {
    let mut counted = crate::engine_strip::Counted::default();
    let now = Time::START.after(STEP);
    let own = ownship_at(false);
    let targets = [target("ALERT1", 40.008, -75.0, 5_000.0, 180.0, 120.0)];
    let feed = TrafficFeed {
        receiver: ReceiverState::Operating,
        service: TrafficService::Full,
        targets: &targets,
    };
    counted
        .traffic
        .follow(now, Some(&own), Some(&feed), TrafficPrefs::default());
    assert!(counted.traffic.has_alert());
    let mut prefs = TrafficPrefs::default();
    assert!(counted.traffic.press(TEST_KEY, now, &mut prefs));
    assert_eq!(counted.traffic.mode(), TrafficMode::Test);
    counted.lose_power();
    assert!(!counted.traffic.has_alert());
    assert_eq!(counted.traffic.mode(), TrafficMode::Operating);
    assert!(
        counted
            .traffic
            .snapshot(TrafficPrefs::default(), true)
            .tracks
            .is_empty()
    );
}
