// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window with the nearest airports in the lower right corner, and the one with what there is to know of one of
//! them.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-27 and #fig-5-28, which have as many pixels as the
//! window has units. That the cursor is dark on cyan is assumed, as neither has one in the list.

use sim_glass::{Align, Canvas, FaceId, Rect, Rgba8, Text, pt};
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::nearest::{Near, Nobody};
use sim1000_avionics::nearest_window::{AirportWindow, Cursor, LINES, NearestWindow};

use super::corner::{self, EDGE_WIDTH, FIELD};
use crate::airport_words::{self, megahertz};
use crate::colours::{AMBER, BLACK, CYAN, WHITE};
use crate::scroll_bar::{self, Bar};
use crate::{place, placed, plan_window, waypoint_sign};

const VALUE: Text = Text::new(FaceId::Regular, 15.0, WHITE);
const SMALL: Text = VALUE.sized(12.0);
const LEFT: f32 = FIELD.x + 10.0;
/// The middle of the two lines of the first airport, and from one airport to the next.
const FIRST: [f32; 2] = [FIELD.y + 38.5, FIELD.y + 67.5];
const PITCH: f32 = 63.0;
/// So much lower stands a smaller word, which has the same foot.
const LOWER: f32 = 1.5;
const SIGN: f32 = FIELD.x + 87.5;
/// The right end of the bearing, and where the distance and the approach begin.
const BEARING: f32 = FIELD.x + 156.0;
const DISTANCE: f32 = FIELD.x + 172.5;
const APPROACH: f32 = FIELD.x + 241.5;
/// The right end of the frequency, and where the word of the runway and its length begin.
const FREQUENCY: f32 = FIELD.x + 173.5;
const RUNWAY: f32 = FIELD.x + 181.5;
const LENGTH: f32 = FIELD.x + 217.5;
/// The line below the first airport.
const UNDER: Rect = Rect::new(LEFT, FIELD.y + 86.0, 286.0, 1.0);
const LINE: Rgba8 = Rgba8::rgb(124, 128, 128);
const BAR: Bar = Bar {
    x: FIELD.x + 298.5,
    ends: [FIELD.y + 31.0, FIELD.y + 209.0],
    thumb: [5.0, 13.0],
};
/// How far the ground of the cursor stands out around the words.
const AROUND: [f32; 2] = [1.0, 3.0];
/// What stands where the database cannot be read.
const UNREADABLE: &str = "Navigation database cannot be read.";
/// Beside the title.
const LACKS: f32 = FIELD.x + 296.0;

/// Draws the window with the list.
pub(super) fn draw(canvas: &mut Canvas<'_>, window: &NearestWindow) {
    corner::draw(canvas, "Nearest Airports");
    let list = &window.list;
    let lines = match &list.lines {
        Ok(lines) => lines,
        Err(why) => {
            // The guide has the first words. The others are assumed, as in the window of the flight plan.
            let words = match why {
                Nobody::NoneNear => "None Within 200nm",
                Nobody::NoPosition => "NO GPS POSITION",
                Nobody::Unreadable => UNREADABLE,
            };
            let [y, _] = FIRST;
            canvas.text(pt(FIELD.centre().x, y), VALUE, words);
            return;
        }
    };
    if list.may_lack {
        // There is room for no more. Basis: assumed.
        let end = pt(LACKS, FIELD.y + 13.0);
        canvas.text(end, SMALL.sized(9.0).coloured(AMBER).right(), "INCOMPLETE");
    }
    for (line, near) in lines.iter().flatten().enumerate() {
        let down = PITCH * line as f32;
        let is_here = list.above.saturating_add(line) == list.selected && !window.is_dark;
        let cursor = is_here.then_some(window.cursor);
        entry(canvas, near, down, cursor, list.is_reckoned);
        canvas.fill(
            Rect {
                y: UNDER.y + down,
                ..UNDER
            },
            LINE,
        );
    }
    scroll_bar::draw(canvas, &BAR, [list.above, LINES, list.all]);
}

/// Draws the two lines of an airport.
fn entry(
    canvas: &mut Canvas<'_>,
    near: &Near,
    down: f32,
    cursor: Option<Cursor>,
    is_reckoned: bool,
) {
    let [first, second] = FIRST.map(|y| y + down);
    let ident = near.ident.as_str();
    let is_lit = cursor == Some(Cursor::Ident);
    word(canvas, [LEFT, first], ident, is_lit);
    waypoint_sign::draw(canvas, pt(SIGN, first + 1.0), &near.sign);
    let way = if is_reckoned {
        Placed::Reckoned(near.way)
    } else {
        Placed::Measured(near.way)
    };
    let (way, colour) = placed::coloured(way, WHITE);
    let [value, unit] = [VALUE, SMALL].map(|text| text.coloured(colour));
    let [degrees, _] = plan_window::written_way(&way);
    canvas.text(pt(BEARING, first), value.right(), &degrees);
    let nm = way.distance_nm.map_or_else(|| "__._".to_owned(), distance);
    let runs = [(value, nm.as_str()), (unit, "NM")];
    canvas.runs(pt(DISTANCE, first), Align::Left, &runs);
    let Some(landing) = &near.landing else {
        return;
    };
    let approach = landing.approach.map_or("___", |approach| approach.name());
    canvas.text(pt(APPROACH, first), VALUE.left(), approach);
    if let Some(talk) = &landing.talk {
        let khz = megahertz(talk.khz);
        let left = FREQUENCY - canvas.width(VALUE, &khz);
        let is_lit = cursor == Some(Cursor::Frequency);
        word(canvas, [left, second], &khz, is_lit);
        let service = talk.service.as_str().to_uppercase();
        let room = left - LEFT - 4.0;
        canvas.text_within(pt(LEFT, second + LOWER), SMALL.left(), room, &service);
    }
    canvas.text(pt(RUNWAY, second + LOWER), SMALL.left(), "RWY");
    let feet = landing.longest_ft;
    let feet = feet.map_or_else(|| "____".to_owned(), |feet| format!("{feet:.0}"));
    let runs = [(VALUE, feet.as_str()), (SMALL, "FT")];
    canvas.runs(pt(LENGTH, second), Align::Left, &runs);
}

