// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The moving map: where a place of the earth falls on the screen, and what stands there.
//!
//! The ground is not drawn here. The frame asks for it with the same projection, and whoever shows the frame draws
//! it beneath, or leaves the screen dark: requirement MAP-115.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-83, in which a pixel is a unit.
//!
//! Not here yet: the colours of the heights of the ground, airspaces, and the taxiways and prolonged runways of an
//! airport.

mod aircraft;
mod frame;
mod line;
mod marks;
mod route;
mod subject;
mod view;

use avionics_base::earth::LatLon;
use sim_glass::{
    CanvasBuffers, FaceId, LayerId, MapContent, MapDetail, MapProjection, MapView, Point, Rect,
    Text, TopDownView, pt,
};
use sim1000_avionics::map::{Detail, Layers, Map, Room, Subject};

use self::marks::Thing;
use self::view::View;
use crate::FaceError;
use crate::colours::AMBER;
use crate::screen::instrument;

pub(crate) use aircraft::corners as aircraft;
pub(crate) use frame::written;

/// The radius of the ring round the aircraft, which is the range.
const RADIUS: f32 = 174.0;
/// What stands on a map without a place.
const NOWHERE: Text = Text::new(FaceId::Bold, 14.0, AMBER);
const LOST: &str = "NO GPS POSITION";
const OFF_MAPS: &str = "NO MAP NEAR THE POLES";

/// So many bytes the things of one scene take together at most. It is three quarters of what a scene can have, and then
/// they are no more commands than it can have either.
const SCENE: usize = 48 * 1024;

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
    /// A page with a column of boxes at the right.
    const BESIDE_COLUMN: Self = Self {
        window: Rect::new(152.0, 56.0, 588.0, 682.0),
        ring: pt(446.0, 393.0),
        ..Self::WHOLE
    };
    /// One with the list of a flight plan there.
    const BESIDE_PLAN: Self = Self {
        window: Rect::new(152.0, 56.0, 438.0, 682.0),
        ring: pt(373.0, 393.0),
        ..Self::WHOLE
    };

    /// That of a map with so much room.
    pub(crate) const fn of(room: Room) -> Self {
        match room {
            Room::Whole => Self::WHOLE,
            Room::BesideColumn => Self::BESIDE_COLUMN,
            Room::BesidePlan => Self::BESIDE_PLAN,
        }
    }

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

    /// The scenes of what stands on the `map` over its ground, the lowest first. The symbols and the flight plan have as
    /// many of their own as they need, so that none of them can take the aircraft with it, nor the symbols the plan.
    pub(crate) fn scenes(
        &self,
        buffers: &mut CanvasBuffers,
        map: &Map,
        layers: &Layers,
    ) -> Result<Vec<Vec<u8>>, FaceError> {
        let view = self.view(map);
        let route = match map.subject {
            Subject::Preview(_) => &layers.preview.route,
            _ => &layers.route,
        };
        let marks = &layers.marks;
        let mut scenes = Vec::new();
        let mut lacks = frame::Lacks::of(marks, route);
        if let Some(view) = &view {
            scenes.push(instrument(buffers, self.window, |canvas| {
                canvas.layer(LayerId::Guidance);
                frame::ring(canvas, self.ring);
                Ok(())
            })?);
            let mut things = Vec::new();
            // Nothing is drawn yet: only a canvas knows how wide words are.
            buffers.scene(|canvas| things = marks::things(canvas, view, map, (marks, route)))?;
            lacks.is_cut |= !self.pack(buffers, (view, map), &things, &mut scenes);
            let plan = route::things(view, route, map.subject.mark());
            lacks.is_plan_cut |= !self.pack(buffers, (view, map), &plan, &mut scenes);
        }
        scenes.push(instrument(buffers, self.window, |canvas| {
            canvas.layer(LayerId::Guidance);
            let Some(view) = &view else {
                let words = if map.is_off_maps() { OFF_MAPS } else { LOST };
                canvas.text(self.ring, NOWHERE, words);
                return Ok(());
            };
            canvas.clipped(self.window, |canvas| {
                frame::notes(canvas, self.window, map, lacks);
                subject::draw(canvas, self.ring, view, map);
                frame::range(canvas, self.ring, map.range);
                aircraft::draw(canvas, self.ring, view, map);
            });
            frame::orientation(canvas, view, map.orientation);
            Ok(())
        })?);
        Ok(scenes)
    }

    /// Puts these things into as many scenes as they need. False: not all of them are there.
    fn pack(
        &self,
        buffers: &mut CanvasBuffers,
        (view, map): (&View, &Map),
        things: &[Thing<'_>],
        scenes: &mut Vec<Vec<u8>>,
    ) -> bool {
        let mut rest = things;
        let mut has_all = true;
        while !rest.is_empty() {
            let mut room = SCENE;
            let fits = |thing: &&Thing<'_>| {
                let left = room.checked_sub(thing.bytes());
                room = left.unwrap_or(0);
                left.is_some()
            };
            // One that needs more than a scene has room for is tried by itself.
            let many = rest.iter().take_while(fits).count().max(1);
            let (now, later) = rest.split_at(many);
            let scene = buffers.scene(|canvas| {
                canvas.layer(LayerId::Guidance);
                canvas.clipped(self.window, |canvas| {
                    now.iter().for_each(|thing| thing.draw(canvas, view, map));
                });
            });
            has_all &= scene.is_ok();
            scenes.extend(scene);
            rest = later;
        }
        has_all
    }
}

#[cfg(test)]
mod tests;
