// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The moving map: where a place of the earth falls on the screen, and what stands there.
//!
//! The ground is not drawn here. The frame asks for it with the same projection, and whoever shows the frame draws
//! it beneath, or leaves the screen dark: requirement MAP-115.
//!
//! Places and sizes of the pages are derived: measured in 02177-03b#fig-5-83, in which a pixel is a unit.
//!
//! Not here yet: the colours of the heights of the ground, any ground in the card of the compass, and the taxiways of an
//! airport.

mod aircraft;
mod airspaces;
mod extensions;
mod frame;
pub(crate) mod hold;
mod line;
mod marks;
pub(crate) mod mini;
mod pointer;
mod route;
mod subject;
mod terrain;
mod traffic;
mod vectors;
mod view;
mod way_down;
mod weather;

use avionics_base::earth::LatLon;
use avionics_weather::Weather;
use sim_glass::{
    Canvas, CanvasBuffers, FaceId, LayerId, MapContent, MapDetail, MapProjection, MapView, Point,
    Rect, Text, TopDownView, pt,
};
use sim1000_avionics::map::{Detail, Layers, Map, Orientation, Room, Route, Subject};

use self::frame::Stands;
use self::marks::Thing;
use self::view::{Disc, View};
use crate::FaceError;
use crate::colours::{AMBER, CARD};
use crate::screen::instrument;

pub(crate) use aircraft::corners as aircraft;
pub(crate) use frame::written;

/// What stands on a map without a place.
const NOWHERE: Text = Text::new(FaceId::Bold, 14.0, AMBER);
const LOST: &str = "NO GPS POSITION";
const OFF_MAPS: &str = "NO MAP NEAR THE POLES";

/// So many bytes the things of one scene take together at most. It is three quarters of what a scene can have, and then
/// they are no more commands than it can have either.
const SCENE: usize = 48 * 1024;

/// Where a map lies on the screen, and where the things on it stand.
///
/// The places on the flight display are derived: measured in 02177-03b#fig-5-1 and 02177-03b#fig-5-2, in reversion in
/// 02177-03b#fig-3-18.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Field {
    /// The name of its ground, the same in every frame.
    id: &'static str,
    /// Its edges, or the rectangle round them.
    pub(crate) window: Rect,
    /// The middle of the ring, and its radius, which is the range.
    ring: (Point, f32),
    /// Where the box with the range is, how high it is, and how large its letters are beside those of a page.
    range: Stands,
    box_high: f32,
    letters: f32,
    /// The arrow to the north from its upper left corner, and its size.
    north: [f32; 3],
    /// The box that tells of the place at which the crew points, in the same way.
    tells: [f32; 3],
    /// Where what is missing on it is said, the lowest line.
    notes: Point,
    /// The card of the compass, if it is that.
    disc: Option<Disc>,
}

impl Field {
    /// The page that is all map.
    pub(crate) const WHOLE: Self = Self {
        id: "pages",
        range: Stands::About(pt(458.0, 269.0)),
        notes: pt(588.0, 722.0),
        window: Rect::new(152.0, 56.0, 872.0, 682.0),
        ring: (pt(587.0, 393.0), 174.0),
        box_high: 22.0,
        letters: 1.0,
        north: [25.0, 44.0, 1.0],
        tells: [62.0, 2.5, 1.0],
        disc: None,
    };
    /// A page with a column of boxes at the right.
    const BESIDE_COLUMN: Self = Self {
        window: Rect::new(152.0, 56.0, 588.0, 682.0),
        ring: (pt(446.0, 393.0), 174.0),
        range: Stands::About(pt(317.0, 269.0)),
        notes: pt(446.0, 722.0),
        ..Self::WHOLE
    };
    /// One with the list of a flight plan there.
    const BESIDE_PLAN: Self = Self {
        window: Rect::new(152.0, 56.0, 438.0, 682.0),
        ring: (pt(373.0, 393.0), 174.0),
        range: Stands::About(pt(244.0, 269.0)),
        notes: pt(371.0, 722.0),
        ..Self::WHOLE
    };
    /// The lower left corner of the flight display.
    const INSET: Self = Self {
        id: "flight",
        window: Rect::new(0.0, 483.75, 241.0, 227.25),
        ring: (pt(120.0, 596.75), 91.0),
        range: Stands::From(pt(3.75, 518.25)),
        box_high: 21.5,
        letters: 1.0,
        north: [20.5, 69.25, 0.7],
        // Beside that with the range.
        tells: [44.0, 1.5, 0.8],
        notes: pt(120.5, 700.0),
        disc: None,
    };
    /// Its lower right corner, where also its windows are.
    const INSET_AT_RIGHT: Self = Self {
        window: Rect::new(717.0, 490.0, 306.0, 221.0),
        ring: (pt(870.0, 601.0), 91.0),
        range: Stands::From(pt(720.75, 524.5)),
        // The time that runs is written below.
        notes: pt(870.0, 685.0),
        ..Self::INSET
    };
    /// The card of its compass. The aircraft is a little below the middle of that, and the range is as far from it as
    /// the rim is from the middle.
    const COMPASS: Self = Self {
        window: Rect::new(285.5, 466.0, 349.0, 273.0),
        ring: (pt(460.0, 652.5), 174.5),
        range: Stands::About(pt(352.5, 668.0)),
        box_high: 16.0,
        letters: 0.85,
        notes: pt(460.0, 612.0),
        disc: Some(Disc {
            middle: pt(460.0, 640.5),
            radius: 174.5,
        }),
        ..Self::INSET
    };

