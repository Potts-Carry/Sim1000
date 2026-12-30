// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pages with the nearest waypoints, and that with the airspaces.
//!
//! Places and sizes are derived. The boxes and the lines were measured in 02177-03b#fig-5-33 and in the last
//! picture of #fig-4-12, which have as many pixels as the screen has units; the box with the reference of an
//! intersection in #fig-5-32 and the page of the airports in #fig-5-29, whose scale is that of their boxes.

use sim_glass::{Align, Canvas, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::nearest::Near;
use sim1000_avionics::nearest_page::{Cursor, Nearby, NearestPage, Selected, Sort};
use sim1000_avionics::setup::{North, PositionFormat, Units};
use sim1000_avionics::waypoint::Waypoint;
use sim1000_avionics::waypoint_page::{Beside, Facts};

use super::named_box::GROUND;
use super::waypoint_page::navaid::{of_a_range, of_class, written_variation};
use super::waypoint_page::{PLACE_X, TEXT_X, UNIT, VALUE, boxed, framed};
use crate::colours::{AMBER, BLACK, CYAN, WHITE};
use crate::nearest_words::{self, INCOMPLETE, UNREADABLE};
use crate::scroll_bar::{self, Bar};
use crate::{direction, place, plan_window, waypoint_sign};

mod airport;
mod airspaces;
mod frequencies;

/// The right part of the page, beside the map.
pub(super) const FIELD: Rect = super::waypoint_page::FIELD;

/// The upper edge of the first box, its first line, and from one waypoint to the next.
const TOP: f32 = 79.3;
const FIRST: f32 = 101.8;
const PITCH: f32 = 30.0;
/// The lower edge of the list.
const LIST_FOOT: f32 = 453.3;
const LIST_BAR: Bar = Bar {
    x: BAR_X,
    ends: [94.0, 440.0],
    thumb: [5.0, 13.0],
};
const BAR_X: f32 = 1011.0;
/// The arrow at the waypoint that is selected: its left end, how long it is and how far its head begins behind
/// that, and half the height of its shaft and of its head.
const ARROW_X: f32 = 753.5;
const ARROW: [f32; 2] = [14.5, 7.0];
const SHAFT: [f32; 2] = [2.5, 6.5];
/// Where a line has the identifier, the middle of the sign, the bearing, and the right end of the distance.
const IDENT_X: f32 = 775.7;
const SIGN_X: f32 = 884.4;
const BEARING_X: f32 = 898.5;
const DISTANCE_END: f32 = 1005.0;
/// The figures of the way. They are a little lower than the other letters: ours are wider than those of the guide, and
/// the bearing would run into the distance.
const WAY: Text = VALUE.sized(13.0);
/// The figures and the units of a way whose bearing has the letter of true north behind it, for which there would be
/// no room otherwise. Basis: assumed.
const WAY_BY_TRUE: [f32; 2] = [12.0, 10.0];
/// The upper edge of the box below the list, and its lines.
const TOLD: f32 = 476.8;
const LINES: [f32; 5] = [500.3, 530.3, 559.8, 589.8, 613.8];
/// The longitude stands that much below the latitude.
const CLOSE: f32 = 24.0;
const VARIATION_X: f32 = 933.6;
/// The room of a word in a box.
const ROOM: f32 = 257.0;
/// The box with the frequency, its line, the frame of that of a VOR, and where that of a beacon begins.
const SENT: [f32; 2] = [654.8, 698.8];
const SENT_Y: f32 = 678.8;
const FRAME: Rect = Rect::new(749.7, SENT_Y - 10.5, 81.9, 21.0);
const BEACON_X: f32 = 792.9;
/// The reference of an intersection: its box, its two lines, the middle of the sign and where the frequency begins,
/// and where the radial and the distance do.
const REFERENCE: [f32; 2] = [565.5, 640.0];
const REFERENCE_Y: [f32; 2] = [589.1, 617.7];
const REFERENCE_SIGN: f32 = 847.3;
const REFERENCE_SENT: f32 = 876.6;
const RADIAL_X: [f32; 2] = [769.7, 846.0];
/// Those of a waypoint of the crew: their box, and the two lines of each.
const REFERENCES: [f32; 2] = [594.8, 728.8];
const REFERENCES_Y: [[f32; 2]; 2] = [[618.3, 647.8], [677.3, 706.8]];

/// What stands where nothing is known.
const NOTHING: &str = "_______";

/// Draws the page.
pub(super) fn draw(canvas: &mut Canvas<'_>, page: &Nearby, units: Units) {
    canvas.layer(LayerId::Annunciation);
    canvas.fill(FIELD, GROUND);
    match page {
        Nearby::Waypoints(page) => waypoints(canvas, page, units),
        Nearby::Airspaces(page) => airspaces::draw(canvas, page),
    }
}

fn waypoints(canvas: &mut Canvas<'_>, page: &NearestPage, units: Units) {
    if page.sort == Sort::Airports {
        airport::draw(canvas, page, units.north);
        return;
    }
    if page.sort == Sort::Frequencies {
        frequencies::draw(canvas, page, units.north);
        return;
    }
    let name = match page.sort {
        Sort::Airports => "Nearest Airports",
        Sort::Intersections => "Nearest INT",
        Sort::Ndbs => "Nearest NDB",
        Sort::Vors => "Nearest VOR",
        Sort::VisualPoints => "Nearest VRP",
        Sort::UserPoints => "Nearest User",
        Sort::Frequencies => "Nearest Frequencies",
    };
    let places = (LIST_FOOT, SIGN_X, &LIST_BAR);
    list(canvas, page, name, places, units.north);
    let (selected, format) = (page.selected.as_ref(), units.position);
    match page.sort {
        Sort::Airports | Sort::Frequencies => {}
        Sort::Intersections => intersection(canvas, selected, format),
        Sort::Ndbs | Sort::Vors => navaid(canvas, page, format),
        Sort::VisualPoints => {
            boxed(canvas, "Information", [TOLD, 600.8]);
            let [name, country, lat, _, _] = LINES;
            let waypoint = selected.map(|selected| &selected.waypoint);
            said(canvas, name, waypoint.map(|waypoint| &*waypoint.name));
            said(canvas, country, waypoint.map(|waypoint| &*waypoint.region));
            lies(canvas, [lat, lat + CLOSE], (waypoint, format));
        }
        Sort::UserPoints => user_point(canvas, selected, format),
    }
}

/// The box with the waypoints, down to `foot`, with the middle of their signs at `sign` and this scroll bar.
fn list(
    canvas: &mut Canvas<'_>,
    page: &NearestPage,
    name: &str,
    (foot, sign, bar): (f32, f32, &Bar),
    north: North,
) {
    boxed(canvas, name, [TOP, foot]);
    let list = &page.list;
    let lines = match &list.lines {
        Ok(lines) => lines,
        Err(why) => {
            told(canvas, FIRST, nearest_words::nobody(*why));
            return;
        }
    };
    if list.may_lack {
        incomplete(canvas);
    }
    let has_cursor = page.cursor == Some(Cursor::Waypoint) && !page.is_dark;
    for (line, near) in lines.iter().flatten().enumerate() {
        let y = FIRST + PITCH * line as f32;
        let is_selected = list.above.saturating_add(line) == list.selected;
        if is_selected {
            arrow(canvas, y);
        }
        let ident = near.ident.as_str();
        lit_word(canvas, [IDENT_X, y], ident, is_selected && has_cursor, CYAN);
        waypoint_sign::draw(canvas, pt(sign, y), &near.sign);
        way_to(canvas, y, near, (list.is_reckoned, north));
    }
    scroll_bar::draw(canvas, bar, [list.above, page.sort.lines(), list.all]);
}

/// Says at the box with the list that something may be missing in it. Basis: assumed. It breaks the edge of the box as
/// the name does.
fn incomplete(canvas: &mut Canvas<'_>) {
    let small = UNIT.sized(9.0).coloured(AMBER);
    let wide = canvas.width(small, INCOMPLETE);
    let ground = Rect::new(DISTANCE_END - wide - 3.0, TOP - 5.0, wide + 6.0, 10.0);
    canvas.fill(ground, GROUND);
    canvas.text(pt(DISTANCE_END, TOP), small.right(), INCOMPLETE);
}

/// The letters of the figures of a way, and those of its units.
fn way_letters(north: North) -> [Text; 2] {
    match north {
        North::Magnetic => [WAY, UNIT],
        North::True => WAY_BY_TRUE.map(|size| VALUE.sized(size)),
    }
}

/// The bearing, and the distance with its end below that of the others.
fn way_to(canvas: &mut Canvas<'_>, y: f32, near: &Near, (is_reckoned, north): (bool, North)) {
    let (way, colour) = nearest_words::way(near, is_reckoned);
    let [value, unit] = way_letters(north).map(|text| text.coloured(colour));
    let [degrees, nm] = plan_window::written_way(&way);
    let from = [(value, degrees.as_str()), (unit, direction::letter(north))];
    canvas.runs(pt(BEARING_X, y), Align::Left, &from);
    let runs = [(value, nm.as_str()), (unit, "NM")];
    canvas.runs(pt(DISTANCE_END, y), Align::Right, &runs);
}

/// The white arrow at the waypoint that is selected.
fn arrow(canvas: &mut Canvas<'_>, y: f32) {
    let [long, head] = ARROW;
    let [thin, high] = SHAFT;
    canvas.fill(Rect::new(ARROW_X, y - thin, head + 1.0, 2.0 * thin), WHITE);
    let back = ARROW_X + head;
    let corners = [
        pt(back, y - high),
        pt(back, y + high),
        pt(ARROW_X + long, y),
    ];
    canvas.polygon(&corners, WHITE);
}

/// A word on which the cursor can stand. Under that it is dark on cyan.
fn lit_word(canvas: &mut Canvas<'_>, [x, y]: [f32; 2], word: &str, is_lit: bool, usual: Rgba8) {
    if is_lit {
        let wide = canvas.width(VALUE, word);
        canvas.fill(Rect::new(x - 1.0, y - 12.0, wide + 2.0, 24.0), CYAN);
    }
    let colour = if is_lit { BLACK } else { usual };
    canvas.text(pt(x, y), VALUE.coloured(colour).left(), word);
}

/// A word of a box in its room.
fn told(canvas: &mut Canvas<'_>, y: f32, word: &str) {
    canvas.text_within(pt(TEXT_X, y), VALUE.left(), ROOM, word);
}

/// The same, and a line where there is none.
fn said(canvas: &mut Canvas<'_>, y: f32, word: Option<&str>) {
    let word = word.filter(|word| !word.is_empty());
    told(canvas, y, word.unwrap_or(NOTHING));
}

/// The latitude and the longitude, in this format.
fn lies(
    canvas: &mut Canvas<'_>,
    lines: [f32; 2],
    (waypoint, format): (Option<&Waypoint>, PositionFormat),
) {
    let ends = lines.map(|y| pt(PLACE_X, y));
    let at = waypoint.map(|waypoint| waypoint.at);
    place::draw(canvas, ends, VALUE, (at, format));
}

/// Where the intersection is, and the VOR that is nearest to it.
fn intersection(canvas: &mut Canvas<'_>, selected: Option<&Selected>, format: PositionFormat) {
    boxed(canvas, "Information", [TOLD, 542.9]);
    let [lat, _, _, _, _] = LINES;
    let waypoint = selected.map(|selected| &selected.waypoint);
    lies(canvas, [lat, lat + CLOSE], (waypoint, format));
    boxed(canvas, "Reference VOR", REFERENCE);
    let nearest = match selected.and_then(|selected| selected.facts.as_ref()) {
        Some(Facts::Intersection(nearest)) => nearest.as_ref(),
        _ => None,
    };
    let [first, second] = REFERENCE_Y;
    if selected.is_some_and(|selected| selected.is_unreadable) {
        told(canvas, first, UNREADABLE);
        return;
    }
    let range = nearest.map(|nearest| &nearest.waypoint);
    said(canvas, first, range.map(|range| range.ident.as_str()));
    if let Some(range) = range {
        waypoint_sign::draw(canvas, pt(REFERENCE_SIGN, first), &range.sign());
    }
    let sent = range.and_then(Waypoint::khz);
    let sent = sent.map_or_else(|| "___.__".to_owned(), of_a_range);
    canvas.text(pt(REFERENCE_SENT, first), VALUE.left(), &sent);
    let way = nearest.map(|nearest| nearest.way).unwrap_or_default();
    let [degrees, nm] = plan_window::written_way(&way);
    let [radial, far] = RADIAL_X;
    canvas.text(pt(radial, second), VALUE.left(), &degrees);
    let runs = [(VALUE, nm.as_str()), (UNIT, "NM")];
    canvas.runs(pt(far, second), Align::Left, &runs);
}

/// A beacon or a VOR, and on which frequency it sends.
fn navaid(canvas: &mut Canvas<'_>, page: &NearestPage, format: PositionFormat) {
    boxed(canvas, "Information", [TOLD, 631.3]);
    let selected = page.selected.as_ref();
    let waypoint = selected.map(|selected| &selected.waypoint);
    let [facility, city, class_y, lat, lon] = LINES;
    said(canvas, facility, waypoint.map(|waypoint| &*waypoint.name));
    let in_city = waypoint.map(plan_window::written_city);
    said(canvas, city, in_city.as_deref());
    let (class, variation) = match selected.and_then(|selected| selected.facts.as_ref()) {
        Some(Facts::Navaid {
            class,
            variation_deg,
            ..
        }) => (class.map(of_class), *variation_deg),
        _ => (None, None),
    };
    said(canvas, class_y, class.as_deref());
    let is_range = page.sort == Sort::Vors;
    if is_range {
        let begins = pt(VARIATION_X, class_y);
        canvas.text(begins, VALUE.left(), &written_variation(variation));
    }
    lies(canvas, [lat, lon], (waypoint, format));
    boxed(canvas, "Frequency", SENT);
    let khz = waypoint.and_then(Waypoint::khz);
    if is_range {
        let word = khz.map_or_else(|| "___.__".to_owned(), of_a_range);
        let is_lit = matches!(page.cursor, Some(Cursor::Frequency(_))) && !page.is_dark;
        framed(canvas, FRAME, &word, is_lit);
    } else {
        // That of a beacon is told in kilohertz, and goes to no radio.
        let word = khz.map_or_else(|| "___._".to_owned(), |khz| format!("{khz}.0"));
        canvas.text(pt(BEACON_X, SENT_Y), VALUE.left(), &word);
    }
}

/// What the crew has written of its waypoint, where that is, and from where it is told.
fn user_point(canvas: &mut Canvas<'_>, selected: Option<&Selected>, format: PositionFormat) {
    boxed(canvas, "Information", [TOLD, 570.8]);
    let waypoint = selected.map(|selected| &selected.waypoint);
    let [comment, lat, _, _, _] = LINES;
    match waypoint {
        // The crew need not write anything.
        Some(waypoint) => told(canvas, comment, &waypoint.name),
        None => told(canvas, comment, NOTHING),
    }
    lies(canvas, [lat, lat + CLOSE], (waypoint, format));
    boxed(canvas, "Reference Waypoints", REFERENCES);
    let [first, second] = REFERENCES_Y;
    if selected.is_some_and(|selected| selected.is_unreadable) {
        told(canvas, first[0], UNREADABLE);
    } else {
        let from = selected.map_or([None; 2], |selected| selected.references);
        for (at, from) in [first, second].into_iter().zip(&from) {
            reference(canvas, at, from.as_ref());
        }
    }
}

/// A navaid, and on which radial and how far from it the waypoint lies.
fn reference(canvas: &mut Canvas<'_>, [name, below]: [f32; 2], from: Option<&Beside>) {
    let ident = from.map(|from| from.waypoint.ident.as_str());
    told(canvas, name, ident.unwrap_or("______"));
    let way = from.map(|from| from.way).unwrap_or_default();
    let [radial, far] = RADIAL_X;
    let degrees = way.bearing.map(|bearing| tenths(bearing.0));
    let degrees = degrees.unwrap_or_else(|| "___._\u{b0}".to_owned());
    canvas.text(pt(radial, below), VALUE.left(), &degrees);
    if from.is_some() {
        let [_, nm] = plan_window::written_way(&way);
        let runs = [(VALUE, nm.as_str()), (UNIT, "NM")];
        canvas.runs(pt(far, below), Align::Left, &runs);
    }
}

/// A direction in tenths of a degree. North is 360.
pub(super) fn tenths(degrees: f64) -> String {
    let degrees = (degrees * 10.0).round().rem_euclid(3_600.0) / 10.0;
    let degrees = if degrees < 0.1 { 360.0 } else { degrees };
    format!("{degrees:05.1}\u{b0}")
}

#[cfg(test)]
pub(super) mod tests;
