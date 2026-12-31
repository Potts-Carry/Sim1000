// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The flight display. In reversion the engine strip stands at its left, and what is there otherwise beside it.

mod airspeed;
mod alerts;
mod altitude;
mod attitude;
mod autopilot;
mod backlight_menu;
mod bug;
mod compass;
mod corner;
mod crew_alerts;
mod direct_to;
mod dme_tuning;
mod facility;
mod flight_id;
pub(crate) mod flight_plan;
mod hold_window;
mod loading_window;
mod menu;
mod missing;
mod navigation_status;
mod nearest_airports;
mod plan_window;
mod procedures;
mod references;
mod speeds;
mod svt;
mod tape;
mod target_altitude;
mod temperatures;
mod time_of_day;
mod timer;
mod transponder;
mod vertical_speed;
mod wind_box;

use avionics_weather::Weather;
use sim_glass::{
    Canvas, CanvasBuffers, Faces, LayerId, MapView, Point, Rect, Sheet, UnitFrame, pt,
};
use sim1000_avionics::flight_display::{FlightDisplay, Window};
use sim1000_avionics::map::{Layers, Map, Room};
use sim1000_avionics::scales::{Scale, scales};
use sim1000_avionics::terrain::TerrainGrid;

pub(crate) use self::compass::across;
pub(crate) use self::navigation_status::distance;
pub(crate) use self::temperatures::above_standard;
use crate::colours::BLACK;
use crate::multi_function_display::engine_strip;
use crate::screen::{edges, frame, ground, instrument, sheet};
use crate::{FaceError, map};

/// Where the nose points: the horizon passes here in level flight. The pointers of the tapes stand as
/// high. Derived: measured in 02177-03b#fig-5-83, to about half a unit.
const NOSE: Point = pt(460.0, 285.0);

/// The map in the compass is this one of the scenes: it lies right below the compass.
const CARD: usize = 5;

/// The marks of every scale.
type Scales = glass_instruments::Scales<Scale>;

/// Draws the flight display. What it holds is the memory it draws in and the marks of the scales; what
/// it draws comes from the state alone.
#[derive(Debug, Clone)]
pub struct FlightFace {
    buffers: CanvasBuffers,
    scales: Scales,
    host_terrain: bool,
    host_maps: bool,
}

impl FlightFace {
    /// A face that is ready to draw. It fails when the letters or the scales in the build cannot be read.
    pub fn new() -> Result<Self, FaceError> {
        Ok(Self {
            buffers: CanvasBuffers::new(Faces::load()?),
            scales: scales()?.collect::<Result<_, _>>()?,
            host_terrain: false,
            host_maps: false,
        })
    }

    /// Tells the face whether the host renders conformal 3D terrain behind synthetic vision.
    pub fn set_host_terrain(&mut self, ready: bool) {
        self.host_terrain = ready;
    }

    /// Tells the face whether the host renders smooth topographic map tiles underneath maps.
    pub fn set_host_maps(&mut self, ready: bool) {
        self.host_maps = ready;
    }

    /// The picture of `shown`, in units of the original screen, with what these `layers` hold on its map. How many
    /// pixels a unit has is the host's choice.
    ///
    /// Each instrument has a scene of its own. One that cannot be drawn is crossed out, and the others
    /// are there. There is an error only when not even the cross can be drawn.
    pub fn frame(
        &mut self,
        shown: &FlightDisplay,
        layers: &Layers,
    ) -> Result<UnitFrame, FaceError> {
        self.frame_with_weather(shown, layers, None)
    }

