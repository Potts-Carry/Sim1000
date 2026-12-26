// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;

use super::*;

/// The deck gets the field itself and not one that is known nowhere: it lies to the west in New York, to
/// the east in Seattle, and around the pole nobody goes by it.
#[test]
fn the_field_differs_from_place_to_place() {
    let east = |lat_deg, lon_deg| (variation().0)(LatLon::new(lat_deg, lon_deg));
    assert!((-14.0..-11.0).contains(&east(40.7, -74.0).unwrap()));
    assert!((14.0..17.0).contains(&east(47.6, -122.3).unwrap()));
    assert_eq!(east(89.0, 0.0), None);
}
