// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use sim_glass_maps::Corner;
use sim1000::MultiFunctionFace;
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::map::{Layers, Map};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;

use super::*;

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
