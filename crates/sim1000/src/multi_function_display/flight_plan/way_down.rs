// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The boxes below the list: the way down in figures, and the weather at a point, for which there is only the room yet.
//!
//! Places are derived: measured in 02177-03b#fig-5-57 and on the page before it, scaled as the list is, to about a
//! unit.

use sim_glass::{Align, Canvas, Rect, pt};
use sim1000_avionics::vertical_navigation::{ProfileField, Until, VerticalProfile};

use super::super::named_box;
use super::super::trip_page::enroute;
use super::{BOX, COLUMN, NAME_X, VALUE};
use crate::colours::{BLACK, CYAN, WHITE};
use crate::entry::LIT;
use crate::plan_list::altitude::written;
use crate::procedure_loading;

const PROFILE: Rect = Rect::new(BOX.x, 513.7, BOX.w, 101.7);
const WEATHER: Rect = Rect::new(BOX.x, 629.0, BOX.w, 82.0);

/// The three lines.
const LINES: [f32; 3] = [542.0, 570.5, 602.0];
/// Where the labels at the left and in the middle begin, and that before the time.
const LABELS: [f32; 3] = [604.3, 831.4, 895.3];
/// The right end of the name of the point, where its altitude begins, and the right end of the time.
const TARGET: [f32; 3] = [789.6, 807.2, 995.8];
/// The middle of the figures at the left, of the angle, and of the distance to the path.
const MIDDLES: [f32; 3] = [729.4, 957.4, 952.3];

/// What stands for figures that nobody knows.
const NO_NAME: &str = "__________";
const NO_FIGURE: &str = "_____";
const NO_ANGLE: &str = "____";
const NO_TIME: &str = "__:__";

/// Draws both.
pub(super) fn draw(canvas: &mut Canvas<'_>, way: &VerticalProfile) {
    named_box::draw(canvas, "Active VNV Profile", NAME_X, PROFILE);
    named_box::draw(canvas, "Selected Waypoint Weather", NAME_X, WEATHER);
    let [left, middle, before_time] = LABELS;
    let (until, time) = match way.until {
        Until::Top(time) => ("TOD", time),
        Until::Bottom(time) => ("BOD", time),
    };
    let [first, second, third] = LINES;
    for (x, y, label) in [
        (left, first, "WPT"),
        (before_time, first, until),
        (left, second, "VS TGT"),
        (middle, second, "FPA"),
        (left, third, "VS REQ"),
        (middle, third, "V DEV"),
    ] {
        canvas.text(pt(x, y), COLUMN.left(), label);
    }
    let [name_end, altitude_x, time_end] = TARGET;
    let (name, (altitude, unit)) = way.target.map_or_else(
        || (NO_NAME.to_owned(), (NO_FIGURE.to_owned(), "FT")),
        |(name, altitude)| (procedure_loading::leg(&name).0, written(altitude)),
    );
    canvas.text(pt(name_end, first), VALUE.right(), &name);
    figures(
        canvas,
        [altitude_x, first],
        Align::Left,
        (&altitude, unit, Ink::Fixed),
    );
    let time = time.map_or_else(|| NO_TIME.to_owned(), |time| enroute(Some(time)));
    canvas.text(pt(time_end, first), VALUE.right(), &time);
    let [rates, angle, away] = MIDDLES;
    let whole = |value: Option<f64>, none: &str| {
        value.map_or_else(
            || none.to_owned(),
            |value| format!("{}", value.round() as i32),
        )
    };
    let degrees = way.angle_deg.map(|degrees| format!("{degrees:.1}"));
    // What the crew can change is cyan once it is there, and dark on that under the cursor.
    let changes = |is_there: bool, field| match (is_there, way.lit == Some(field)) {
        (false, _) => Ink::Fixed,
        (true, false) => Ink::Changes,
        (true, true) => Ink::Lit,
    };
    let rate = changes(way.path_fpm.is_some(), ProfileField::Rate);
    let turn = changes(degrees.is_some(), ProfileField::Angle);
    let degrees = degrees.as_deref().unwrap_or(NO_ANGLE);
    for (at, value, unit, ink) in [
        (
            [rates, second],
            &*whole(way.path_fpm, NO_FIGURE),
            "FPM",
            rate,
        ),
        ([angle, second], degrees, "°", turn),
        (
            [rates, third],
            &*whole(way.required_fpm, NO_FIGURE),
            "FPM",
            Ink::Fixed,
        ),
        (
            [away, third],
            &*whole(way.above_ft, NO_FIGURE),
            "FT",
            Ink::Fixed,
        ),
    ] {
        figures(canvas, at, Align::Centre, (value, unit, ink));
    }
}

/// How figures stand in the box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ink {
    Fixed,
    Changes,
    Lit,
}

/// Writes figures with their unit in smaller letters. The sign of the degrees is as large as the figures.
fn figures(
    canvas: &mut Canvas<'_>,
    [x, y]: [f32; 2],
    align: Align,
    (figures, unit, ink): (&str, &str, Ink),
) {
    let style = VALUE.coloured(match ink {
        Ink::Fixed => WHITE,
        Ink::Changes => CYAN,
        Ink::Lit => BLACK,
    });
    let small = if unit == "°" {
        style
    } else {
        style.sized(11.0)
    };
    if ink == Ink::Lit {
        // That the ground takes in the unit too is assumed, as beside the names of the list.
        let wide = canvas.width(style, figures) + canvas.width(small, unit) + 4.0;
        canvas.fill(Rect::new(x - wide / 2.0, y - LIT / 2.0, wide, LIT), CYAN);
    }
    canvas.runs(pt(x, y), align, &[(style, figures), (small, unit)]);
}