    /// That of a map with so much room.
    pub(crate) const fn of(room: Room) -> Self {
        match room {
            Room::Whole => Self::WHOLE,
            Room::BesideColumn => Self::BESIDE_COLUMN,
            Room::BesidePlan => Self::BESIDE_PLAN,
            Room::Inset => Self::INSET,
            Room::InsetAtRight => Self::INSET_AT_RIGHT,
            Room::Compass => Self::COMPASS,
        }
    }

    /// How places fall on this `map`, round the middle of its ring. None while nobody knows where that is, and near the
    /// poles.
    fn projection(&self, map: &Map) -> Option<MapProjection> {
        let LatLon { lat_deg, lon_deg } = map.middle()?;
        let (ring, radius) = self.ring;
        let zoom = MapProjection::zoom_for(lat_deg, map.range.metres(), radius.into());
        Some(MapProjection {
            lat_deg,
            lon_deg,
            zoom,
            up_true_deg: map.up_deg,
            rect: Rect::centred(ring, self.window.w, self.window.h),
        })
    }

    /// How it is drawn. None where it has no projection.
    fn view(&self, map: &Map) -> Option<View> {
        let projection = self.projection(map)?;
        let (window, disc) = (self.window, self.disc);
        Some(View {
            projection,
            window,
            disc,
        })
    }

    /// What is asked of the ground beneath this `map`. The card of the compass has none: a ground is a rectangle, and
    /// there is a sky round the card.
    pub(crate) fn ground(&self, map: &Map) -> Option<MapView> {
        if self.disc.is_some() || map.is_traffic {
            return None;
        }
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
        let topography = !map.is_terrain
            && map.terrain.is_some_and(|terrain| {
                terrain.overlay == sim1000_avionics::terrain::TerrainOverlayMode::Topo
            });
        let detail = MapDetail {
            topography,
            water: true,
            small_water: has_all,
            roads: has_all,
            places: has_all,
            borders: has_all,
            airport_surface: true,
            taxiway_names: true,
            ..MapDetail::default()
        };
        Some(MapView {
            id: self.id.to_owned(),
            rect: self.window,
            content: MapContent::TopDown(TopDownView { projection, detail }),
        })
    }

    /// The scenes of what stands on the `map` over its ground, the lowest first. The symbols, the flight plan and the
    /// altitudes beside it have as many of their own as they need, so that none of them can take the aircraft with it, nor
    /// the others the plan.
    #[cfg(test)]
    pub(crate) fn scenes(
        &self,
        buffers: &mut CanvasBuffers,
        map: &Map,
        layers: &Layers,
    ) -> Result<Vec<Vec<u8>>, FaceError> {
        self.scenes_with_weather(buffers, map, layers, None, false)
    }

