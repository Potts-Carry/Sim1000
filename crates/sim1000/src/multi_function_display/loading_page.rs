// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page on which a departure, an arrival or an approach is chosen, beside the map.
//!
//! Its places and sizes are derived: measured in 02177-03b#fig-5-68 and, with an approach, in #fig-5-74, to about
//! one unit.
//!
//! Not here yet: the preview on the map, the channel of an approach, whose box is empty, who may land at the airport,
//! and the arrows beside the minimum altitude.

use avionics_base::navdata::ProcedureKind;
use sim_glass::{Align, Canvas, LayerId, Rect, Text, pt};
use sim1000_avionics::procedure_loading::{Cursor, LoadingPage, PageMinimum, SequenceLine, steps};
use sim1000_avionics::setup::North;

use super::named_box::{self, GROUND};
use super::waypoint_page::navaid::of_a_range;
use super::waypoint_page::{
    BOX_WIDTH, BOX_X, FIELD, LOOK, NAME_X, TEXT_X, UNIT, VALUE, WAYPOINT, framed,
};
use super::waypoint_window::ASKED;
use crate::colours::{BLACK, CYAN, LABEL, WHITE};
use crate::direct_to::button;
use crate::procedure_loading::{self as loading, Letters, ListPlaces, figures, heading, value};
use crate::scroll_bar::{self, Bar};
use crate::{direction, plan_list, plan_window, question};

const LETTERS: Letters = [VALUE.left(), UNIT.left()];
const RIGHT: f32 = 1007.0;
/// How high the ground under the cursor is.
const LIT: f32 = 23.0;
const PITCH: f32 = 29.8;
/// So far a course stays from the length of its leg at least. Basis: assumed.
const BESIDE: f32 = 10.0;

/// What stands below the box of the airport: each box with its upper and its lower edge.
struct Places {
    title: [f32; 2],
    /// The runway and the transition, in the order in which they are chosen.
    others: &'static [(Cursor, &'static str, [f32; 2])],
    sequence: [f32; 2],
    button: f32,
}

const TITLE: [f32; 2] = [206.3, 249.3];
const SECOND: [f32; 2] = [274.7, 317.7];
const THIRD: [f32; 2] = [342.5, 386.0];
const DEPARTURE: Places = Places {
    title: TITLE,
    others: &[
        (Cursor::Runway, "Runway", SECOND),
        (Cursor::Transition, "Transition", THIRD),
    ],
    sequence: [410.3, 633.0],
    button: 661.3,
};
const ARRIVAL: Places = Places {
    others: &[
        (Cursor::Transition, "Transition", SECOND),
        (Cursor::Runway, "Runway", THIRD),
    ],
    ..DEPARTURE
};
const APPROACH: Places = Places {
    title: [265.4, 307.0],
    others: &[(Cursor::Transition, "Transition", [328.4, 368.7])],
    sequence: [546.5, 679.4],
    button: 698.1,
};
const CHANNEL: [f32; 2] = [203.0, 243.2];
const MINIMUMS: [f32; 2] = [391.5, 462.0];
const MINIMUM_Y: [f32; 2] = [414.3, 444.5];
const FREQUENCY: [f32; 2] = [484.1, 525.0];
/// The question with buttons.
const WITH_BUTTONS: Rect = {
    let [w, h] = question::WITH_BUTTONS;
    Rect::new(727.0, 323.0, w, h)
};
const FRAME: Rect = Rect::new(923.0, 499.0, 84.0, 25.0);

fn boxed(canvas: &mut Canvas<'_>, name: &str, [top, foot]: [f32; 2]) {
    let whole = Rect::new(BOX_X, top, BOX_WIDTH, foot - top);
    named_box::draw_in(canvas, &LOOK, name, NAME_X, whole);
}

/// The line in a box that has one.
fn line([top, foot]: [f32; 2]) -> Rect {
    let middle = (top + foot) / 2.0 + 2.0;
    Rect::new(TEXT_X - 2.0, middle - LIT / 2.0, 246.0, LIT)
}

/// Its field. What is asked reaches beyond the page to the left.
pub(super) fn field(page: &LoadingPage) -> Rect {
    let left = if page.over.is_some() {
        ASKED.x
    } else {
        FIELD.x
    };
    let left = left.min(FIELD.x);
    Rect::new(left, FIELD.y, FIELD.right() - left, FIELD.h)
}

