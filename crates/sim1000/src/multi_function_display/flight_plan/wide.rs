// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The wide view of the page: the list with fuel, times and bearings beside it.
//!
//! The columns are derived: measured in the wide view of 02177-03b#s5-5-split-screen by the radios at the top of the
//! picture, to about two units. From top to bottom, and at the left edge, everything is as in the narrow view, for
//! no figure shows the wide one without a chart below it.

use sim_glass::{Align, Canvas, Rect, pt};
use sim1000_avionics::data_bar::Says;
use sim1000_avionics::multi_function_display::PLAN_LINES;
use sim1000_avionics::plan_list::{Line, PlanList, Stands};
use sim1000_avionics::plan_view::{Columns, Coming};
use sim1000_avionics::setup::Units;

use super::{BOX, COLUMN, COLUMNS_Y, HINT_AT, NAME_X, PLACES, frame, utility};
use crate::colours::{MAGENTA, WHITE};
use crate::multi_function_display::title::written;
use crate::placed;
use crate::plan_list::{self, Places};

/// How far to the left the names begin.
const ASIDE: f32 = 440.7;
const WHOLE: Rect = Rect::new(BOX.x - ASIDE, BOX.y, BOX.w + ASIDE, BOX.h);
/// The names of the columns: their middle, and how far down. That of the fuel has two rows.
const COLUMNS: [(&str, f32); 7] = [
    ("DTK", 372.1),
    ("DIS", 451.5),
    ("ALT", 543.9),
    ("REM", 705.4),
    ("ETE", 809.0),
    ("ETA", 904.2),
    ("BRG", 978.0),
];
const FUEL: ([f32; 2], &str) = ([705.4, COLUMNS_Y - 16.0], "Fuel");
/// The right edges of the added columns.
const RIGHT: [f32; 4] = [757.7, 830.5, 938.8, 996.7];

const WIDE: Places = Places {
    name: [PLACES.name[0] - ASIDE, PLACES.name[1]],
    heading: [PLACES.heading[0] - ASIDE, PLACES.heading[1]],
    point: PLACES.point - ASIDE,
    course: 391.7,
    distance: 479.5,
    altitude: Some(576.6),
    bracket: [
        PLACES.bracket[0] - ASIDE,
        PLACES.bracket[1],
        PLACES.bracket[2] - ASIDE,
    ],
    head: [PLACES.head[0] - ASIDE, PLACES.head[1]],
    ..PLACES
};

/// Draws the page.
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    shown: &PlanList<PLAN_LINES>,
    columns: &Columns,
    units: Units,
) {
    let hint = [WHOLE.centre().x, HINT_AT[1]];
    let places = (utility::FIELD, WHOLE, NAME_X - ASIDE);
    frame(canvas, "Active Flight Plan", places, hint);
    for (name, x) in COLUMNS {
        canvas.text(pt(x, COLUMNS_Y), COLUMN, name);
    }
    let ([x, y], name) = FUEL;
    canvas.text(pt(x, y), COLUMN, name);
    plan_list::draw(canvas, &WIDE, shown, units.north);
    let lines = shown.lines.iter().zip(columns).enumerate();
    for (number, (line, column)) in lines {
        if let Some((Line::Point(point), coming)) = line.as_ref().zip(*column) {
            let usual = if point.stands == Stands::Active {
                MAGENTA
            } else {
                WHITE
            };
            let (coming, colour) = placed::coloured(coming, usual);
            let y = WIDE.first + WIDE.pitch * number as f32;
            let [large, small] = [WIDE.values, WIDE.units].map(|text| text.coloured(colour));
            for (right, runs) in RIGHT.into_iter().zip(figures(&coming, units)) {
                let runs = runs.each_ref().map(|(text, is_unit)| {
                    let style = if *is_unit { small } else { large };
                    (style, text.as_str())
                });
                canvas.runs(pt(right, y), Align::Right, &runs);
            }
        }
    }
}

/// What the four columns say: figures and units, of which the latter are smaller.
fn figures(coming: &Coming, units: Units) -> [[(String, bool); 3]; 4] {
    let told = |says| {
        let (figures, unit) = written(says, units);
        [(figures, false), (unit.to_owned(), true)]
    };
    let [fuel, gallons] = told(Says::Fuel(coming.fuel_gal));
    let [lasts, _] = told(Says::Time(coming.endurance));
    let one = |says| {
        let [figures, unit] = told(says);
        [figures, unit, (String::new(), true)]
    };
    [
        [fuel, gallons, (format!("/{}", lasts.0), false)],
        one(Says::Time(coming.enroute)),
        one(Says::Clock(coming.at, coming.format)),
        one(Says::Direction(coming.bearing)),
    ]
}

#[cfg(test)]
mod tests;