    /// The picture of `shown` with optional FIS-B data-link `weather` overlays on its map.
    pub fn frame_with_weather(
        &mut self,
        shown: &FlightDisplay,
        layers: &Layers,
        weather: Option<&Weather>,
    ) -> Result<UnitFrame, FaceError> {
        let svt_map = svt::ground(shown);
        let is_steep = match (
            shown.attitude.pitch.valid().map(|p| p.0 as f32),
            shown.attitude.bank.valid().map(|b| b.0 as f32),
        ) {
            (Some(pitch), Some(bank)) => attitude::steep_held(
                attitude::down(pitch).clamp(-800.0, 800.0),
                -bank.to_radians(),
            )
            .is_some(),
            _ => false,
        };
        let show_host_svt = self.host_terrain && svt_map.is_some() && !is_steep;
        let bg_map = svt_map.as_ref().filter(|_| show_host_svt);
        let mut scenes = self.instruments(shown, &layers.terrain, bg_map, show_host_svt)?;
        for (field, draw) in small(shown) {
            scenes.push(instrument(&mut self.buffers, field, |canvas| {
                draw(canvas, shown);
                Ok(())
            })?);
        }
        if let Some(strip) = &shown.engine {
            let field = engine_strip::FIELD;
            let draw = |canvas: &mut Canvas<'_>| engine_strip::draw(canvas, strip);
            scenes.push(instrument(&mut self.buffers, field, draw)?);
        }
        let mut over = Sheet::default();
        match &shown.over_ground.map {
            Some(map) if map.room == Room::Compass => {
                let its = map::Field::of(map.room).scenes_with_weather(
                    &mut self.buffers,
                    map,
                    layers,
                    weather,
                    self.host_maps,
                )?;
                scenes.splice(CARD..CARD, its);
            }
            // The window that is open fills this corner, and words of a map could be read through it.
            Some(map) if map.room == Room::InsetAtRight && shown.window.is_some() => {}
            Some(map) => {
                let window = map::Field::of(map.room).window;
                // It is dark where nobody draws the ground, and not the sky.
                scenes.push(self.buffers.scene(|canvas| {
                    canvas.layer(LayerId::Background);
                    canvas.fill(window, BLACK);
                })?);
                over = self.inset(shown, map, layers, weather)?;
            }
            None => {}
        }
        let mut frame = frame(svt_map, scenes, shown.settings.intensity);
        let [_, upper] = &mut frame.sheets;
        *upper = over;
        Ok(frame)
    }

    /// The `map` in its corner, over the instruments, as its ground covers what is beneath. At the right the time
    /// that runs there lies over it.
    fn inset(
        &mut self,
        shown: &FlightDisplay,
        map: &Map,
        layers: &Layers,
        weather: Option<&Weather>,
    ) -> Result<Sheet, FaceError> {
        let field = map::Field::of(map.room);
        let mut scenes =
            field.scenes_with_weather(&mut self.buffers, map, layers, weather, self.host_maps)?;
        if map.room == Room::InsetAtRight {
            scenes.push(instrument(&mut self.buffers, corner::FIELD, |canvas| {
                lower_right(canvas, shown);
                Ok(())
            })?);
        }
        Ok(sheet(field.ground(map), scenes))
    }

