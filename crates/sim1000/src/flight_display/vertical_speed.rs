// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The scale of the vertical speed, which stands still, and its pointer.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-83, which has the original size, and in
//! #fig-2-8, to about half a unit. What is assumed says so.

use avionics_base::readings::{FeetPerMinute, Reading};
use avionics_scales::scales::Mark;
use glass_instruments::{Outer, plate};
use sim_glass::{Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::flight_display::HeightUnit;
use sim1000_avionics::scales::Scale;

use super::{NOSE, Scales};
use crate::FaceError;
use crate::colours::{LOST, POINTER, RIM, STRIP, WHITE};

mod kept;
mod required;

/// The left edge of the scale, which is the right one of the altimeter.
const LEFT: f32 = 808.5;
/// How far the scale goes up and down.
const REACH: f32 = 152.5;
/// How far up and down its right edge begins. From there it goes in to the zero.
const WAIST: f32 = 28.0;
/// Radius of its round corners.
const ROUND: f32 = 8.0;
/// Where the pointer stands farthest from zero: at the last mark.
const END: f32 = 134.6;
/// Half the height of the pointer, where its figures begin to have room, and its right end.
const HALF: f32 = 10.6;
const SHOULDER: f32 = 827.0;
const RIGHT: f32 = 876.5;
/// The right end of its figures, and how wide they can be before they come to the tip.
const RATE: f32 = 872.7;
const ROOM: f32 = 54.0;
/// The left end of the figures of the scale.
const LABEL: f32 = 833.7;
/// Feet a minute in one meter a second.
const FEET_PER_METER: f64 = 60.0 / 0.3048;

/// How the vertical speed is shown in one unit.
struct Showing {
    scale: Scale,
    /// Width of the scale. Its figures have two places in meters.
    width: f32,
    /// Feet a minute in one of it.
    feet: f64,
    /// By how much a figure of the scale is smaller than its value.
    thousands: f32,
    /// The greatest rate of which the pointer does not say the figures.
    silent: f64,
    /// Assumed: the figures go in steps of this. Those in the originals are multiples of it.
    step: f64,
    /// Places behind the point.
    places: usize,
    /// Assumed: the greatest rate for which the pointer has room.
    most: f64,
}

impl Showing {
    /// A rate in this unit, as the pointer says it. Nothing has no sign.
    fn figures(&self, rate: f64) -> String {
        let shown = (rate / self.step).round() * self.step + 0.0;
        format!("{shown:.*}", self.places)
    }
}

const fn showing(unit: HeightUnit) -> Showing {
    match unit {
        HeightUnit::Feet => Showing {
            scale: Scale::VerticalSpeedFeet,
            width: 46.5,
            feet: 1.0,
            thousands: 1_000.0,
            silent: 100.0,
            step: 50.0,
            places: 0,
            most: 9_950.0,
        },
        HeightUnit::Meters => Showing {
            scale: Scale::VerticalSpeedMeters,
            width: 53.5,
            feet: FEET_PER_METER,
            thousands: 1.0,
            silent: 0.5,
            step: 0.1,
            places: 1,
            most: 99.9,
        },
    }
}

/// The field that is crossed out without a vertical speed: 02177-03b#tab-1-1.
pub(super) const fn field(unit: HeightUnit) -> Rect {
    Rect::new(LEFT, NOSE.y - REACH, showing(unit).width, 2.0 * REACH)
}

/// Draws the vertical speed, or what stands in its place, and the one that the autopilot keeps.
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    scales: &Scales,
    unit: HeightUnit,
    (vertical_speed, kept): (Reading<FeetPerMinute>, Option<f64>),
    required_fpm: Option<f64>,
) -> Result<(), FaceError> {
    canvas.layer(LayerId::Tapes);
    let (field, unit) = (field(unit), showing(unit));
    let kept = kept.map(|rate| rate / unit.feet);
    if let Some(rate) = kept {
        kept::boxed(canvas, &unit.figures(rate));
    }
    let rate = vertical_speed.valid().map(|rate| rate.0 / unit.feet);
    let majors = scales.of(unit.scale, Mark::Major);
    let end = majors.filter_map(|marks| marks.to).fold(0.0, f32::max);
    let height = |value: f32| NOSE.y - value.clamp(-end, end) / end * END;
    let fixed = |canvas: &mut Canvas<'_>, colour: Rgba8| {
        let notch = [(825.5, -10.3), (809.5, 0.0), (825.5, 10.3)];
        canvas.path(&notch.map(|(x, y)| pt(x, NOSE.y + y)), 1.8, colour);
        scales.ticks(unit.scale, [-end, end], |value, mark| {
            // Zero is where the notch is.
            if value != 0.0 {
                let long = if mark == Mark::Major { 824.5 } else { 819.5 };
                let y = height(value);
                canvas.line(pt(810.0, y), pt(long, y), 1.6, colour);
            }
        })
    };
    let Some(rate) = rate.filter(|rate| rate.abs() <= unit.most) else {
        // Its ticks and the notch stay, and no figure does.
        LOST.field(canvas, field);
        fixed(canvas, LOST.over(WHITE))?;
        LOST.cross(canvas, field);
        return Ok(());
    };
    ground(canvas, field);
    fixed(canvas, WHITE)?;
    let style = Text::new(FaceId::Bold, 15.0, WHITE).left();
    for marks in scales.of(unit.scale, Mark::Label) {
        for value in marks.between(-end, end)?.filter(|value| *value != 0.0) {
            let figure = format!("{}", value.abs() / unit.thousands);
            canvas.text(pt(LABEL, height(value)), style, &figure);
        }
    }
    if let Some(there) = kept {
        kept::bug(canvas, height(there as f32));
    }
    pointer(canvas, height(rate as f32));
    if rate.abs() > unit.silent {
        let style = Text::new(FaceId::Bold, 14.7, WHITE).right();
        let at = pt(RATE, height(rate as f32));
        canvas.text_within(at, style, ROOM, &unit.figures(rate));
    }
    if let Some(fpm) = required_fpm {
        required::draw(canvas, height((fpm / unit.feet) as f32));
    }
    Ok(())
}

/// The ground of the scale, in two halves that meet at zero.
fn ground(canvas: &mut Canvas<'_>, field: Rect) {
    for down in [false, true] {
        let top = if down { NOSE.y + WAIST } else { field.y };
        let half = Rect::new(field.x, top, field.w, REACH - WAIST);
        let mut corners = plate(half, Outer::Right, ROUND, [!down, down]);
        // The corner at the altimeter that is nearer to zero goes there.
        let inner = if down { half.y } else { half.bottom() };
        for corner in &mut corners {
            if corner.x == field.x && corner.y == inner {
                corner.y = NOSE.y;
            }
        }
        canvas.polygon(&corners, STRIP);
        canvas.outline(&corners, 1.0, RIM);
    }
}

/// The pointer without its figures, with its tip at the height `y`.
fn pointer(canvas: &mut Canvas<'_>, y: f32) {
    let cut = 2.5;
    let corners = [
        (809.5, 0.0),
        (SHOULDER, -HALF),
        (RIGHT - cut, -HALF),
        (RIGHT, cut - HALF),
        (RIGHT, HALF - cut),
        (RIGHT - cut, HALF),
        (SHOULDER, HALF),
    ];
    canvas.polygon(&corners.map(|(x, up)| pt(x, y + up)), POINTER);
}

#[cfg(test)]
mod tests;