/// A word on which the cursor can stand.
fn word(canvas: &mut Canvas<'_>, [left, y]: [f32; 2], word: &str, is_lit: bool) {
    if is_lit {
        let [aside, above] = AROUND;
        let (wide, high) = (canvas.width(VALUE, word), 15.0);
        let ground = Rect::new(
            left - aside,
            y - high / 2.0 - above,
            wide + 2.0 * aside,
            high + 2.0 * above,
        );
        canvas.fill(ground, CYAN);
    }
    let colour = if is_lit { BLACK } else { CYAN };
    canvas.text(pt(left, y), VALUE.coloured(colour).left(), word);
}

/// A distance in nautical miles, with tenths below ten. What would be rounded to ten has none either.
fn distance(nm: f64) -> String {
    if nm < 9.95 {
        format!("{nm:.1}")
    } else {
        format!("{nm:.0}")
    }
}

/// The right end of what stands at the right.
const RIGHT: f32 = FIELD.x + 298.0;
const NAMES: [f32; 2] = [FIELD.y + 35.5, FIELD.y + 64.5];
const RULE: Rect = Rect::new(
    FIELD.x + EDGE_WIDTH,
    FIELD.y + 80.0,
    FIELD.w - 2.0 * EDGE_WIDTH,
    1.0,
);
const USE: f32 = FIELD.y + 93.5;
/// The region, whose line has the first kind of fuel, and from one of those to the next.
const REGION: f32 = FIELD.y + 122.5;
const FUEL: f32 = 19.0;
const PLACE: [f32; 2] = [FIELD.y + 151.5, FIELD.y + 175.5];
const BACK: Rect = Rect::new(FIELD.x + 234.0, FIELD.y + 168.0, 64.0, 26.0);

/// Draws the window with what there is to know of an airport.
pub(super) fn airport(canvas: &mut Canvas<'_>, window: &AirportWindow) {
    corner::draw(canvas, "Airport Information");
    let waypoint = &window.waypoint;
    let [first, second] = NAMES;
    let name = VALUE.coloured(CYAN).left();
    canvas.text(pt(LEFT, first), name, waypoint.ident.as_str());
    waypoint_sign::draw(canvas, pt(FIELD.x + 86.5, FIELD.y + 37.5), &waypoint.sign());
    let city = pt(FIELD.x + 107.0, first);
    canvas.text_within(
        city,
        name,
        RIGHT - city.x,
        &plan_window::written_city(waypoint),
    );
    canvas.text_within(pt(LEFT, second), name, RIGHT - LEFT, &waypoint.name);
    canvas.fill(RULE, WHITE);
    canvas.text_within(pt(LEFT, REGION), VALUE.left(), 200.0, &waypoint.region);
    if window.is_unreadable {
        // Basis: assumed, as in the window with the list.
        canvas.text(pt(LEFT, USE), VALUE.left(), UNREADABLE);
    } else {
        told(canvas, window);
    }
    let ends = PLACE.map(|y| pt(FIELD.x + 13.0, y));
    place::draw(canvas, ends, VALUE, Some(waypoint.at));
    canvas.rounded(BACK, 6.0, Some(CYAN), Some((1.0, LINE)));
    canvas.text(BACK.centre(), VALUE.coloured(BLACK), "BACK");
}

/// Draws what the database tells of the airport beside its name and its place.
fn told(canvas: &mut Canvas<'_>, window: &AirportWindow) {
    let facts = window.facts.as_ref();
    let kind = facts.map_or("_______", airport_words::kind);
    canvas.text(pt(LEFT, USE), VALUE.left(), kind);
    let zone = window.offset.as_ref();
    let zone = zone.map_or("UTC___", |offset| offset.as_str());
    canvas.text(pt(FIELD.x + 130.0, USE), VALUE.left(), zone);
    let feet = window.waypoint.elevation_ft();
    let feet = feet.map_or_else(|| "____".to_owned(), |feet| format!("{feet:.0}"));
    let runs = [(VALUE, feet.as_str()), (SMALL, "FT")];
    canvas.runs(pt(RIGHT, USE), Align::Right, &runs);
    let fuels = facts.map_or(["_____", "", ""], airport_words::fuels);
    for (line, fuel) in fuels.into_iter().enumerate() {
        let end = pt(RIGHT, REGION + FUEL * line as f32);
        if !fuel.is_empty() {
            canvas.text(end, VALUE.right(), fuel);
        }
    }
}

#[cfg(test)]
mod tests;
