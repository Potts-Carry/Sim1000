// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The waypoint that a page is about, on its map, and the middle of a map that is not about the aircraft.
//!
//! Sizes and colours are derived: measured in 02177-03b#fig-5-25, 02177-03b#fig-5-29 and 02177-03b#fig-5-43.

use sim_glass::{Canvas, Point, Rect, Rgba8, polar, pt};
use sim1000_avionics::map::{Line, Map, Mark, Spot, Subject};

use super::marks::symbol;
use super::route::{LABEL_HIGH, label, label_wide};
use super::view::View;
use crate::colours::WHITE;

/// The disc behind its symbol, and the rim of that.
const DISC: f32 = 14.0;
const RIM: f32 = 2.0;
const DARK: Rgba8 = Rgba8::rgb(62, 70, 80);
const PALE: Rgba8 = Rgba8::rgb(214, 218, 212);
/// The dashes of the line to it from the aircraft: how long one is, how wide, and the dot between it and the next one,
/// which comes after a step.
const DASH: f32 = 5.0;
const WIDE: f32 = 2.0;
const STEP: f32 = 10.5;
/// The arms of the cross in the middle of the map.
const ARM: f32 = 6.0;
const THIN: f32 = 1.5;
const GREY: Rgba8 = Rgba8::rgb(190, 194, 197);

/// Where its name stands, above the disc.
pub(super) fn plate(canvas: &mut Canvas<'_>, at: Point, mark: &Mark) -> Rect {
    let wide = label_wide(canvas, mark.name.as_str());
    let high = DISC + LABEL_HIGH / 2.0;
    Rect::centred(pt(at.x, at.y - high), wide, LABEL_HIGH)
}

/// Draws what the `map` is about, and the cross in the `middle` if that is not the aircraft.
pub(super) fn draw(canvas: &mut Canvas<'_>, middle: Point, view: &View, map: &Map) {
    if let (Subject::Nearest(mark), Some(from)) = (&map.subject, map.at.either()) {
        let line = Line::Straight([Spot::of(from), mark.at]);
        for chain in view.whole(&line) {
            for (at, angle) in view.beads(&chain, STEP) {
                let half = DASH / 2.0;
                let ends = [-half, half].map(|off| polar(at, off, angle));
                canvas.line(ends[0], ends[1], WIDE, WHITE);
                canvas.fill(
                    Rect::centred(polar(at, STEP / 2.0, angle), WIDE, WIDE),
                    WHITE,
                );
            }
        }
    }
    let mark = map.subject.mark();
    if let Some((mark, at)) = mark.and_then(|mark| Some((mark, view.at(mark.at)?))) {
        canvas.disc(at, DISC, DARK);
        canvas.ring(at, DISC, RIM, PALE);
        symbol(canvas, at, &mark.sign);
        if !mark.name.as_str().is_empty() {
            let plate = plate(canvas, at, mark);
            label(canvas, plate, mark.name.as_str());
        }
    }
    if map.subject.middle().is_some() || map.pointer.is_some() {
        let Point { x, y } = middle;
        canvas.line(pt(x - ARM, y), pt(x + ARM, y), THIN, GREY);
        canvas.line(pt(x, y - ARM), pt(x, y + ARM), THIN, GREY);
    }
}
