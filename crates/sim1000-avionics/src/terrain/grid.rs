// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Fixed-size, zero-allocation local terrain elevation grid for SVT relief and `Terrain-SVS`.

use avionics_base::earth::LatLon;
use avionics_base::navdata::NavDb;

/// Number of elevation samples along each axis of [`TerrainGrid`].
pub const TERRAIN_SIDE: usize = 11;
/// Spacing between adjacent grid samples in nautical miles (covers ±10 NM around ownship).
pub const TERRAIN_STEP_NM: f64 = 2.0;
/// Sentinel stored for missing, uncovered, or failed terrain elevation cells.
pub const TERRAIN_NO_DATA: i16 = i16::MIN;
/// Minimum ownship displacement in degrees (~0.5 NM in latitude) before resampling the grid.
const RESAMPLE_DEG: f64 = 0.5 / 60.0;
/// Minimum cosine factor to avoid extreme longitude step blow-up near the poles.
const MIN_COS_LAT: f64 = 0.15;

/// Local north-up elevation grid centered on ownship, sampled from [`NavDb::terrain_ft`].
///
/// Kept on host-owned [`Layers`](crate::map::Layers) so [`Deck`](crate::deck::Deck) gains zero
/// stack footprint and `sim1000-avionics` stays free of heap allocation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TerrainGrid {
    /// Center coordinate of the last sampled grid.
    pub origin: Option<LatLon>,
    /// Latitude spacing between adjacent rows, degrees.
    pub step_lat_deg: f64,
    /// Longitude spacing between adjacent columns, degrees.
    pub step_lon_deg: f64,
    /// Elevations in feet above sea level (`[row][col]`, south to north, west to east).
    pub heights_ft: [[i16; TERRAIN_SIDE]; TERRAIN_SIDE],
    /// Whether at least one cell in `heights_ft` holds valid elevation data.
    pub has_data: bool,
}

impl Default for TerrainGrid {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl TerrainGrid {
    /// Empty terrain grid with no elevation data loaded.
    pub const EMPTY: Self = Self {
        origin: None,
        step_lat_deg: TERRAIN_STEP_NM / 60.0,
        step_lon_deg: TERRAIN_STEP_NM / 60.0,
        heights_ft: [[TERRAIN_NO_DATA; TERRAIN_SIDE]; TERRAIN_SIDE],
        has_data: false,
    };

    /// Clears all sampled elevations back to [`Self::EMPTY`].
    pub fn clear(&mut self) {
        *self = Self::EMPTY;
    }

    /// Whether the grid should be resampled for ownship position `at`.
    #[must_use]
    pub fn needs_sample(&self, at: LatLon) -> bool {
        let Some(origin) = self.origin else {
            return true;
        };
        let dlat = (at.lat_deg - origin.lat_deg).abs();
        let dlon = (at.lon_deg - origin.lon_deg).abs() * libm::cos(at.lat_deg.to_radians()).abs();
        dlat >= RESAMPLE_DEG || dlon >= RESAMPLE_DEG
    }

    /// Samples a `TERRAIN_SIDE × TERRAIN_SIDE` elevation grid centered on `origin` from `db`.
    pub fn sample_from(&mut self, origin: LatLon, db: &dyn NavDb) {
        if !origin.is_on_earth() {
            self.clear();
            return;
        }
        let step_lat = TERRAIN_STEP_NM / 60.0;
        let cos_lat = libm::cos(origin.lat_deg.to_radians())
            .abs()
            .max(MIN_COS_LAT);
        let step_lon = step_lat / cos_lat;
        let half = (TERRAIN_SIDE / 2) as f64;
        let mut heights = [[TERRAIN_NO_DATA; TERRAIN_SIDE]; TERRAIN_SIDE];
        let mut any = false;
        for (row_idx, row) in heights.iter_mut().enumerate() {
            let lat_deg = origin.lat_deg + (row_idx as f64 - half) * step_lat;
            for (col_idx, cell) in row.iter_mut().enumerate() {
                let lon_deg = origin.lon_deg + (col_idx as f64 - half) * step_lon;
                let probe = LatLon { lat_deg, lon_deg };
                if !probe.is_on_earth() {
                    continue;
                }
                if let Ok(Some(ft)) = db.terrain_ft(probe)
                    && ft.is_finite()
                {
                    let clamped = libm::round(ft).clamp(-32_000.0, 32_000.0) as i16;
                    *cell = if clamped == TERRAIN_NO_DATA {
                        TERRAIN_NO_DATA.saturating_add(1)
                    } else {
                        clamped
                    };
                    any = true;
                }
            }
        }
        self.origin = Some(origin);
        self.step_lat_deg = step_lat;
        self.step_lon_deg = step_lon;
        self.heights_ft = heights;
        self.has_data = any;
    }

    /// Raw elevation of cell `(row, col)` in feet, if resident.
    #[must_use]
    pub fn cell_ft(&self, row: usize, col: usize) -> Option<f64> {
        let value = *self.heights_ft.get(row)?.get(col)?;
        (value != TERRAIN_NO_DATA).then_some(f64::from(value))
    }

    /// Geographic center of cell `(row, col)`.
    #[must_use]
    pub fn cell_center(&self, row: usize, col: usize) -> Option<LatLon> {
        let origin = self.origin?;
        if row >= TERRAIN_SIDE || col >= TERRAIN_SIDE {
            return None;
        }
        let half = (TERRAIN_SIDE / 2) as f64;
        Some(LatLon {
            lat_deg: origin.lat_deg + (row as f64 - half) * self.step_lat_deg,
            lon_deg: origin.lon_deg + (col as f64 - half) * self.step_lon_deg,
        })
    }

    /// Bilinearly interpolates terrain elevation in feet at `at`, if inside the resident grid.
    #[must_use]
    pub fn sample_ft(&self, at: LatLon) -> Option<f64> {
        if !self.has_data {
            return None;
        }
        let origin = self.origin?;
        if self.step_lat_deg <= 0.0 || self.step_lon_deg <= 0.0 {
            return None;
        }
        let half = (TERRAIN_SIDE / 2) as f64;
        let max_idx = (TERRAIN_SIDE.saturating_sub(1)) as f64;
        let rf = (at.lat_deg - origin.lat_deg) / self.step_lat_deg + half;
        let cf = (at.lon_deg - origin.lon_deg) / self.step_lon_deg + half;
        if !(0.0..=max_idx).contains(&rf) || !(0.0..=max_idx).contains(&cf) {
            return None;
        }
        let r0 = (libm::floor(rf) as usize).min(TERRAIN_SIDE.saturating_sub(1));
        let c0 = (libm::floor(cf) as usize).min(TERRAIN_SIDE.saturating_sub(1));
        let r1 = r0.saturating_add(1).min(TERRAIN_SIDE.saturating_sub(1));
        let c1 = c0.saturating_add(1).min(TERRAIN_SIDE.saturating_sub(1));
        let tr = rf - r0 as f64;
        let tc = cf - c0 as f64;
        let corners = [
            (self.cell_ft(r0, c0), (1.0 - tr) * (1.0 - tc)),
            (self.cell_ft(r0, c1), (1.0 - tr) * tc),
            (self.cell_ft(r1, c0), tr * (1.0 - tc)),
            (self.cell_ft(r1, c1), tr * tc),
        ];
        let (mut sum, mut weight) = (0.0, 0.0);
        for (value, w) in corners {
            if let Some(ft) = value
                && w > 0.0
            {
                sum += ft * w;
                weight += w;
            }
        }
        (weight > 0.0).then_some(sum / weight)
    }
}

#[cfg(test)]
mod tests;
