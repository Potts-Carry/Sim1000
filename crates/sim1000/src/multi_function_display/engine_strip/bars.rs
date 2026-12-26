// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The gauges whose scales are straight.

use sim_glass::{Canvas, Point, Rect, Text, pt};
use sim1000_avionics::engine_strip::{EngineStrip, Pointer};
use sim1000_avionics::gauges::Gauge;

use super::{ENDS, LABEL, Scale, colour, cross, scale};
use crate::FaceError;
use crate::colours::{BLACK, WHITE};

/// The line under the first scale, and from one gauge to the next.
const FIRST: f32 = 229.7;
const PITCH: f32 = 60.0;
const MIDDLE: f32 = 76.5;
/// How far above its line a gauge has its label, the top of its ends, that of the ticks between them,
/// and the upper and lower edge of its bands.
const LABEL_UP: f32 = 27.0;
const END_UP: f32 = 16.5;
const TICK_UP: f32 = 10.2;
const BANDS_UP: [f32; 2] = [8.0, 2.4];
/// The pointer: the upper edge, the shoulders and the tip above the line, and half its width.
const POINTER_UP: [f32; 3] = [17.2, 7.6, 1.8];
const POINTER_HALF: f32 = 6.2;
/// The line of the fuel gauge, half the height of its ticks and of its bands, how far from the line the
/// pointers begin and end, and half their width there.
const FUEL: f32 = 532.7;
const FUEL_TICK: f32 = 7.0;
const FUEL_BAND: f32 = 2.8;
const FUEL_POINTER: [f32; 2] = [1.6, 17.3];
const FUEL_HALF: f32 = 11.0;
const LINE: f32 = 1.0;
const SMALL: Text = LABEL.sized(8.2);
const IN_POINTER: Text = Text::new(LABEL.face, 7.8, BLACK);

/// Draws all of them.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &EngineStrip) -> Result<(), FaceError> {
    let exhaust = Pointer {
        at: shown.exhaust.map(|hottest| hottest.fahrenheit),
        is_dark: false,
    };
    let cylinder = shown.exhaust.map(|hottest| hottest.cylinder.to_string());
    let gauges = [
        (Gauge::FuelFlow, "FFLOW GPH", 10, shown.fuel_flow),
        (Gauge::OilPressure, "Oil PRES", 1, shown.oil_pressure),
        (Gauge::OilTemperature, "Oil TEMP", 1, shown.oil_temperature),
        (Gauge::Exhaust, "EGT", 8, exhaust),
    ];
    let mut line = FIRST;
    for (gauge, label, parts, pointer) in gauges {
        let scale = scale(gauge)?;
        canvas.text(pt(MIDDLE, line - LABEL_UP), LABEL, label);
        bar(canvas, &scale, line, parts);
        if let Some(at) = pointer.at.filter(|_| !pointer.is_dark) {
            let inside = cylinder.as_deref().filter(|_| gauge == Gauge::Exhaust);
            point(canvas, pt(along(&scale, at), line), inside);
        }
        if pointer.at.is_none() {
            let [left, right] = ENDS;
            cross(canvas, Rect::new(left, line - END_UP, right - left, END_UP));
        }
        if gauge == Gauge::FuelFlow {
            for (end, x) in scale.ends.into_iter().zip(ENDS) {
                canvas.text(pt(x, line + 8.7), SMALL, &format!("{end:.0}"));
            }
        }
        line += PITCH;
    }
    tanks(canvas, shown, FUEL)
}

/// Draws the gauge for both tanks with its line at `line`.
pub(super) fn tanks(
    canvas: &mut Canvas<'_>,
    shown: &EngineStrip,
    line: f32,
) -> Result<(), FaceError> {
    fuel(canvas, &scale(Gauge::FuelQuantity)?, shown.fuel, line);
    Ok(())
}

/// Where `value` stands across the strip.
fn along(scale: &Scale, value: f32) -> f32 {
    let [left, right] = ENDS;
    left + (right - left) * scale.along(value)
}

fn bands(canvas: &mut Canvas<'_>, scale: &Scale, [top, foot]: [f32; 2]) {
    for band in &scale.bands {
        let [from, to] = [band.from, band.to].map(|value| along(scale, value));
        let area = Rect::new(from, top, to - from, foot - top);
        canvas.fill(area, colour(band.part));
    }
}

/// The scale in so many parts, above its line.
fn bar(canvas: &mut Canvas<'_>, scale: &Scale, line: f32, parts: u8) {
    let [left, right] = ENDS;
    bands(canvas, scale, BANDS_UP.map(|up| line - up));
    canvas.line(pt(left, line), pt(right, line), LINE, WHITE);
    for tick in 0..=parts {
        let x = left + (right - left) * f32::from(tick) / f32::from(parts);
        let is_end = tick == 0 || tick == parts;
        let up = if is_end { END_UP } else { TICK_UP };
        canvas.line(pt(x, line), pt(x, line - up), LINE, WHITE);
    }
}

/// The pointer above the line at `foot`, with what stands `inside`.
fn point(canvas: &mut Canvas<'_>, foot: Point, inside: Option<&str>) {
    let [top, shoulder, tip] = POINTER_UP.map(|up| foot.y - up);
    let [left, right] = [foot.x - POINTER_HALF, foot.x + POINTER_HALF];
    let corners = [
        pt(left, top),
        pt(right, top),
        pt(right, shoulder),
        pt(foot.x, tip),
        pt(left, shoulder),
    ];
    canvas.polygon(&corners, WHITE);
    if let Some(inside) = inside {
        canvas.text(
            pt(foot.x, f32::midpoint(top, shoulder) + 1.0),
            IN_POINTER,
            inside,
        );
    }
}

/// The gauge for both tanks: the pointer of the left one stands above the line, that of the right one
/// below it.
fn fuel(canvas: &mut Canvas<'_>, scale: &Scale, tanks: [Pointer; 2], line: f32) {
    let [left, right] = ENDS;
    canvas.text(pt(MIDDLE - 2.5, line - 26.2), LABEL, "Fuel QTY GAL");
    canvas.line(pt(left, line), pt(right, line), LINE, WHITE);
    bands(canvas, scale, [line - FUEL_BAND, line + FUEL_BAND]);
    // The end of the scale has a letter in the place of its number: 02177-03b#fig-3-3.
    for (value, figures) in [(0.0, "0"), (10.0, "10"), (20.0, "20"), (scale.ends[1], "F")] {
        let x = along(scale, value);
        canvas.line(
            pt(x, line - FUEL_TICK),
            pt(x, line + FUEL_TICK),
            LINE,
            WHITE,
        );
        canvas.text(pt(x, line + 26.4), SMALL, figures);
    }
    for ((tank, name), down) in tanks.into_iter().zip(["L", "R"]).zip([-1.0, 1.0]) {
        let [near, far] = FUEL_POINTER.map(|away| line + down * away);
        if let Some(at) = tank.at.filter(|_| !tank.is_dark) {
            let x = along(scale, at);
            let corners = [pt(x, near), pt(x + FUEL_HALF, far), pt(x - FUEL_HALF, far)];
            canvas.polygon(&corners, WHITE);
            canvas.text(pt(x, line + down * 12.4), IN_POINTER, name);
        }
        if tank.at.is_none() {
            let top = near.min(far);
            cross(
                canvas,
                Rect::new(left, top, right - left, (far - near).abs()),
            );
        }
    }
}
