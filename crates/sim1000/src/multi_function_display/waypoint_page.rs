// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pages with a waypoint of the database.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-30, where the page of an airport stands on a screen of
//! this width, and for an intersection in the first picture of #fig-5-31. The other pictures of that are of a wider
//! screen: their lines have the same distances, and what stands at the right of them has the place that it has
//! on the page of an airport.
//!
//! Not here yet: the map at the left, and the frequency of an ILS on the page of a VOR.

use sim_glass::{Align, Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::navigation_status::Ahead;
use sim1000_avionics::setup::{North, Units};
use sim1000_avionics::waypoint::Waypoint;
use sim1000_avionics::waypoint_page::{Beside, Cursor, Facts, Sort, WaypointPage};

use super::named_box::{self, GROUND, Look};
use super::user_page;
use crate::box_edge;
use crate::colours::{BLACK, CYAN, LABEL, WHITE};
use crate::plan_window::{self, Places};
use crate::{direction, place, placed, waypoint_sign};

pub(super) mod airport;
pub(super) mod navaid;

pub(super) use navaid::written_variation;

/// The right part of the page, beside the map.
pub(super) const FIELD: Rect = user_page::FIELD;

pub(super) const BOX_X: f32 = 745.1;
pub(super) const BOX_WIDTH: f32 = 273.1;
pub(super) const NAME_X: f32 = 767.5;
pub(super) const TEXT_X: f32 = 753.0;
/// Where latitude and longitude begin.
pub(super) const PLACE_X: f32 = 755.5;
/// The right end of a value behind its name, and of what stands at the right of the page.
const VALUE_END: f32 = 863.5;
pub(super) const RIGHT_END: f32 = 986.0;
/// The middle of the sign, and where begins what is said of the waypoint behind it.
const SIGN_X: f32 = 878.5;
const BEHIND_X: f32 = 910.5;

pub(super) const VALUE: Text = Text::new(FaceId::Regular, 14.5, WHITE);
pub(super) const UNIT: Text = VALUE.sized(11.0);
const WORD: Text = VALUE.coloured(LABEL);
pub(super) const LOOK: Look = Look {
    name: Text::new(FaceId::Regular, 12.0, WHITE).left(),
    around: GROUND,
    edge: 1.0,
};
/// The lines of the first box.
pub(super) const WAYPOINT: Places = Places {
    left: TEXT_X,
    ident: 102.3,
    whole: 94.0,
    name: Some(([TEXT_X, 131.8], 246.0)),
    city: Some(([TEXT_X, 161.8], 246.0)),
    sign: pt(SIGN_X, 102.3),
    letters: (VALUE.coloured(CYAN), [14.5, 24.0]),
};

/// Draws the page.
pub(super) fn draw(canvas: &mut Canvas<'_>, page: &WaypointPage, units: Units) {
    canvas.layer(LayerId::Annunciation);
    canvas.fill(FIELD, GROUND);
    let (name, foot) = match page.sort {
        Sort::Airport => ("Airport", airport::FIRST_FOOT),
        Sort::Intersection => ("Intersection", 123.0),
        Sort::Ndb => ("NDB", navaid::FIRST_FOOT),
        Sort::Vor => ("VOR", navaid::FIRST_FOOT),
        Sort::VisualPoint => ("VRP", 152.9),
    };
    boxed(canvas, name, [79.3, foot]);
    let shown = page.waypoint.as_ref();
    let places = match page.sort {
        Sort::Airport | Sort::Ndb | Sort::Vor => WAYPOINT,
        Sort::VisualPoint => Places {
            city: None,
            ..WAYPOINT
        },
        Sort::Intersection => Places {
            name: None,
            city: None,
            ..WAYPOINT
        },
    };
    let is_elsewhere = page.is_dark || page.cursor != Some(Cursor::Waypoint);
    plan_window::waypoint(canvas, &places, &page.search, is_elsewhere, shown);
    match page.sort {
        Sort::Airport => airport::draw(canvas, page, units),
        Sort::Intersection => intersection(canvas, shown, page.facts.as_ref(), units),
        Sort::VisualPoint => visual_point(canvas, shown, page.way, units),
        Sort::Ndb | Sort::Vor => navaid::draw(canvas, page, units),
    }
}

/// A box with this name, from its upper to its lower edge.
pub(super) fn boxed(canvas: &mut Canvas<'_>, name: &str, [top, foot]: [f32; 2]) {
    let whole = Rect::new(BOX_X, top, BOX_WIDTH, foot - top);
    named_box::draw_in(canvas, &LOOK, name, NAME_X, whole);
}

/// The region, and the latitude and the longitude below it.
fn lies(
    canvas: &mut Canvas<'_>,
    waypoint: Option<&Waypoint>,
    [region, lat, lon]: [f32; 3],
    units: Units,
) {
    if let Some(waypoint) = waypoint {
        let end = pt(TEXT_X, region);
        canvas.text_within(end, VALUE.left(), RIGHT_END - TEXT_X, &waypoint.region);
    }
    let ends = [lat, lon].map(|y| pt(PLACE_X, y));
    let at = waypoint.map(|waypoint| waypoint.at);
    place::draw(canvas, ends, VALUE, (at, units.position));
}

/// The intersection, and the VOR that is nearest to it.
fn intersection(
    canvas: &mut Canvas<'_>,
    shown: Option<&Waypoint>,
    facts: Option<&Facts>,
    units: Units,
) {
    boxed(canvas, "Information", [146.9, 251.2]);
    lies(canvas, shown, [170.7, 201.0, 225.1], units);
    boxed(canvas, "Nearest VOR", [275.0, 380.0]);
    let nearest = match facts {
        Some(Facts::Intersection(nearest)) => nearest.as_ref(),
        _ => None,
    };
    let way = nearest.map(|nearest| nearest.way).unwrap_or_default();
    // A radial counts from the north of its station whatever the display goes by: 02177-03b#s1-4-display-units
    // does not name it.
    let way = (Placed::Measured(way), North::Magnetic);
    named_way(canvas, "RAD", [328.7, 359.4], way);
    if let Some(Beside { waypoint, .. }) = nearest {
        canvas.text(pt(TEXT_X, 298.8), VALUE.left(), waypoint.ident.as_str());
        waypoint_sign::draw(canvas, pt(831.0, 298.8), &waypoint.sign());
    }
}

/// The visual reporting point, and the way to it.
fn visual_point(
    canvas: &mut Canvas<'_>,
    shown: Option<&Waypoint>,
    way: Placed<Ahead>,
    units: Units,
) {
    boxed(canvas, "Information", [178.2, 331.6]);
    lies(canvas, shown, [199.7, 290.2, 314.3], units);
    named_way(canvas, "BRG", [230.9, 260.6], (way, units.north));
}

/// A direction and a distance, each with its name before it.
fn named_way(
    canvas: &mut Canvas<'_>,
    name: &str,
    [first, second]: [f32; 2],
    (way, north): (Placed<Ahead>, North),
) {
    for (y, name) in [(first, name), (second, "DIS")] {
        canvas.text(pt(TEXT_X, y), WORD.left(), name);
    }
    let (way, colour) = placed::coloured(way, WHITE);
    let [value, unit] = [VALUE, UNIT].map(|text| text.coloured(colour));
    let [degrees, nm] = plan_window::written_way(&way);
    let from = [(value, degrees.as_str()), (unit, direction::letter(north))];
    canvas.runs(pt(VALUE_END, first), Align::Right, &from);
    let end = pt(VALUE_END, second);
    canvas.runs(end, Align::Right, &[(value, &nm), (unit, "NM")]);
}

/// A frequency in its frame, or whatever stands in place of one.
pub(super) fn framed(canvas: &mut Canvas<'_>, frame: Rect, word: &str, is_lit: bool) {
    canvas.rounded(frame, 9.5, is_lit.then_some(CYAN), None);
    box_edge::draw(canvas, frame, 9.5, 1.0);
    let colour = if is_lit { BLACK } else { WHITE };
    canvas.text(frame.centre(), FREQUENCY.coloured(colour), word);
}

const FREQUENCY: Text = VALUE.sized(12.5);

#[cfg(test)]
mod tests;
