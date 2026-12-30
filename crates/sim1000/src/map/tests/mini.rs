// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Embedded mini-maps inside Direct-To, Waypoint Information, and Trip Planning boxes.

use avionics_base::memory::Ident;
use avionics_base::navdata::{AirspaceClass, EmptyNavDb, NavPoint, PointKind};
use sim_glass::{CanvasBuffers, Faces, Rect};
use sim1000_avionics::map::{Airspaces, Layers, Spot};
use sim1000_avionics::trip_page::{
    End, FuelStats, Inputs, Legs, Mode, OtherStats, TripPage, TripStats,
};
use sim1000_avionics::waypoint::Waypoint;

use super::chains;
use crate::colours::{CYAN, MAGENTA, WHITE};
use crate::map::mini;
use crate::seen::{Shape, scene, texts};
use avionics_base::earth::LatLon;

const CLASS_B: sim_glass::Rgba8 = sim_glass::Rgba8::rgb(52, 130, 240);

fn sample_layers(centre: LatLon) -> Layers {
    let ring = [
        centre.moved(315.0, 4.0),
        centre.moved(45.0, 4.0),
        centre.moved(135.0, 4.0),
        centre.moved(225.0, 4.0),
    ]
    .map(Spot::of);
    Layers {
        airspaces: Airspaces::of([(AirspaceClass::B, &ring[..])]),
        ..Layers::NONE
    }
}

#[test]
fn waypoint_mini_map_draws_pin_airspace_range_and_direct_line() {
    let at = LatLon::new(39.0, -75.5);
    let ownship = at.moved(210.0, 6.0);
    let wpt = Waypoint::of_the_database(
        &NavPoint::new(Ident::new("KDOV").unwrap(), PointKind::Airport, at),
        &EmptyNavDb,
    );
    let layers = sample_layers(at);
    let rect = Rect::new(20.0, 20.0, 256.0, 216.0);
    let mut buffers = CanvasBuffers::new(Faces::load().unwrap());
    let bytes = buffers
        .scene(|canvas| mini::draw_waypoint(canvas, rect, Some(&wpt), Some(ownship), &layers))
        .unwrap();
    let seen = scene(&bytes);

    assert!(texts(&seen, WHITE).iter().any(|(w, _)| w == "KDOV"));
    assert!(texts(&seen, CYAN).iter().any(|(w, _)| w == "10NM"));
    assert_eq!(chains(&seen, CLASS_B, 2.0).len(), 1);
    assert_eq!(chains(&seen, MAGENTA, 2.0).len(), 1);
    assert!(
        seen.iter()
            .any(|one| matches!(one.shape, Shape::Arc(_, r, _) if r > 15.0))
    );
}

#[test]
fn trip_mini_map_draws_route_line_endpoints_and_auto_range() {
    let from = LatLon::new(39.0, -75.5);
    let to = from.moved(60.0, 40.0);
    let page = TripPage {
        mode: Mode::Automatic,
        is_by_waypoints: true,
        plan: 0,
        legs: Legs::All,
        ends: [
            End::Waypoint(Ident::new("KDOV").unwrap()),
            End::Waypoint(Ident::new("KPHL").unwrap()),
        ],
        ends_at: [Some(from), Some(to)],
        inputs: Inputs::default(),
        departure: None,
        setting: None,
        told_in: (
            sim1000_avionics::setup::TimeFormat::Utc,
            avionics_base::readings::PressureUnit::Inches,
        ),
        is_speed_reckoned: false,
        is_way_reckoned: false,
        trip: TripStats::default(),
        fuel: FuelStats::default(),
        other: OtherStats::default(),
        cursor: None,
        duplicates: None,
        way: sim1000_avionics::dead_reckoning::Placed::default(),
    };
    let layers = sample_layers(from.moved(60.0, 20.0));
    let rect = Rect::new(10.0, 10.0, 255.8, 283.5);
    let mut buffers = CanvasBuffers::new(Faces::load().unwrap());
    let bytes = buffers
        .scene(|canvas| mini::draw_trip(canvas, rect, &page, &layers))
        .unwrap();
    let seen = scene(&bytes);

    let words = texts(&seen, WHITE);
    assert!(words.iter().any(|(w, _)| w == "KDOV"));
    assert!(words.iter().any(|(w, _)| w == "KPHL"));
    assert!(texts(&seen, CYAN).iter().any(|(w, _)| w == "30NM"));
    assert_eq!(chains(&seen, MAGENTA, 2.5).len(), 1);
    assert_eq!(chains(&seen, CLASS_B, 2.0).len(), 1);
}
