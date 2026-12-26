// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page of the system: oil and fuel in figures, and the fuel that is reckoned. The speed of the
//! engine, the gauge of the tanks and the electricity are as on the page of the engine.

use sim_glass::{Canvas, pt};
use sim1000_avionics::engine_strip::{EngineStrip, Pointer};

use super::{ENDS, FIGURES, LABEL, around, cross, heading};

/// The line of the gauge for the tanks, which is lower than on the other page.
pub(super) const TANKS: f32 = 544.5;
/// Where a label begins: under the end of the line beside "Fuel Calc", as in 02177-03b#fig-3-14.
pub(super) const LEFT: f32 = 12.0;
/// The field of the figures, which ends before it reaches the longest label.
const WIDTH: f32 = 40.0;
const HEIGHT: f32 = 17.0;

/// The label of the fuel flow.
pub(super) const FLOW: &str = "FFLOW GPH";

/// How the figures of a value are written.
type Written = fn(f32) -> String;

/// Draws what this page has alone.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &EngineStrip) {
    heading(canvas, 347.1, "Fuel Calc", [44.4, 112.7]);
    let [used, remaining] = match shown.totalizer {
        Some(gallons) => gallons.map(Some),
        None => [None; 2],
    };
    let still = |at| Pointer { at, is_dark: false };
    let rows = [
        (255.1, "Oil PSI", shown.oil_pressure, tenths as Written),
        (294.7, "Oil °F", shown.oil_temperature, whole),
        (384.6, FLOW, shown.fuel_flow, tenths),
        (430.4, "GAL Used", still(used), tenths),
        (475.1, "GAL REM", still(remaining), full),
    ];
    for (y, label, value, written) in rows {
        row(canvas, y, label, value, written);
    }
}

/// A label and its value in figures, with their middle at this height.
pub(super) fn row(canvas: &mut Canvas<'_>, y: f32, label: &str, value: Pointer, written: Written) {
    canvas.text(pt(LEFT, y), LABEL.left(), label);
    let right = ENDS[1];
    match value.at {
        Some(_) if value.is_dark => {}
        Some(value) => canvas.text(pt(right, y), FIGURES.right(), &written(value)),
        None => cross(canvas, around(pt(right - WIDTH / 2.0, y), WIDTH, HEIGHT)),
    }
}

pub(super) fn tenths(value: f32) -> String {
    format!("{value:.1}")
}

pub(super) fn whole(value: f32) -> String {
    format!("{value:.0}")
}

/// Whole gallons, as the figure has them. Basis: assumed that a part of one is left out, so that no more is
/// shown than there is.
fn full(gallons: f32) -> String {
    format!("{:.0}", gallons.floor())
}

#[cfg(test)]
mod tests;
