// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the nearest airports, which has five boxes: 02177-03b#fig-5-29.
//!
//! The words for a box to which nothing belongs are assumed.

use avionics_base::navdata::{ApproachGuidance, RunwaySurface};
use sim_glass::{Align, Canvas, Rect, pt};
use sim1000_avionics::nearest_page::{
    APPROACHES, ApproachList, Cursor, FREQUENCIES, NearestPage, Selected, ShownApproach,
};
use sim1000_avionics::setup::North;
use sim1000_avionics::waypoint_page::{AirportFacts, Facts, ShownRunway};

use super::{BAR_X, NOTHING, PITCH, TEXT_X, UNIT, VALUE, boxed, list, said, told};
use crate::colours::{BLACK, CYAN, WHITE};
use crate::multi_function_display::waypoint_page::airport::{draw_ends, draw_frequency, draw_size};
use crate::nearest_words::UNREADABLE;
use crate::plan_window;
use crate::scroll_bar::{self, Bar};

const LIST_FOOT: f32 = 242.2;
/// The sign of an airport is wider than the others.
const SIGN_X: f32 = 872.3;
/// The boxes below the list.
const FACILITY: [f32; 2] = [265.5, 340.6];
const RUNWAYS: [f32; 2] = [364.6, 438.9];
const SENT: [f32; 2] = [462.1, 565.9];
const WAYS: [f32; 2] = [590.7, 725.4];
const FACILITY_Y: [f32; 2] = [289.4, 318.4];
const RUNWAY_Y: [f32; 2] = [387.0, 416.4];
/// The first line of the frequencies and that of the approaches, and from one frequency to the next.
const SENT_Y: f32 = 486.9;
const SENT_PITCH: f32 = 29.6;
const WAYS_Y: f32 = 613.5;
/// The right end of the elevation, and of the surface of the runway. The figure has no surface though its legend
/// names it with the designation: that it stands there is assumed.
const END: f32 = 1006.0;
const BARS: [Bar; 3] = [bar([94.0, 230.0]), bar([476.0, 554.0]), bar([604.0, 713.0])];
/// The room of an approach.
const ROOM: f32 = 250.0;

const fn bar(ends: [f32; 2]) -> Bar {
    Bar {
        x: BAR_X,
        ends,
        thumb: [5.0, 13.0],
    }
}

pub(super) fn draw(canvas: &mut Canvas<'_>, page: &NearestPage, north: North) {
    let [of_list, of_sent, of_ways] = BARS;
    let places = (LIST_FOOT, SIGN_X, &of_list);
    list(canvas, page, "Nearest Airports", places, north);
    let selected = page.selected.as_ref();
    let lit = page.cursor.filter(|_| !page.is_dark);
    facility(canvas, selected);
    for (name, edges) in [
        ("Runways", RUNWAYS),
        ("Frequencies", SENT),
        ("Approaches", WAYS),
    ] {
        boxed(canvas, name, edges);
    }
    let first = [RUNWAY_Y[0], SENT_Y, WAYS_Y];
    let Some(selected) = selected else {
        first.into_iter().for_each(|y| told(canvas, y, NOTHING));
        return;
    };
    if selected.is_unreadable {
        first.into_iter().for_each(|y| told(canvas, y, UNREADABLE));
        return;
    }
    let facts = match &selected.facts {
        Some(Facts::Airport(facts)) => Some(facts),
        _ => None,
    };
    match facts.and_then(|facts| facts.runway.as_ref()) {
        Some(runway) => draw_runway(canvas, runway, lit == Some(Cursor::Runway)),
        None => told(canvas, RUNWAY_Y[0], "No Runways Listed"),
    }
    frequencies(canvas, facts, lit, &of_sent);
    approaches(canvas, selected, lit, &of_ways);
}

/// What the airport is called, in which city it is, and how high it lies.
fn facility(canvas: &mut Canvas<'_>, selected: Option<&Selected>) {
    boxed(canvas, "Information", FACILITY);
    let waypoint = selected.map(|selected| &selected.waypoint);
    let [name, city] = FACILITY_Y;
    said(canvas, name, waypoint.map(|waypoint| &*waypoint.name));
    let feet = waypoint.and_then(|waypoint| waypoint.elevation_ft());
    let feet = feet.map_or_else(|| "____".to_owned(), |feet| format!("{feet:.0}"));
    let runs = [(VALUE, feet.as_str()), (UNIT, "FT")];
    canvas.runs(pt(END, city), Align::Right, &runs);
    let wide = canvas.width(VALUE, &feet) + canvas.width(UNIT, "FT");
    let in_city = waypoint.map(plan_window::written_city);
    let in_city = in_city.filter(|city| !city.is_empty());
    let room = END - wide - 8.0 - TEXT_X;
    let word = in_city.as_deref().unwrap_or(NOTHING);
    canvas.text_within(pt(TEXT_X, city), VALUE.left(), room, word);
}