/// Draws the page.
pub(super) fn draw(canvas: &mut Canvas<'_>, page: &LoadingPage, north: North) {
    canvas.layer(LayerId::Annunciation);
    canvas.fill(FIELD, GROUND);
    boxed(canvas, "Airport", [79.3, 181.5]);
    let is_elsewhere = page.is_dark || page.cursor != Cursor::Airport || !page.has_cursor;
    let airport = page.airport.as_ref().map(|found| &found.waypoint);
    plan_window::waypoint(canvas, &WAYPOINT, &page.search, is_elsewhere, airport);
    let places = match page.kind {
        ProcedureKind::Departure => &DEPARTURE,
        ProcedureKind::Arrival => &ARRIVAL,
        ProcedureKind::Approach => &APPROACH,
    };
    boxed(canvas, heading(page.kind), places.title);
    value(canvas, line(places.title), LETTERS, (page, Cursor::Title));
    for (cursor, name, ends) in places.others {
        boxed(canvas, name, *ends);
        value(canvas, line(*ends), LETTERS, (page, *cursor));
    }
    if page.kind == ProcedureKind::Approach {
        of_an_approach(canvas, page);
    }
    sequence(canvas, places, page, north);
    if !page.is_viewed {
        buttons(canvas, places.button, page);
    }
    if let Some(list) = &page.list {
        let mut others = places.others.iter();
        let below = others
            .find(|(cursor, ..)| *cursor == page.cursor)
            .map_or(places.title, |(.., ends)| *ends)[1];
        let open = ListPlaces {
            corner: pt(BOX_X + 18.0, below + 2.0),
            pitch: 26.1,
            wide: [80.0, 238.0],
            letters: LETTERS,
        };
        loading::list(canvas, &open, (list, page.kind));
    }
    if let Some(over) = page.over {
        loading::over(canvas, [ASKED, WITH_BUTTONS], over);
    }
}

/// The boxes that only an approach has. That those of the channel are lines follows from the database.
fn of_an_approach(canvas: &mut Canvas<'_>, page: &LoadingPage) {
    let [large, small] = LETTERS;
    let name = small.coloured(LABEL);
    boxed(canvas, "Approach Channel", CHANNEL);
    let y = line(CHANNEL).centre().y;
    canvas.text(pt(TEXT_X, y), name, "Channel");
    canvas.text(pt(827.0, y), large.coloured(CYAN), "_____");
    canvas.text(pt(920.0, y), name, "ID");
    canvas.text(pt(955.0, y), large, "____");
    boxed(canvas, "Minimums", MINIMUMS);
    if let Some(its) = &page.minimum {
        minimums(canvas, its, page.cursor);
    }
    boxed(canvas, "Primary Frequency", FREQUENCY);
    let y = line(FREQUENCY).centre().y;
    let radio = page.frequency.as_ref();
    let (name, khz) = radio.map_or_else(
        || (loading::NOTHING, "___.__".to_owned()),
        |(name, khz)| (name.as_str(), of_a_range(*khz)),
    );
    canvas.text_within(pt(TEXT_X, y), large, 160.0, name);
    framed(canvas, FRAME, &khz, false);
}

/// Whether there is a minimum altitude, how high it is, and what the air at the airport makes of it.
fn minimums(canvas: &mut Canvas<'_>, its: &PageMinimum, cursor: Cursor) {
    let [first, second] = MINIMUM_Y;
    let [large, small] = LETTERS;
    let cyan: Letters = LETTERS.map(|text| text.coloured(CYAN));
    let (word, feet) = loading::minimum(its);
    let is_lit = cursor == Cursor::Minimum;
    let wide = canvas.width(large, word);
    if is_lit {
        canvas.fill(
            Rect::new(TEXT_X - 2.0, first - LIT / 2.0, wide + 4.0, LIT),
            CYAN,
        );
    }
    let colour = if is_lit { BLACK } else { CYAN };
    canvas.text(pt(TEXT_X, first), large.coloured(colour), word);
    let is_lit = cursor == Cursor::MinimumFeet;
    figures(canvas, pt(RIGHT, first), cyan, [&feet, "FT"], is_lit);
    let compensated = its.set.and_then(|set| set.compensated);
    let airport = its.air.map(|air| air.airport);
    let name = airport.map_or_else(
        || "TEMP At ____".to_owned(),
        |airport| format!("TEMP At {}", airport.as_str()),
    );
    canvas.text_within(pt(TEXT_X, second), small.coloured(LABEL), 112.0, &name);
    let air = compensated.and(its.air).and_then(|air| air.celsius);
    let celsius = air.map_or_else(|| "___".to_owned(), |celsius| celsius.to_string());
    let is_lit = cursor == Cursor::MinimumCelsius;
    let colours: Letters = if compensated.is_some() { cyan } else { LETTERS };
    figures(
        canvas,
        pt(930.0, second),
        colours,
        [&celsius, "\u{b0}C"],
        is_lit,
    );
    let feet = compensated.and_then(|compensated| compensated.feet);
    let feet = feet.map_or_else(|| "_____".to_owned(), |feet| feet.to_string());
    figures(canvas, pt(RIGHT, second), LETTERS, [&feet, "FT"], false);
}

