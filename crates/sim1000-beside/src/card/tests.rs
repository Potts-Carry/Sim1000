// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use sim_glass::{MapContent, Rect};
use sim_glass_maps::Corner;
use sim1000::{FlightFace, MultiFunctionFace};
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::flight_display::svt::{SvtPrefs, SvtView};
use sim1000_avionics::map::{Layers, Map};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;

use super::*;

fn overlaps(a: Rect, b: Rect) -> bool {
    a.x < b.right() && a.right() > b.x && a.y < b.bottom() && a.bottom() > b.y
}

#[test]
fn svt_credit_place_sits_in_upper_right_clear_of_pfd_instruments() {
    let screen = Rect::new(0.0, 0.0, 1024.0, 768.0);
    let mut display = FlightDisplay::default();
    let deg = avionics_base::readings::Range::<avionics_base::readings::Degrees>::new(-90.0, 90.0)
        .unwrap();
    display.attitude.pitch = avionics_base::readings::Reading::measured(0.0, deg);
    display.attitude.bank = avionics_base::readings::Reading::measured(0.0, deg);
    display.attitude_notice = None;
    display.over_ground.svt = SvtView {
        prefs: SvtPrefs {
            terrain: true,
            ..SvtPrefs::default()
        },
        active: true,
        lat_deg: Some(39.0),
        lon_deg: Some(-95.0),
        heading_true_deg: Some(0.0),
        alt_ft: Some(5_000.0),
        ..SvtView::default()
    };
    let mut face = FlightFace::new().unwrap();
    face.set_host_terrain(true);
    let frame = face.frame(&display, &Layers::NONE).unwrap();
    let places = credit_places(&frame);
    let svt = places
        .iter()
        .find(|p| p.id == "svt")
        .expect("svt credit place");
    assert_eq!(svt.corner, Corner::UpperRight);
    assert_eq!(svt.seen, Rect::new(820.0, 84.0, 200.0, 56.0));
    assert!(
        svt.seen.x >= screen.x
            && svt.seen.y >= screen.y
            && svt.seen.right() <= screen.right()
            && svt.seen.bottom() <= screen.bottom()
    );
    // Disjoint from OAT/ISA, softkeys, flight_id/facility, altitude tape, inset map, crew alerts,
    // and lower-right corner window.
    let protected = [
        ("oat_isa", Rect::new(0.0, 687.5, 200.0, 47.5)),
        ("softkeys", Rect::new(0.0, 737.5, 1024.0, 30.5)),
        ("flight_id_facility", Rect::new(774.0, 57.0, 250.0, 23.5)),
        ("altitude_tape", Rect::new(703.5, 115.0, 105.0, 340.0)),
        ("inset_map", Rect::new(0.0, 483.75, 241.0, 227.25)),
        ("crew_alerts", Rect::new(877.0, 424.0, 146.0, 100.0)),
        ("corner_window", Rect::new(717.0, 490.0, 306.0, 221.0)),
    ];
    for (name, rect) in protected {
        assert!(
            !overlaps(svt.seen, rect),
            "svt credit {:?} overlaps {name} {:?}",
            svt.seen,
            rect
        );
    }
    // Verify clamping against a smaller viewport stays inside view.rect.
    let clamped = credits::clamp_to_rect(svt.seen, Rect::new(0.0, 0.0, 900.0, 120.0));
    assert_eq!(clamped, Rect::new(820.0, 84.0, 80.0, 36.0));
    assert!(matches!(
        frame.maps().find(|v| v.id == "svt").map(|v| &v.content),
        Some(MapContent::Conformal(_))
    ));
}

#[test]
fn credit_places_stay_inside_each_requested_map() {
    let map = Map {
        at: Placed::Measured(Some(LatLon::new(39.0, -95.0))),
        ..Map::default()
    };
    let shown = MultiFunctionDisplay {
        map: Some(map),
        ..MultiFunctionDisplay::default()
    };
    let mut face = MultiFunctionFace::new().unwrap();
    let frame = face.frame(&shown, &Layers::NONE).unwrap();
    let places = credit_places(&frame);
    assert_eq!(places.len(), 1);
    assert_eq!(places[0].id, "pages");
    assert_eq!(places[0].corner, Corner::LowerLeft);
    let view = frame.maps().next().unwrap();
    assert_eq!(places[0].seen, view.rect);
}

#[test]
fn without_maps_cards_start_with_host_terrain_false() {
    let cards = Card::both_without_maps_blocking();
    for card in &cards {
        assert!(!card.host_terrain_ready());
        assert!(!card.host_terrain_flag().load(Ordering::Relaxed));
    }
}