/// A runway that is not the only one is cyan, as what the crew can change is on every page.
fn draw_runway(canvas: &mut Canvas<'_>, runway: &ShownRunway, is_lit: bool) {
    let [ends, size] = RUNWAY_Y;
    let usual = if runway.all > 1 { CYAN } else { WHITE };
    draw_ends(canvas, ends, runway, is_lit, usual);
    if runway.surface != RunwaySurface::Unknown {
        let surface = format!("{} Surface", runway.surface.word());
        canvas.text(pt(END, ends), VALUE.right(), &surface);
    }
    draw_size(canvas, size, runway);
}

fn frequencies(
    canvas: &mut Canvas<'_>,
    facts: Option<&AirportFacts>,
    lit: Option<Cursor>,
    bar: &Bar,
) {
    let Some(facts) = facts.filter(|facts| facts.all > 0) else {
        told(canvas, SENT_Y, "No Frequencies Listed");
        return;
    };
    let mut y = SENT_Y;
    let lines = facts.frequencies.iter().flatten().take(FREQUENCIES);
    for (line, frequency) in lines.enumerate() {
        let is_lit = lit == Some(Cursor::Frequency(facts.above.saturating_add(line)));
        draw_frequency(canvas, y, frequency, is_lit);
        y += SENT_PITCH;
    }
    scroll_bar::draw(canvas, bar, [facts.above, FREQUENCIES, facts.all]);
}

fn approaches(canvas: &mut Canvas<'_>, selected: &Selected, lit: Option<Cursor>, bar: &Bar) {
    let list = match &selected.approaches {
        None => {
            told(canvas, WAYS_Y, "No Approach Data");
            return;
        }
        Some(ApproachList { all: 0, .. }) => {
            told(canvas, WAYS_Y, "No Approaches Listed");
            return;
        }
        Some(list) => list,
    };
    let mut y = WAYS_Y;
    let ident = selected.waypoint.ident.as_str();
    for (line, approach) in list.lines.iter().flatten().enumerate() {
        let is_lit = lit == Some(Cursor::Approach(list.above.saturating_add(line)));
        draw_approach(canvas, y, ident, approach, is_lit);
        y += PITCH;
    }
    scroll_bar::draw(canvas, bar, [list.above, APPROACHES, list.all]);
}

/// The approach behind the identifier of its airport. One by satellites has small letters that say so, and at its
/// end how it guides.
fn draw_approach(
    canvas: &mut Canvas<'_>,
    y: f32,
    airport: &str,
    approach: &ShownApproach,
    is_lit: bool,
) {
    let level = level(approach.guidance);
    let title = approach.title.as_str();
    let (before, small, behind) = match title.strip_prefix("RNAV").filter(|_| level.is_some()) {
        Some(behind) => ("RNAV", "GPS", behind.trim_start_matches(" (GPS)")),
        None => (title, "", ""),
    };
    let before = format!("{airport}-{before}");
    let behind = match level {
        Some(level) => format!("{behind} {level}"),
        None => behind.to_owned(),
    };
    let colour = if is_lit { BLACK } else { CYAN };
    let [value, unit] = [VALUE, UNIT].map(|text| text.coloured(colour));
    let runs = [(value, before.as_str()), (unit, small), (value, &behind)];
    let wide: f32 = runs
        .iter()
        .map(|(style, word)| canvas.width(*style, word))
        .sum();
    if is_lit {
        let ground = Rect::new(TEXT_X - 1.0, y - 12.0, wide.min(ROOM) + 2.0, 24.0);
        canvas.fill(ground, CYAN);
    }
    canvas.runs(pt(TEXT_X, y), Align::Left, &runs);
}

/// How satellites guide on it, as 02177-03b#fig-5-72 writes it.
const fn level(guidance: ApproachGuidance) -> Option<&'static str> {
    Some(match guidance {
        ApproachGuidance::Lnav => "LNAV",
        ApproachGuidance::LnavPlusV => "LNAV+V",
        ApproachGuidance::LnavVnav => "LNAV/VNAV",
        ApproachGuidance::Lp => "LP",
        ApproachGuidance::LpPlusV => "LP+V",
        ApproachGuidance::Lpv => "LPV",
        ApproachGuidance::Ils
        | ApproachGuidance::Localizer
        | ApproachGuidance::Vor
        | ApproachGuidance::Ndb
        | ApproachGuidance::Visual => return None,
    })
}