/// The legs in sight.
fn sequence(canvas: &mut Canvas<'_>, places: &Places, page: &LoadingPage, north: North) {
    boxed(canvas, "Sequence", places.sequence);
    let [top, foot] = places.sequence;
    let mut y = top + 23.5;
    let its = &page.sequence;
    let steps = steps(page.kind);
    for (place, line) in its.lines.iter().flatten().take(steps).enumerate() {
        // Which part of the box is lit under the cursor is assumed.
        let is_here = page.has_cursor && page.cursor == Cursor::Sequence;
        let is_lit = is_here && its.above + place == its.selected;
        step(canvas, y, (line, is_lit), north);
        y += PITCH;
    }
    let bar = Bar {
        x: 1013.0,
        ends: [top + 14.0, foot - 10.0],
        thumb: [4.0, 10.0],
    };
    scroll_bar::draw(canvas, &bar, [its.above, steps, its.all]);
}

/// A leg with its course or heading and its length.
fn step(canvas: &mut Canvas<'_>, y: f32, (line, is_lit): (&SequenceLine, bool), north: North) {
    let [large, small]: Letters = LETTERS;
    let (word, unit, role) = loading::leg(&line.name);
    if is_lit {
        let wide = canvas.width(large, &word) + canvas.width(small, unit) + 4.0;
        canvas.fill(Rect::new(TEXT_X - 2.0, y - LIT / 2.0, wide, LIT), CYAN);
    }
    let cyan = |text: Text| text.coloured(if is_lit { BLACK } else { CYAN });
    let runs = [
        (cyan(large), word.as_str()),
        (cyan(small), unit),
        (large.coloured(WHITE), role),
    ];
    canvas.runs(pt(TEXT_X, y), Align::Left, &runs);
    // Places of the figures, in which every leg is shorter than ten miles.
    let mut course_x = 939.0;
    if let Some(nm) = line.distance_nm {
        let far = plan_list::distance(nm);
        let runs = [(large, far.as_str()), (small, "NM")];
        canvas.runs(pt(RIGHT, y), Align::Right, &runs);
        let wide: f32 = runs
            .iter()
            .map(|(text, word)| canvas.width(*text, word))
            .sum();
        course_x = (RIGHT - wide - BESIDE).min(course_x);
    }
    if let Some(course) = line.course {
        let word = if line.name.is_heading { "hdg " } else { "" };
        let course = format!("{word}{course:03}\u{b0}");
        let runs = [(large, course.as_str()), (small, direction::letter(north))];
        canvas.runs(pt(course_x, y), Align::Right, &runs);
    }
}

fn buttons(canvas: &mut Canvas<'_>, y: f32, page: &LoadingPage) {
    let letters = VALUE;
    let lit = |cursor| page.cursor == cursor;
    let field = |x: f32, wide: f32| Rect::new(x, y - 12.5, wide, 25.0);
    if page.minimum.is_none() {
        // For a stored plan an approach has one button too.
        button(
            canvas,
            field(842.5, 78.0),
            letters,
            ("Load?", lit(Cursor::Load)),
        );
        return;
    }
    button(
        canvas,
        field(768.0, 78.0),
        letters,
        ("Load?", lit(Cursor::Load)),
    );
    canvas.text(pt(865.0, y), UNIT.coloured(LABEL), "or");
    let activate = ("Activate?", lit(Cursor::Activate));
    button(canvas, field(883.5, 111.0), letters, activate);
}

#[cfg(test)]
mod tests;
