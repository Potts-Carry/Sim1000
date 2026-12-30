// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The moving map: where a place of the earth falls on the screen, and what stands there.
//!
//! The ground is not drawn here. The frame asks for it with the same projection, and whoever shows the frame draws
//! it beneath, or leaves the screen dark: requirement MAP-115.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-83, in which a pixel is a unit.
//!
//! Not here yet: the colours of the heights of the ground, and what the database has.

mod aircraft;
mod frame;
mod line;
mod route;
mod view;

use avionics_base::earth::LatLon;
use sim_glass::{
    Canvas, FaceId, LayerId, MapContent, MapDetail, MapProjection, MapView, Point, Rect, Text,
    TopDownView, pt,
};
use sim1000_avionics::map::{Detail, Layers, Map};

use self::view::View;
use crate::colours::AMBER;

pub(crate) use aircraft::corners as aircraft;
pub(crate) use frame::written;

/// The radius of the ring round the aircraft, which is the range.
const RADIUS: f32 = 174.0;
/// What stands on a map without a place.
const NOWHERE: Text = Text::new(FaceId::Bold, 14.0, AMBER);
const LOST: &str = "NO GPS POSITION";
const OFF_MAPS: &str = "NO MAP NEAR THE POLES";

/// Where a map lies on the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Field {
    /// The name of its ground, the same in every frame.
    id: &'static str,
    /// Its edges.
    pub(crate) window: Rect,
    /// The middle of the ring.
    ring: Point,
}

impl Field {
    /// The page that is all map.
    pub(crate) const WHOLE: Self = Self {
        id: "pages",
        window: Rect::new(152.0, 56.0, 872.0, 682.0),
        ring: pt(587.0, 393.0),
    };

    /// How places fall on this `map`, round the middle of its ring. None while nobody knows where that is, and near the
    /// poles.
    fn projection(&self, map: &Map) -> Option<MapProjection> {
        let LatLon { lat_deg, lon_deg } = map.middle()?;
        let zoom = MapProjection::zoom_for(lat_deg, map.range.metres(), RADIUS.into());
        Some(MapProjection {
            lat_deg,
            lon_deg,
            zoom,
            up_true_deg: map.up_deg,
            rect: Rect::centred(self.ring, self.window.w, self.window.h),
        })
    }

    /// How it is drawn. None where it has no projection.
    fn view(&self, map: &Map) -> Option<View> {
        let projection = self.projection(map)?;
        let window = self.window;
        Some(View { projection, window })
    }

    /// What is asked of the ground beneath this `map`.
    pub(crate) fn ground(&self, map: &Map) -> Option<MapView> {
        let from_ring = self.projection(map)?;
        // The ground has to be told what lies in the middle of its window, which is not that of the ring.
        let [lat_deg, lon_deg] = from_ring.unproject(self.window.centre());
        let projection = MapProjection {
            lat_deg,
            lon_deg,
            rect: self.window,
            ..from_ring
        };
        let has_all = map.detail == Detail::All;
        let detail = MapDetail {
            topography: false,
            roads: has_all,
            places: has_all,
            borders: has_all,
            ..MapDetail::default()
        };
        Some(MapView {
            id: self.id.to_owned(),
            rect: self.window,
            content: MapContent::TopDown(TopDownView { projection, detail }),
        })
    }

    /// Draws what stands on the `map` over its ground.
    pub(crate) fn draw(&self, canvas: &mut Canvas<'_>, map: &Map, layers: &Layers) {
        canvas.layer(LayerId::Guidance);
        let Some(view) = self.view(map) else {
            let words = if map.is_off_maps() { OFF_MAPS } else { LOST };
            canvas.text(self.ring, NOWHERE, words);
            return;
        };
        canvas.clipped(self.window, |canvas| {
            frame::ring(canvas, self.ring);
            route::draw(canvas, &view, &layers.route);
            frame::range(canvas, self.ring, map.range);
            aircraft::draw(canvas, self.ring, &view, map);
        });
        frame::orientation(canvas, &view, map.orientation);
    }
}

#[cfg(test)]
mod tests;
