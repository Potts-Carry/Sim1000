// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The strip at the left edge with the engine, the fuel and the electricity.
//!
//! Places, sizes and colours are derived: measured in 02177-03b#fig-3-3, a pixel of which is 0.514 units,
//! and laid on #fig-3-1, which shows where the strip lies on the screen, to about half a unit. That
//! figure has a vacuum gauge, which an aircraft with the electronic standby instrument has not. Here its
//! place is left empty. Basis: assumed; that figure does not show what stands there then.

mod bars;
mod dial;
mod lean;
mod system;

use sim_glass::{Canvas, FaceId, LayerId, Point, Rect, Text, pt};
use sim1000_avionics::engine_strip::{EngineStrip, StripPage};
use sim1000_avionics::gauges::{Gauge, GaugesError, OF_172S, Part, Span, read};

use crate::FaceError;
use crate::bar::FOOT;
use crate::colours::{BAR_SPLIT, BLACK, GAUGE_AMBER, GAUGE_GREEN, GAUGE_RED, LOST, WHITE};
use crate::softkeys;

/// The whole strip.
pub(super) const FIELD: Rect = Rect::new(0.0, FOOT + 1.0, 151.5, softkeys::FIELD.y - FOOT - 1.0);
/// The ends of every scale that is no circle.
const ENDS: [f32; 2] = [13.0, 139.5];

const LABEL: Text = Text::new(FaceId::Regular, 11.2, WHITE);
const FIGURES: Text = Text::new(FaceId::Regular, 13.2, WHITE);
/// The middle of what stands between two sides.
const MIDDLE: f32 = 78.8;
const WORD: Text = LABEL.sized(10.2);

/// Draws the strip.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &EngineStrip) -> Result<(), FaceError> {
    canvas.layer(LayerId::Annunciation);
    canvas.fill(FIELD, BLACK);
    let [top, foot] = [FIELD.y, FIELD.bottom()].map(|y| pt(FIELD.right(), y));
    canvas.line(top, foot, 1.0, BAR_SPLIT);
    dial::draw(canvas, &scale(Gauge::Rpm)?, shown.speed);
    match shown.page {
        StripPage::Engine => {
            bars::draw(canvas, shown)?;
            hours(canvas, shown);
        }
        StripPage::Lean => {
            lean::draw(canvas, shown);
            bars::tanks(canvas, shown, system::TANKS)?;
        }
        StripPage::System => {
            system::draw(canvas, shown);
            bars::tanks(canvas, shown, system::TANKS)?;
        }
    }
    electricity(canvas, shown);
    Ok(())
}

/// A scale and its bands.
struct Scale {
    ends: [f32; 2],
    bands: Vec<Span<'static>>,
}

impl Scale {
    /// How far `value` lies along the scale, from 0 to 1. Beyond its ends there is no more of it.
    fn along(&self, value: f32) -> f32 {
        let [low, high] = self.ends;
        ((value - low) / (high - low)).clamp(0.0, 1.0)
    }
}

/// The scale of a gauge as the table has it.
fn scale(gauge: Gauge) -> Result<Scale, FaceError> {
    let spans: Result<Vec<_>, GaugesError> = read(OF_172S)?.collect();
    let of_gauge = spans?.into_iter().filter(|span| span.gauge == gauge);
    let (scales, bands): (Vec<_>, Vec<_>) = of_gauge.partition(|span| span.part == Part::Scale);
    let scale = scales.first().ok_or(FaceError::NoGauge(gauge))?;
    let ends = [scale.from, scale.to];
    Ok(Scale { ends, bands })
}

const fn colour(part: Part) -> sim_glass::Rgba8 {
    match part {
        Part::Scale | Part::White => WHITE,
        Part::Green => GAUGE_GREEN,
        Part::Amber => GAUGE_AMBER,
        Part::Red => GAUGE_RED,
    }
}

/// Crosses out what is not known.
fn cross(canvas: &mut Canvas<'_>, field: Rect) {
    LOST.field(canvas, field);
    LOST.cross(canvas, field);
}

/// How long the engine has been in service, in hours and tenths, of which no part is rounded up.
fn hours(canvas: &mut Canvas<'_>, shown: &EngineStrip) {
    const Y: f32 = 590.4;
    let tenths = shown.in_service.as_secs() / 360;
    canvas.text(pt(11.6, Y), LABEL.sized(10.8).left(), "ENG HRS");
    let figures = format!("{:04}.{}", tenths / 10, tenths % 10);
    canvas.text(pt(147.7, Y), FIGURES.sized(13.6).right(), &figures);
}

/// The name of a group, with a line on either side of it: up to `left`, and from `right` on.
fn heading(canvas: &mut Canvas<'_>, y: f32, name: &str, [left, right]: [f32; 2]) {
    canvas.text(pt(MIDDLE, y), LABEL, name);
    for [from, to] in [[ENDS[0], left], [right, ENDS[1]]] {
        canvas.line(pt(from, y), pt(to, y), 1.0, WHITE);
    }
}

/// The buses and batteries, in figures only.
fn electricity(canvas: &mut Canvas<'_>, shown: &EngineStrip) {
    const TITLE_Y: f32 = 625.9;
    const SIDES: [f32; 2] = [30.0, 126.5];
    const NAMES: [f32; 2] = [27.5, 128.4];
    heading(canvas, TITLE_Y, "Electrical", [41.5, 115.5]);
    let volts = shown
        .volts
        .map(|volts| volts.map(|volts| format!("{volts:.1}")));
    let amperes = shown.amperes.map(|amperes| amperes.map(signed));
    let groups = [
        (649.0, "Bus", ["M", "E"], 672.1, "Volts", volts),
        (704.5, "Battery", ["M", "S"], 728.1, "Amps", amperes),
    ];
    for (above, group, names, below, unit, values) in groups {
        canvas.text(pt(MIDDLE, above), WORD, group);
        canvas.text(pt(MIDDLE, below), WORD, unit);
        for ((name, at), (value, x)) in names.iter().zip(NAMES).zip(values.iter().zip(SIDES)) {
            canvas.text(pt(at, above), WORD, name);
            let middle = pt(x, below);
            match value {
                Some(figures) => canvas.text(middle, FIGURES, figures),
                None => cross(canvas, around(middle, 44.0, 17.0)),
            }
        }
    }
}

/// With its sign, that of nothing being plus.
fn signed(amperes: f32) -> String {
    let tenths = (amperes * 10.0).round();
    let tenths = if tenths == 0.0 { 0.0 } else { tenths };
    format!("{:+.1}", tenths / 10.0)
}

fn around(middle: Point, w: f32, h: f32) -> Rect {
    Rect::new(middle.x - w / 2.0, middle.y - h / 2.0, w, h)
}

#[cfg(test)]
mod tests;
