// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the active flight plan.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-41, scaled so that its title and its softkeys lie
//! where they do here, to about a unit; the line at its foot in 02177-03b#fig-5-50. The page with a stored plan is the
//! same in 02177-03b#fig-5-66, with the number of its place before the name.
//!
//! Not here yet: the map at the left of the narrow view, and the weather at a point.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::catalogue_page::StoredPage;
use sim1000_avionics::multi_function_display::PLAN_LINES;
use sim1000_avionics::plan_list::PlanList;
use sim1000_avionics::plan_view::Columns;
use sim1000_avionics::setup::Units;
use sim1000_avionics::vertical_navigation::VerticalProfile;

use super::named_box::{self, GROUND};
use super::utility;
use crate::colours::{BLACK, CYAN, LABEL, WHITE};
use crate::plan_list::{self, Places};
use crate::scroll_bar::Bar;

mod way_down;
mod wide;

/// The right part of the page, beside the map.
pub(super) const FIELD: Rect = Rect::new(
    589.0,
    utility::FIELD.y,
    utility::FIELD.x + utility::FIELD.w - 589.0,
    utility::FIELD.h,
);
/// The box of the plan, where its name begins, and the line below the names of the columns.
pub(super) const BOX: Rect = Rect::new(597.8, 73.1, 420.4, 428.4);
pub(super) const NAME_X: f32 = 620.0;
const RULE: f32 = 147.7;
/// The names of the columns: their middle, and how far down.
const COLUMNS: [(&str, f32); 3] = [("DTK", 801.2), ("DIS", 869.4), ("ALT", 953.8)];
const COLUMNS_Y: f32 = 134.0;

/// What stands at the foot of the page, and its middle.
const HINT: &str = "Press the \"FPL\" key to view the previous page";
const HINT_AT: [f32; 2] = [806.5, 722.5];

const COLUMN: Text = Text::new(FaceId::Regular, 12.5, LABEL);
const VALUE: Text = Text::new(FaceId::Regular, 14.5, WHITE);

pub(super) const PLACES: Places = Places {
    name: [651.0, 95.3],
    first: 172.1,
    pitch: 34.02,
    heading: [617.8, 387.0],
    point: 628.9,
    course: 818.3,
    distance: 895.1,
    altitude: Some(985.6),
    bracket: [603.5, 5.0, 620.0],
    head: [612.0, 6.5],
    bar: Bar {
        x: 1011.0,
        ends: [166.0, 486.0],
        thumb: [5.0, 13.0],
    },
    names: Text::new(FaceId::Regular, 15.0, CYAN).left(),
    values: VALUE,
    units: VALUE.sized(11.0),
};

/// The number of the place of a stored plan: its right end, and the ground under it.
const NUMBER_X: f32 = 635.0;
const NUMBER: Rect = Rect::new(612.7, PLACES.name[1] - 11.4, 24.4, 22.8);

/// The part of the page that it takes, by whether it has the columns of the wide view.
pub(super) const fn field(columns: Option<&Columns>) -> Rect {
    if columns.is_some() {
        utility::FIELD
    } else {
        FIELD
    }
}

/// Draws the page, with the `columns` of the wide view, and the way down below the list.
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    shown: &PlanList<PLAN_LINES>,
    columns: Option<&Columns>,
    way_down: Option<&VerticalProfile>,
    units: Units,
) {
    match columns {
        Some(columns) => wide::draw(canvas, shown, columns, units),
        None => narrow(canvas, "Active Flight Plan", shown, units),
    }
    // That the boxes stay where they are beside the wide view is assumed: no figure shows it whole.
    if let Some(way_down) = way_down {
        way_down::draw(canvas, way_down);
    }
}

/// Draws the page with a stored plan.
pub(super) fn draw_stored(
    canvas: &mut Canvas<'_>,
    stored: &StoredPage,
    shown: &PlanList<PLAN_LINES>,
    units: Units,
) {
    narrow(canvas, "Stored Flight Plan", shown, units);
    if stored.is_lit {
        canvas.fill(NUMBER, CYAN);
    }
    let colour = if stored.is_lit { BLACK } else { CYAN };
    let number = PLACES.names.right().coloured(colour);
    canvas.text(
        pt(NUMBER_X, PLACES.name[1]),
        number,
        &stored.number.to_string(),
    );
}

/// Draws the list with its columns in the box of this name.
fn narrow(canvas: &mut Canvas<'_>, name: &str, shown: &PlanList<PLAN_LINES>, units: Units) {
    frame(canvas, name, (FIELD, BOX, NAME_X), HINT_AT);
    for (name, x) in COLUMNS {
        canvas.text(pt(x, COLUMNS_Y), COLUMN, name);
    }
    plan_list::draw(canvas, &PLACES, shown, units.north);
}

/// Draws what stands round the list: its box with the place of the name, and the hint at the foot of the page.
fn frame(
    canvas: &mut Canvas<'_>,
    name: &str,
    (field, whole, name_x): (Rect, Rect, f32),
    hint: [f32; 2],
) {
    canvas.layer(LayerId::Annunciation);
    canvas.fill(field, GROUND);
    named_box::draw(canvas, name, name_x, whole);
    canvas.fill(Rect::new(whole.x, RULE, whole.w, 1.0), WHITE);
    let [x, y] = hint;
    canvas.text(pt(x, y), COLUMN.sized(11.0), HINT);
}

#[cfg(test)]
mod tests;