    /// Same as [`Self::scenes`], additionally drawing `weather` when supplied.
    pub(crate) fn scenes_with_weather(
        &self,
        buffers: &mut CanvasBuffers,
        map: &Map,
        layers: &Layers,
        weather: Option<&Weather>,
        host_maps: bool,
    ) -> Result<Vec<Vec<u8>>, FaceError> {
        let (view, disc) = (self.view(map), self.disc);
        // The card turns with the heading. While nobody knows that, nothing on it could be in its place.
        let is_turned = disc.is_none() || map.orientation == Orientation::Heading;
        let lies = view.as_ref().filter(|_| is_turned);
        let route = match map.subject {
            Subject::Preview(_) => &layers.preview.route,
            _ => &layers.route,
        };
        let marks = match map.room {
            Room::Whole | Room::BesideColumn | Room::BesidePlan => &layers.marks,
            Room::Inset | Room::InsetAtRight | Room::Compass => &layers.on_flight,
        };
        let mut scenes = vec![instrument(buffers, self.window, |canvas| {
            self.under(canvas, map, lies.is_some());
            Ok(())
        })?];
        let mut lacks = frame::Lacks::of(marks, route);
        let air = match map.room {
            Room::Whole | Room::BesideColumn | Room::BesidePlan => &layers.airspaces,
            Room::Inset | Room::InsetAtRight | Room::Compass => &layers.airspaces_on_flight,
        };
        if sim1000_avionics::map::shows_airspaces(map.detail) {
            lacks.has_failed |= air.has_failed();
        }
        if map.has_extensions {
            lacks.is_cut |= layers.extensions.is_cut();
            lacks.has_failed |= layers.extensions.has_failed();
        }
        if let Some(view) = lies
            && !map.is_traffic
        {
            self.pack_layers(
                buffers,
                (view, map),
                (marks, route, layers),
                (weather, host_maps),
                (&mut lacks, &mut scenes),
            )?;
        }
        scenes.push(instrument(buffers, self.window, |canvas| {
            canvas.layer(LayerId::Guidance);
            match &view {
                Some(view) => canvas.clipped(self.window, |canvas| {
                    if is_turned && !map.is_traffic {
                        self.lay(canvas, view, map, (route, lacks));
                        vectors::time(canvas, view, &map.vectors);
                        vectors::wind(canvas, view, map);
                    }
                    self.draw_foreground(canvas, view, map, layers, weather, is_turned);
                }),
                None => self.draw_no_position(canvas, map, layers, weather),
            }
            let tells_up = disc.is_none() && map.tells_directions();
            if let Some(view) = view.as_ref().filter(|_| tells_up) {
                let up = map.pointer.is_none().then_some(map.orientation);
                frame::orientation(canvas, self.north, view, up);
            }
            if let Some(view) = &view {
                canvas.clipped(self.window, |canvas| pointer::draw(canvas, self, view, map));
            }
            if matches!(map.room, Room::Inset | Room::InsetAtRight) {
                frame::edge(canvas, self.window);
            }
            Ok(())
        })?);
        Ok(scenes)
    }

    /// Draws missing-position notice and hazard page status panels when no map view exists.
    fn draw_no_position(
        &self,
        canvas: &mut Canvas<'_>,
        map: &Map,
        layers: &Layers,
        weather: Option<&Weather>,
    ) {
        let words = if map.is_off_maps() { OFF_MAPS } else { LOST };
        canvas.text(self.ring.0, NOWHERE, words);
        traffic::draw_status(canvas, self, map, layers.traffic.tracks.len());
        terrain::draw_status(canvas, self, map, &layers.terrain);
        if map.weather.is_weather_page {
            weather::draw_legend(canvas, self.window, map, weather);
            weather::draw_page_notice(canvas, self, map, weather);
        }
    }

