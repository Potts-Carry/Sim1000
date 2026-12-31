// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Open-map tile cache location and per-viewport credit placement.

use std::path::PathBuf;

use sim_glass::{Rect, UnitFrame};
use sim_glass_maps::{Corner, CreditPlace};

/// Default disk limit for cached public open map tiles (512 MiB).
pub(super) const TILE_CACHE_LIMIT_BYTES: u64 = 512 * 1024 * 1024;
/// Upper-right sky rectangle for full-screen synthetic vision credit placement, logical pixels.
/// Below `facility`/`flight_id` (`y <= 80.5`) and sized for the wrapped two-line credit plate
/// (`~154x38 px`) right-aligned above the vertical speed scale (`y >= 132.5`).
const SVT_CREDIT_RECT: Rect = Rect::new(820.0, 84.0, 200.0, 56.0);
/// Environment variable overriding the default open tile cache folder.
const CACHE_ENV: &str = "SIMULATE_TILE_CACHE_DIR";

/// Intersects `preferred` with `bounds`, returning an empty rectangle if disjoint.
pub(super) fn clamp_to_rect(preferred: Rect, bounds: Rect) -> Rect {
    let x = preferred.x.max(bounds.x);
    let y = preferred.y.max(bounds.y);
    let right = preferred.right().min(bounds.right());
    let bottom = preferred.bottom().min(bounds.bottom());
    Rect::new(x, y, (right - x).max(0.0), (bottom - y).max(0.0))
}

/// Resolves the open tile cache directory: `$SIMULATE_TILE_CACHE_DIR`, then OS cache directory.
#[must_use]
pub(super) fn tile_cache_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os(CACHE_ENV).filter(|val| !val.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    os_tile_cache_dir()
}

#[cfg(target_os = "macos")]
fn os_tile_cache_dir() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").filter(|val| !val.is_empty())?;
    Some(PathBuf::from(home).join("Library/Caches/Simulate/tiles"))
}

#[cfg(target_os = "windows")]
fn os_tile_cache_dir() -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA").filter(|val| !val.is_empty())?;
    Some(PathBuf::from(local).join("Simulate").join("tiles"))
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn os_tile_cache_dir() -> Option<PathBuf> {
    if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME").filter(|val| !val.is_empty()) {
        return Some(PathBuf::from(xdg).join("simulate/tiles"));
    }
    let home = std::env::var_os("HOME").filter(|val| !val.is_empty())?;
    Some(PathBuf::from(home).join(".cache/simulate/tiles"))
}

/// Computes credit placement entries for each requested map in `frame`, staying inside `view.rect`
/// and clear of softkeys and range labels.
pub(super) fn credit_places(frame: &UnitFrame) -> Vec<CreditPlace<'_>> {
    frame
        .maps()
        .map(|view| {
            let (seen, corner) = match view.id.as_str() {
                "pages" => (view.rect, Corner::LowerLeft),
                "flight" => (view.rect, Corner::LowerRight),
                "svt" => (
                    clamp_to_rect(SVT_CREDIT_RECT, view.rect),
                    Corner::UpperRight,
                ),
                _ => (view.rect, Corner::LowerLeft),
            };
            CreditPlace {
                id: &view.id,
                seen,
                corner,
            }
        })
        .collect()
}