    /// The scenes of the instruments and of the edges, the lowest first.
    fn instruments(
        &mut self,
        shown: &FlightDisplay,
        terrain: &TerrainGrid,
        bg_map: Option<&MapView>,
        host_svt: bool,
    ) -> Result<Vec<Vec<u8>>, FaceError> {
        let scales = &self.scales;
        let ground = ground(&mut self.buffers, bg_map)?;
        let attitude = instrument(&mut self.buffers, attitude::FIELD, |canvas| {
            let notice = shown.attitude_notice;
            attitude::draw_with_svt(
                canvas,
                scales,
                &shown.attitude,
                notice,
                shown.autopilot.bars,
                Some((&shown.over_ground.svt, terrain, host_svt)),
            )
        })?;
        let airspeed = instrument(&mut self.buffers, airspeed::FIELD, |canvas| {
            airspeed::draw(canvas, scales, shown)
        })?;
        let speeds = instrument(&mut self.buffers, speeds::field(shown), |canvas| {
            speeds::draw(canvas, shown);
            Ok(())
        })?;
        let altitude = instrument(&mut self.buffers, altitude::FIELD, |canvas| {
            altitude::draw(canvas, scales, &altitude::Shown::of(shown))
        })?;
        let unit = shown.height_unit;
        let field = vertical_speed::field(unit);
        let vertical_speed = instrument(&mut self.buffers, field, |canvas| {
            let kept = shown.autopilot.vertical_speed();
            let path = shown.navigation.way_down.and_then(|path| path.line);
            let required = path.filter(|_| !shown.is_unusual);
            let required = required.and_then(|line| line.required_fpm);
            let speeds = (shown.vertical_speed, kept);
            vertical_speed::draw(canvas, scales, unit, speeds, required)
        })?;
        let compass = instrument(&mut self.buffers, compass::field(shown), |canvas| {
            compass::draw(canvas, scales, &compass::Shown::of(shown))
        })?;
        let status = instrument(&mut self.buffers, navigation_status::FIELD, |canvas| {
            let north = shown.units.north;
            navigation_status::draw(canvas, &shown.navigation, north, &shown.autopilot);
            Ok(())
        })?;
        let [navigation, talking, softkeys] = edges(
            &mut self.buffers,
            &shown.navigation_radios,
            &shown.com_radios,
            &shown.softkeys,
        )?;
        let transponder = instrument(&mut self.buffers, transponder::FIELD, |canvas| {
            if !shown.is_unusual {
                transponder::draw(canvas, shown.transponder.as_ref());
            }
            Ok(())
        })?;
        Ok(vec![
            ground,
            attitude,
            airspeed,
            altitude,
            vertical_speed,
            compass,
            navigation,
            status,
            talking,
            softkeys,
            speeds,
            transponder,
        ])
    }
}

/// What draws a thing that cannot fail to be drawn.
type Draw = fn(&mut Canvas<'_>, &FlightDisplay);

/// What stands beside the instruments: its field, and what draws it there.
const fn small(shown: &FlightDisplay) -> [(Rect, Draw); 9] {
    [
        (corner::FIELD, lower_right),
        (temperatures::field(shown), temperatures::draw),
        (time_of_day::FIELD, time_of_day::draw),
        (wind_box::FIELD, wind_box::draw),
        (flight_id::FIELD, flight_id::draw),
        (crew_alerts::FIELD, crew_alerts::draw),
        (facility::FIELD, facility::draw),
        (autopilot::status_alert::PLACE, status_alert),
        (target_altitude::FIELD, target_altitude::draw),
    ]
}

/// What is wrong with the autopilot.
fn status_alert(canvas: &mut Canvas<'_>, shown: &FlightDisplay) {
    if let Some(alert) = shown.autopilot.alert {
        autopilot::status_alert::draw(canvas, alert);
    }
}

/// The window of the lower right corner, or what stands there while none is open.
fn lower_right(canvas: &mut Canvas<'_>, shown: &FlightDisplay) {
    match &shown.window {
        Some(Window::Alerts(window)) => alerts::draw(canvas, window, shown.units.north),
        Some(Window::References(window)) => references::draw(canvas, shown, window),
        Some(Window::Plan(plan)) => plan_window::draw(canvas, plan, shown.units),
        Some(Window::Direct(window)) => direct_to::draw(canvas, window, shown.units),
        Some(Window::Hold(window)) => hold_window::draw(canvas, window, shown.units),
        Some(Window::Backlight(menu)) => backlight_menu::draw(canvas, menu),
        Some(Window::Procedures(window)) => procedures::draw(canvas, window),
        Some(Window::Loading(page)) => loading_window::draw(canvas, page),
        Some(Window::Nearest(window)) => nearest_airports::draw(canvas, window, shown.units.north),
        Some(Window::Airport(window)) => {
            nearest_airports::airport(canvas, window, shown.units.position)
        }
        Some(Window::Dme(window)) => dme_tuning::draw(canvas, window),
        None if shown.is_unusual => {}
        None => timer::at_foot(canvas, shown.clocks.timer.time),
    }
}

#[cfg(test)]
mod tests;
