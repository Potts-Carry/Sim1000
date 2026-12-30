// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Unit tests for the fixed-size local [`TerrainGrid`].

use avionics_base::earth::LatLon;
use avionics_base::navdata::{NavDb, NavDbError};

use super::*;

struct SlopeDb;

impl NavDb for SlopeDb {
    fn terrain_ft(&self, at: LatLon) -> Result<Option<f64>, NavDbError> {
        let north_nm = (at.lat_deg - 40.0) * 60.0;
        Ok(Some(1_000.0 + north_nm * 200.0))
    }
}

struct EmptyDb;

impl NavDb for EmptyDb {
    fn terrain_ft(&self, _at: LatLon) -> Result<Option<f64>, NavDbError> {
        Err(NavDbError::Missing)
    }
}

#[test]
fn samples_interpolates_and_clears_terrain_grid() {
    let origin = LatLon::new(40.0, -75.0);
    let mut grid = TerrainGrid::EMPTY;
    assert!(!grid.has_data);
    assert!(grid.needs_sample(origin));
    assert_eq!(grid.sample_ft(origin), None);

    grid.sample_from(origin, &SlopeDb);
    assert!(grid.has_data);
    assert!(!grid.needs_sample(origin));
    assert!(grid.needs_sample(LatLon::new(40.02, -75.0)));

    let center_ft = grid.sample_ft(origin).unwrap();
    assert!((center_ft - 1_000.0).abs() < 2.0, "{center_ft}");
    let ahead_ft = grid.sample_ft(LatLon::new(40.05, -75.0)).unwrap();
    assert!((ahead_ft - 1_600.0).abs() < 5.0, "{ahead_ft}");
    assert_eq!(grid.sample_ft(LatLon::new(41.0, -75.0)), None);

    grid.clear();
    assert!(!grid.has_data);
    assert_eq!(grid.origin, None);
}

#[test]
fn missing_database_leaves_grid_without_data() {
    let mut grid = TerrainGrid::EMPTY;
    grid.sample_from(LatLon::new(40.0, -75.0), &EmptyDb);
    assert!(!grid.has_data);
    assert_eq!(grid.sample_ft(LatLon::new(40.0, -75.0)), None);
}
