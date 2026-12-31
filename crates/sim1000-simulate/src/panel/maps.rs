// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Host map engine lifecycle for [`Panel`](super::Panel) using `web-time` for `wasm32`.

use sim_avionics_panel::{PanelFrame, ScreenPlace};
use sim_glass_maps::{GlassMaps, MapSources};
use sim_glass_screen::Offer;
use sim_glass_view::MapPicture;
use tracing::{error, warn};
use web_time::Instant;

/// Optional [`GlassMaps`] instance owned by [`Panel`](super::Panel).
pub(super) struct PanelMapsState {
    maps: Option<GlassMaps>,
    failed: bool,
    clock: Instant,
}

impl Default for PanelMapsState {
    fn default() -> Self {
        Self::new()
    }
}

impl PanelMapsState {
    /// Creates an uninitialized map state ready to attach from [`PanelFrame::maps`].
    pub(super) fn new() -> Self {
        Self {
            maps: None,
            failed: false,
            clock: Instant::now(),
        }
    }

    /// Releases the attached map engine so the next frame builds a fresh one.
    pub(super) fn drop_maps(&mut self) {
        self.maps = None;
        self.failed = false;
    }

    /// Whether a host map engine is currently attached and ready.
    pub(super) const fn is_ready(&self) -> bool {
        self.maps.is_some()
    }

    /// Whether the map engine currently shows terrain from `(lat_deg, lon_deg)`.
    pub(super) fn shows_ground_from(&self, lat_deg: f64, lon_deg: f64) -> bool {
        self.maps
            .as_ref()
            .is_some_and(|maps| maps.shows_ground_from(lat_deg, lon_deg))
    }

    /// Ensures [`GlassMaps`] is initialized when `frame` supplies a map runtime.
    pub(super) fn prepare(&mut self, frame: &PanelFrame<'_>) {
        if self.maps.is_some() || self.failed {
            return;
        }
        let Some(pm) = frame.maps() else {
            return;
        };
        let sources = pm
            .offline_dem_zoom
            .map_or_else(MapSources::real_world, MapSources::catalog);
        match GlassMaps::new(pm.runtime, sources) {
            Ok(maps) => self.maps = Some(maps),
            Err(error) => {
                self.failed = true;
                error!(%error, "the map engine could not start for Sim1000");
            }
        }
    }

    /// Draws requested maps for `offers` and returns the resident map textures.
    pub(super) fn draw_offers(
        &mut self,
        places: &[ScreenPlace],
        offers: &[(&str, &Option<Offer>)],
    ) -> Vec<MapPicture<'_>> {
        let Some(maps) = self.maps.as_mut() else {
            return Vec::new();
        };
        let now = self.clock.elapsed();
        for &(name, offer) in offers {
            let Some(offer) = offer else {
                continue;
            };
            let scale = scale_for(places, name, offer.frame.size);
            if let Err(error) = maps.draw(now, &offer.frame, scale) {
                warn!(screen = name, %error, "a map frame could not be drawn");
            }
        }
        maps.pictures()
    }
}

/// Physical-to-logical scale factor for screen `name`, falling back to `1.0`.
fn scale_for(places: &[ScreenPlace], name: &str, frame_size: [u32; 2]) -> f64 {
    let [width, _] = frame_size;
    if width == 0 {
        return 1.0;
    }
    let Some(place) = places.iter().find(|place| place.name == name) else {
        return 1.0;
    };
    let scale = f64::from(place.size_px[0]) / f64::from(width);
    if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    }
}