    /// Packs weather, symbol, route, callout, and vector layers for a turned non-traffic map.
    fn pack_layers(
        &self,
        buffers: &mut CanvasBuffers,
        (view, map): (&View, &Map),
        (marks, route, layers): (&sim1000_avionics::map::Marks, &Route, &Layers),
        (weather, host_maps): (Option<&Weather>, bool),
        (lacks, scenes): (&mut frame::Lacks, &mut Vec<Vec<u8>>),
    ) -> Result<(), FaceError> {
        if terrain::should_draw_grid(map, &layers.terrain, host_maps) {
            scenes.push(self.weather_scene(buffers, |c| {
                terrain::draw_grid(c, view, map, &layers.terrain, host_maps);
            })?);
        }
        if let Some(wx) = weather {
            scenes.push(self.weather_scene(buffers, |c| weather::draw_under(c, view, map, wx))?);
        }
        let air = match map.room {
            Room::Whole | Room::BesideColumn | Room::BesidePlan => &layers.airspaces,
            Room::Inset | Room::InsetAtRight | Room::Compass => &layers.airspaces_on_flight,
        };
        if sim1000_avionics::map::shows_airspaces(map.detail) && !air.is_empty() {
            scenes.push(self.weather_scene(buffers, |c| airspaces::draw(c, view, map, air))?);
        }
        let (mut things, mut callouts, mut kept) = (Vec::new(), Vec::new(), Vec::new());
        // Nothing is drawn yet: only a canvas knows how wide words are.
        buffers.scene(|canvas| {
            kept = frame::kept_clear(canvas, self, map);
            kept.extend(weather::legend_rect(self.window, map));
            let mut words = way_down::words(canvas, view, route);
            let over = way_down::callouts(canvas, (view, map), route, &words);
            words.extend(over.iter().map(|its| its.field));
            callouts = over.into_iter().map(Thing::Callout).collect();
            things = marks::things(canvas, (view, map), marks, (route, words));
            if map.has_extensions {
                things.splice(0..0, extensions::things(view, &layers.extensions));
            }
        })?;
        lacks.is_cut |= !self.pack(buffers, (view, map), &things, &kept, scenes);
        let plan = route::things(view, route, map);
        lacks.is_plan_cut |= !self.pack(buffers, (view, map), &plan, &kept, scenes);
        lacks.is_cut |= !self.pack(buffers, (view, map), &callouts, &kept, scenes);
        if let Some(wx) = weather {
            scenes.push(self.weather_scene(buffers, |c| weather::draw_symbols(c, view, map, wx))?);
        }
        let ahead = vectors::things(view, &map.vectors);
        lacks.is_cut |= !self.pack(buffers, (view, map), &ahead, &kept, scenes);
        Ok(())
    }

    /// Draws the range box, ownship, hazards, and weather legend above the map symbols.
    fn draw_foreground(
        &self,
        canvas: &mut Canvas<'_>,
        view: &View,
        map: &Map,
        layers: &Layers,
        weather: Option<&Weather>,
        is_turned: bool,
    ) {
        frame::range(canvas, self, map.range, map.is_auto);
        aircraft::draw(canvas, self.ring.0, view, map);
        if is_turned {
            terrain::draw_impact(canvas, view, map);
            traffic::draw_tracks(canvas, self, view, map, &layers.traffic);
        }
        traffic::draw_status(canvas, self, map, layers.traffic.tracks.len());
        terrain::draw_status(canvas, self, map, &layers.terrain);
        if !map.is_traffic {
            weather::draw_legend(canvas, self.window, map, weather);
            weather::draw_page_notice(canvas, self, map, weather);
        }
    }

    /// Draws one clipped guidance scene for data-link weather layers.
    fn weather_scene(
        &self,
        buffers: &mut CanvasBuffers,
        draw: impl FnOnce(&mut Canvas<'_>),
    ) -> Result<Vec<u8>, FaceError> {
        instrument(buffers, self.window, |canvas| {
            canvas.layer(LayerId::Guidance);
            canvas.clipped(self.window, draw);
            Ok(())
        })
    }

    /// Draws what lies beneath everything: the card, and on another map the ring if it `has_ring`.
    fn under(&self, canvas: &mut Canvas<'_>, map: &Map, has_ring: bool) {
        canvas.layer(LayerId::Guidance);
        if let Some(Disc { middle, radius }) = self.disc {
            canvas.disc(middle, radius, CARD);
        } else if has_ring {
            let (middle, radius) = self.ring;
            frame::ring(canvas, middle, radius);
            if map.is_traffic {
                traffic::draw_rings(canvas, self);
            } else if map.is_terrain {
                terrain::draw_rings(canvas, self);
            } else if map.weather.is_weather_page {
                weather::draw_rings(canvas, self);
            }
        }
    }

    /// Puts these things into as many scenes as they need. False: not all of them are there.
    fn pack(
        &self,
        buffers: &mut CanvasBuffers,
        (view, map): (&View, &Map),
        things: &[Thing<'_>],
        kept: &[Rect],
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
                    now.iter()
                        .for_each(|thing| thing.draw(canvas, view, map, kept));
                });
            });
            has_all &= scene.is_ok();
            scenes.extend(scene);
            rest = later;
        }
        has_all
    }

    /// Draws where the way down begins and ends and what the map is about, and says what is missing.
    fn lay(
        &self,
        canvas: &mut Canvas<'_>,
        view: &View,
        map: &Map,
        (route, lacks): (&Route, frame::Lacks),
    ) {
        way_down::draw(canvas, view, route);
        frame::notes(canvas, self, map, lacks);
        subject::draw(canvas, self.ring.0, view, map);
    }
}

#[cfg(test)]
mod tests;
