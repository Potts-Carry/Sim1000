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
mod facility;
mod flight_id;
pub(crate) mod flight_plan;
mod loading_window;
mod menu;
mod missing;
mod navigation_status;
mod nearest_airports;
mod plan_window;
mod procedures;
mod references;
mod speeds;
mod tape;
mod target_altitude;
mod temperatures;
mod time_of_day;
mod timer;
mod transponder;
mod vertical_speed;
mod wind_box;

use sim_glass::{Canvas, CanvasBuffers, Faces, Point, Rect, UnitFrame, pt};
use sim1000_avionics::flight_display::{FlightDisplay, Window};
use sim1000_avionics::scales::{Scale, scales};

pub(crate) use self::compass::across;
pub(crate) use self::navigation_status::distance;
pub(crate) use self::temperatures::above_standard;
use crate::FaceError;
use crate::multi_function_display::engine_strip;
use crate::screen::{edges, frame, ground, instrument};

/// Where the nose points: the horizon passes here in level flight. The pointers of the tapes stand as
/// high. Derived: measured in 02177-03b#fig-5-83, to about half a unit.
const NOSE: Point = pt(460.0, 285.0);

/// The marks of every scale.
type Scales = glass_instruments::Scales<Scale>;

/// Draws the flight display. What it holds is the memory it draws in and the marks of the scales; what
/// it draws comes from the state alone.
#[derive(Debug, Clone)]
pub struct FlightFace {
    buffers: CanvasBuffers,
    scales: Scales,
}

impl FlightFace {
    /// A face that is ready to draw. It fails when the letters or the scales in the build cannot be read.
    pub fn new() -> Result<Self, FaceError> {
        Ok(Self {
            buffers: CanvasBuffers::new(Faces::load()?),
            scales: scales()?.collect::<Result<_, _>>()?,
        })
    }

    /// The picture of `shown`, in units of the original screen. How many pixels a unit has is the
    /// host's choice.
    ///
    /// Each instrument has a scene of its own. One that cannot be drawn is crossed out, and the others
    /// are there. There is an error only when not even the cross can be drawn.
    pub fn frame(&mut self, shown: &FlightDisplay) -> Result<UnitFrame, FaceError> {
        let scales = &self.scales;
        let ground = ground(&mut self.buffers, None)?;
        let attitude = instrument(&mut self.buffers, attitude::FIELD, |canvas| {
            let notice = shown.attitude_notice;
            attitude::draw(
                canvas,
                scales,
                &shown.attitude,
                notice,
                shown.autopilot.bars,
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
        let compass = instrument(&mut self.buffers, compass::FIELD, |canvas| {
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
        let mut scenes = vec![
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
        ];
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
        Ok(frame(None, scenes, shown.settings.intensity))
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
        Some(Window::Backlight(menu)) => backlight_menu::draw(canvas, menu),
        Some(Window::Procedures(window)) => procedures::draw(canvas, window),
        Some(Window::Loading(page)) => loading_window::draw(canvas, page),
        Some(Window::Nearest(window)) => nearest_airports::draw(canvas, window, shown.units.north),
        Some(Window::Airport(window)) => {
            nearest_airports::airport(canvas, window, shown.units.position)
        }
        None if shown.is_unusual => {}
        None => timer::at_foot(canvas, shown.clocks.timer.time),
    }
}

#[cfg(test)]
mod tests;
