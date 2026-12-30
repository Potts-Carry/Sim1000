// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::readings::{
    AirData, Airframe, Bearing, Feet, FeetPerMinute, Heading, Knots, Message, Position, Quantity,
    Range, Reading, Readings, Track, UnitKind, Variation,
};
use avionics_base::step::HandedOver;
use avionics_base::time::{STEP, Time};
use sim1000_avionics::deck::{Deck, Hand, Lent};
use sim1000_avionics::map::Layers;
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::traffic::{ReceiverState, Traffic, TrafficFeed, TrafficService};
use sim1000_avionics::unit::Act;

use crate::{FlightFace, MultiFunctionFace};

fn is<Q: Quantity>(value: f64) -> Reading<Q> {
    Reading::measured(value, Range::new(value, value).unwrap())
}

fn target(
    name: &str,
    lat: f64,
    lon: f64,
    alt: f64,
    vs: f64,
    trk: Option<f64>,
    spd: f64,
) -> Traffic {
    Traffic {
        ident: Ident::new(name).unwrap(),
        at: LatLon::new(lat, lon),
        altitude_ft: Some(alt),
        geometric_ft: Some(alt),
        vs_fpm: vs,
        track_deg: trk,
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

fn step_with_traffic(
    deck: &mut Deck,
    layers: &mut Layers,
    now: Time,
    hands: &[Hand],
    targets: &[Traffic],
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
    step_sensors(deck, layers, now, hands, targets, sensors);
}

fn step_sensors(
    deck: &mut Deck,
    layers: &mut Layers,
    now: Time,
    hands: &[Hand],
    targets: &[Traffic],
    sensors: Sensors<'_>,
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
    let feed = TrafficFeed {
        receiver: ReceiverState::Operating,
        service: TrafficService::Full,
        targets,
    };
    let lent = Lent {
        layers: Some(layers),
        traffic: Some(&feed),
        ..Lent::default()
    };
    deck.step_with(
        now,
        HandedOver::new(avionics_base::step::Events::new().last(), &readings),
        hands,
        &avionics_base::navdata::EmptyNavDb,
        lent,
    )
    .unwrap();
}

#[test]
fn renders_traffic_page_nav_overlay_and_pfd_inset() {
    let targets = [
        target("TA1", 40.008, -75.0, 5_000.0, 0.0, Some(180.0), 120.0),
        target("TAFAR", 40.35, -74.9, 5_000.0, -700.0, Some(220.0), 180.0),
        target("PA1", 40.04, -74.95, 5_400.0, 600.0, Some(270.0), 100.0),
        target("PA2", 39.96, -75.04, 4_700.0, 0.0, None, 0.0),
        target("OTH1", 40.08, -75.06, 6_800.0, 0.0, Some(90.0), 140.0),
        Traffic {
            ident: Ident::new("NOALT").unwrap(),
            at: LatLon::new(39.95, -74.94),
            altitude_ft: None,
            track_deg: None,
            ..Traffic::default()
        },
    ];
    let mut deck = Deck::default();
    let mut layers = Layers::NONE;
    let mut now = Time::START.after(STEP);
    let mut mfd_face = MultiFunctionFace::new().unwrap();
    let mut pfd_face = FlightFace::new().unwrap();

    // Open MFD Traffic Map and turn on Motion vectors (Relative).
    let hands = [
        Hand {
            on: Display::MultiFunction,
            act: Act::SmallFms(3),
        },
        Hand {
            on: Display::Flight,
            act: Act::Softkey(3),
        },
    ];
    step_with_traffic(&mut deck, &mut layers, now, &hands, &targets);
    let mfd_shown = deck.multi_function_display().unwrap().unit.shown();
    assert!(mfd_shown.map.unwrap().is_traffic);
    let mfd_frame = mfd_face.frame(mfd_shown, &layers).unwrap();
    assert!(!mfd_frame.sheets.is_empty());

    let pfd_shown = deck.flight_display().unwrap().unit.shown();
    assert!(pfd_shown.over_ground.map.unwrap().is_traffic);
    let pfd_frame = pfd_face.frame(pfd_shown, &layers).unwrap();
    assert!(!pfd_frame.sheets.is_empty());

    // Switch MFD back to Navigation Map and enable Traffic overlay.
    now = now.after(STEP);
    let nav_hands = [
        Hand {
            on: Display::MultiFunction,
            act: Act::SmallFms(-3),
        },
        Hand {
            on: Display::MultiFunction,
            act: Act::Softkey(3),
        },
        Hand {
            on: Display::MultiFunction,
            act: Act::Softkey(1),
        },
    ];
    step_with_traffic(&mut deck, &mut layers, now, &nav_hands, &targets);
    let nav_shown = deck.multi_function_display().unwrap().unit.shown();
    assert!(!nav_shown.map.unwrap().is_traffic);
    assert!(nav_shown.map.unwrap().traffic.is_some());
    let nav_frame = mfd_face.frame(nav_shown, &layers).unwrap();
    assert!(!nav_frame.sheets.is_empty());
}

#[test]
fn dedicated_traffic_page_shows_standby_test_and_empty_notices() {
    let mut deck = Deck::default();
    let mut layers = Layers::NONE;
    let mut face = MultiFunctionFace::new().unwrap();
    let now = Time::START.after(STEP);
    let open = [Hand {
        on: Display::MultiFunction,
        act: Act::SmallFms(3),
    }];
    step_with_traffic(&mut deck, &mut layers, now, &open, &[]);
    let operating = deck.multi_function_display().unwrap().unit.shown();
    let f_op = face.frame(operating, &layers).unwrap();

    // Standby softkey (slot 5) switches banner to TRAFFIC STANDBY.
    let stby = [Hand {
        on: Display::MultiFunction,
        act: Act::Softkey(5),
    }];
    step_with_traffic(&mut deck, &mut layers, now.after(STEP), &stby, &[]);
    let standby = deck.multi_function_display().unwrap().unit.shown();
    let f_stby = face.frame(standby, &layers).unwrap();
    assert_ne!(f_op, f_stby);

    // Test softkey (slot 6) switches banner to TRAFFIC TEST.
    let test_h = [Hand {
        on: Display::MultiFunction,
        act: Act::Softkey(6),
    }];
    step_with_traffic(
        &mut deck,
        &mut layers,
        now.after(STEP).after(STEP),
        &test_h,
        &[],
    );
    let testing = deck.multi_function_display().unwrap().unit.shown();
    let f_test = face.frame(testing, &layers).unwrap();
    let words_of = |frame: &sim_glass::UnitFrame| -> Vec<String> {
        frame
            .sheets
            .iter()
            .flat_map(|s| s.scenes.iter())
            .flat_map(|sc| crate::seen::scene(&sc.scene))
            .filter_map(|item| match item.shape {
                crate::seen::Shape::Text(text, _, _, _) => Some(text),
                _ => None,
            })
            .collect()
    };
    assert!(words_of(&f_op).iter().any(|w| w == "NO TRAFFIC"));
    assert!(words_of(&f_stby).iter().any(|w| w == "TRAFFIC STANDBY"));
    assert!(words_of(&f_test).iter().any(|w| w == "TRAFFIC TEST"));
    assert_ne!(f_op, f_stby);
    assert_ne!(f_stby, f_test);
}
