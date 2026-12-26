// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page for leaning: a column for each cylinder, for its exhaust and for its head.
//!
//! The columns, their numbers and the figures under them are derived from 02177-03b#fig-3-11, #fig-3-12
//! and #fig-3-13, which show each graph alone. Basis of where the graphs stand on the strip, and of
//! what else the page has: assumed; no original shows it whole.

use sim_glass::{Canvas, Point, Rect, Text, pt};
use sim1000_avionics::engine_strip::{EngineStrip, OfCylinders, Pointer};

use super::system::{FLOW, LEFT, row, tenths, whole};
use super::{ENDS, FIGURES, LABEL, around, cross};
use crate::colours::{BLACK, CYAN, WHITE};

/// The middle of each column, and its width.
const COLUMNS: OfCylinders<f32> = [30.3, 61.8, 93.3, 124.8];
const WIDTH: f32 = 25.0;
/// How many degrees Fahrenheit a part of a column stands for, and how high it is with the gap over it.
/// Basis: assumed; with these parts and scales the columns of #fig-3-11 and #fig-3-12 end at the
/// temperatures under them.
const PART: f32 = 25.0;
const PART_HEIGHT: f32 = 5.0;
const GAP: f32 = 0.9;
/// How far the numbers of the cylinders, the figures and the difference to the peak stand below the
/// foot of the columns.
const NUMBERS_DOWN: f32 = 9.0;
const FIGURES_DOWN: f32 = 27.0;
const PEAK_DOWN: f32 = 45.0;
/// The ground of the selected number.
const GROUND: [f32; 2] = [10.0, 13.0];
const FLOW_Y: f32 = 236.0;

/// The columns of one temperature.
struct Graph {
    label: &'static str,
    /// The foot of the columns.
    foot: f32,
    /// Where the scale begins and ends, in degrees Fahrenheit.
    ends: [f32; 2],
}

const EXHAUSTS: Graph = Graph {
    label: "EGT °F",
    foot: 338.0,
    ends: [1_250.0, 1_650.0],
};
const HEADS: Graph = Graph {
    label: "CHT °F",
    foot: 464.0,
    ends: [200.0, 500.0],
};

/// Draws what this page has alone.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &EngineStrip) {
    row(canvas, FLOW_Y, FLOW, shown.fuel_flow, tenths);
    let exhausts = shown.cylinders.map(|cylinder| cylinder.exhaust);
    EXHAUSTS.draw(canvas, exhausts, shown);
    HEADS.draw(canvas, shown.cylinders.map(|cylinder| cylinder.head), shown);
    let Some(peaks) = shown.peaks else {
        return;
    };
    for (peak, x) in peaks.into_iter().zip(COLUMNS) {
        if let Some(peak) = peak {
            let y = EXHAUSTS.height_of(peak);
            let [from, to] = [-0.5, 0.5].map(|side| pt(x + side * WIDTH, y));
            canvas.line(from, to, 1.5, CYAN);
        }
    }
    if let (Some(peak), Some(now)) = (of(shown, peaks), of(shown, exhausts)) {
        below_peak(canvas, EXHAUSTS.foot + PEAK_DOWN, now - peak);
    }
}

impl Graph {
    fn draw(&self, canvas: &mut Canvas<'_>, all: OfCylinders<Option<f32>>, shown: &EngineStrip) {
        for ((now, x), number) in all.into_iter().zip(COLUMNS).zip(1_u8..) {
            match now {
                Some(now) => self.column(canvas, x, now),
                None => {
                    let [_, high] = self.ends;
                    let top = self.height_of(high);
                    let left = x - WIDTH / 2.0;
                    cross(canvas, Rect::new(left, top, WIDTH, self.foot - top));
                }
            }
            let at = pt(x, self.foot + NUMBERS_DOWN);
            let is_selected = shown.selected.is_some_and(|one| one.get() == number);
            if is_selected {
                canvas.fill(around(at, GROUND[0], GROUND[1]), CYAN);
            }
            let colour = if is_selected { BLACK } else { WHITE };
            canvas.text(at, Text { colour, ..LABEL }, &number.to_string());
        }
        let value = Pointer {
            at: of(shown, all),
            is_dark: false,
        };
        row(canvas, self.foot + FIGURES_DOWN, self.label, value, whole);
    }

    /// A column of as many parts as the temperature has reached.
    fn column(&self, canvas: &mut Canvas<'_>, x: f32, now: f32) {
        let [low, high] = self.ends;
        let mut reached = low + PART;
        let mut top = self.foot - PART_HEIGHT;
        while reached <= now.min(high) {
            let part = Rect::new(x - WIDTH / 2.0, top + GAP, WIDTH, PART_HEIGHT - GAP);
            canvas.fill(part, WHITE);
            reached += PART;
            top -= PART_HEIGHT;
        }
    }

    /// How high up a temperature lies. Beyond the ends of the scale there is no more of it.
    fn height_of(&self, fahrenheit: f32) -> f32 {
        let [low, high] = self.ends;
        self.foot - (fahrenheit.clamp(low, high) - low) / PART * PART_HEIGHT
    }
}

/// That of the selected cylinder.
fn of(shown: &EngineStrip, all: OfCylinders<Option<f32>>) -> Option<f32> {
    let place = usize::from(shown.selected?.get()).checked_sub(1)?;
    all.get(place).copied().flatten()
}

/// How far the selected exhaust is from its peak. The triangle before the word is drawn, so that no
/// face needs that letter.
fn below_peak(canvas: &mut Canvas<'_>, y: f32, difference: f32) {
    let corner = |x, up| pt(LEFT + x, y + 3.6 - up);
    let [left, top, right]: [Point; 3] = [corner(0.0, 0.0), corner(4.2, 7.6), corner(8.4, 0.0)];
    for [from, to] in [[left, top], [top, right], [right, left]] {
        canvas.line(from, to, 0.9, WHITE);
    }
    canvas.text(pt(LEFT + 10.0, y), LABEL.left(), "Peak");
    canvas.text(pt(ENDS[1], y), LABEL.right(), "°F");
    // Nothing has no sign.
    let whole = difference.round() + 0.0;
    canvas.text(
        pt(ENDS[1] - 14.0, y),
        FIGURES.right(),
        &format!("{whole:.0}"),
    );
}

#[cfg(test)]
mod tests;
