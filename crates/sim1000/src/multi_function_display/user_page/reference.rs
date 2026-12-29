// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The kind of the reference of a waypoint, and the box with that.
//!
//! The line of the one waypoint and the heads above it are measured in 02177-03b#fig-5-34; 02177-00b#fig-5-40, with a
//! longer distance, shows that the figures stand in the middle below the heads. That a second line stands as far below, and that the head of the distances is there with a distance alone, is assumed.

use avionics_base::memory::Ident;
use sim_glass::{Align, Canvas, Text, pt};
use sim1000_avionics::setup::PositionFormat;
use sim1000_avionics::user_page::{Cursor, Field, Form, UserPage};
use sim1000_avionics::user_points::{Radial, ReferenceKind};

use super::super::waypoint_page::{PLACE_X, RIGHT_END, UNIT};
use super::{FIELD_VALUE, NO_IDENT, ROOM, TEXT_X, TYPE_Y, VALUE, WORD, ground};
use crate::colours::CYAN;
use crate::{entry, place};

/// The line of the heads, and those of the waypoints.
const HEADS_Y: f32 = 306.9;
const LINES_Y: [f32; 2] = [336.1, 365.3];
/// The middle of the two heads, and of what stands below them.
const HEADS_X: [f32; 2] = [887.1, 977.3];
/// The middle of the number of a waypoint, and the left end of its name.
const NUMBER_X: f32 = 755.7;
const IDENT_X: f32 = 771.7;
/// How wide the name can be before its radial, with a radial of three figures and one behind the point.
const IDENT_ROOM: f32 = 80.0;
/// Where the figures end at the most, as far from the edge of the box as in the figure.
const FIGURES_END: f32 = 1014.0;
/// The latitude and the longitude.
const PLACE_Y: [f32; 2] = [303.9, 328.0];

/// The name of the box.
pub(super) fn name(shown: &UserPage) -> &'static str {
    match shown.form.map(|form| form.kind) {
        Some(ReferenceKind::Distance | ReferenceKind::Radials) => "Reference Waypoints",
        Some(ReferenceKind::Place) | None => "Information",
    }
}

/// Draws the field with the kind, and what stands in the box.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &UserPage, format: PositionFormat) {
    canvas.text(pt(TEXT_X, TYPE_Y), WORD.left(), "Waypoint Type");
    let cursor = shown.cursor.as_ref();
    let is_lit = |field| cursor.is_some_and(|cursor| !cursor.is_dark && cursor.field == field);
    let kind = match shown.form.map(|form| form.kind) {
        Some(ReferenceKind::Radials) => "RAD/RAD",
        Some(ReferenceKind::Distance) => "RAD/DIS",
        Some(ReferenceKind::Place) => "LAT/LON",
        None => "_______",
    };
    let wide = canvas.width(VALUE, kind);
    let left = pt(RIGHT_END - wide, TYPE_Y);
    let colour = ground(canvas, left, wide, is_lit(Field::Kind));
    canvas.text(pt(RIGHT_END, TYPE_Y), VALUE.coloured(colour).right(), kind);
    let Some(form) = &shown.form else {
        let ends = PLACE_Y.map(|y| pt(PLACE_X, y));
        place::draw(canvas, ends, FIELD_VALUE, (None, format));
        return;
    };
    let rows = match form.kind {
        ReferenceKind::Place => {
            lies(canvas, form, cursor, format);
            return;
        }
        ReferenceKind::Distance => 1,
        ReferenceKind::Radials => 2,
    };
    let [radial, distance] = HEADS_X;
    canvas.text(pt(radial, HEADS_Y), WORD, "RAD");
    for (which, (y, from)) in LINES_Y
        .into_iter()
        .zip(&form.radials)
        .take(rows)
        .enumerate()
    {
        let number = (which + 1).to_string();
        canvas.text(pt(NUMBER_X, y), WORD, &number);
        let ident = from.as_ref().map(|from| from.ident);
        let name = ident.as_ref().map_or(NO_IDENT, Ident::as_str);
        let wide = canvas.width(VALUE, name).min(IDENT_ROOM);
        let at = pt(IDENT_X, y);
        let colour = ground(canvas, at, wide, is_lit(Field::Station(which)));
        canvas.text_within(at, VALUE.coloured(colour).left(), IDENT_ROOM, name);
        let degrees = from.as_ref().map(Radial::written_tenths);
        figures(
            canvas,
            [radial, y],
            (degrees, (VALUE, "\u{b0}")),
            (cursor, Field::Radial(which)),
        );
    }
    if form.kind == ReferenceKind::Distance {
        canvas.text(pt(distance, HEADS_Y), WORD, "DIS");
        let [y, _] = LINES_Y;
        let far = (form.distance, (UNIT, "NM"));
        figures(canvas, [distance, y], far, (cursor, Field::Distance));
    }
}

/// So many tenths with their unit, or what is entered there, with the middle of both in this place if there is room.
fn figures(
    canvas: &mut Canvas<'_>,
    [middle, y]: [f32; 2],
    (tenths, (style, unit)): (Option<u16>, (Text, &str)),
    (cursor, field): (Option<&Cursor>, Field),
) {
    let here = cursor.filter(|cursor| cursor.field == field);
    let wide = canvas.width(style, unit);
    if let Some((cursor, entry)) = here.and_then(|cursor| Some((cursor, cursor.number?))) {
        let mut letters = entry::letters(&entry, cursor.is_dark);
        letters.insert(letters.len().saturating_sub(1), ('.', false));
        let words: String = letters.iter().map(|(letter, _)| letter).collect();
        let long = canvas.width(VALUE, &words);
        let end = (middle + (long + wide) / 2.0).min(FIGURES_END);
        canvas.text(pt(end, y), style.coloured(CYAN).right(), unit);
        let [_, high] = ROOM;
        entry::draw_letters(canvas, [end - wide, y], (VALUE, high), letters);
        return;
    }
    // A radial has all its figures, and a distance no noughts before it.
    let digits = if field == Field::Distance { 1 } else { 3 };
    let words = tenths.map_or_else(
        || "___._".to_owned(),
        |tenths| format!("{:0digits$}.{}", tenths / 10, tenths % 10),
    );
    let long = canvas.width(VALUE, &words);
    let end = (middle + (long + wide) / 2.0).min(FIGURES_END);
    let left = end - wide - long;
    let is_lit = here.is_some_and(|cursor| !cursor.is_dark);
    let colour = ground(canvas, pt(left, y), long, is_lit);
    let runs = [
        (VALUE.coloured(colour), words.as_str()),
        (style.coloured(CYAN), unit),
    ];
    canvas.runs(pt(left, y), Align::Left, &runs);
}

/// The latitude and the longitude.
fn lies(canvas: &mut Canvas<'_>, form: &Form, cursor: Option<&Cursor>, format: PositionFormat) {
    let fields = [
        (Field::Latitude, ['N', 'S']),
        (Field::Longitude, ['E', 'W']),
    ];
    let [_, high] = ROOM;
    for (y, (field, sides)) in PLACE_Y.into_iter().zip(fields) {
        let at = pt(PLACE_X, y);
        let here = cursor.filter(|cursor| cursor.field == field);
        if let Some((cursor, entry)) = here.and_then(|cursor| Some((cursor, cursor.number?))) {
            place::draw_entry(
                canvas,
                at,
                (VALUE, high),
                (&entry, cursor.is_dark),
                (sides, format),
            );
            continue;
        }
        let is_lit = here.is_some_and(|cursor| !cursor.is_dark);
        let field = (field == Field::Longitude, is_lit);
        place::draw_field(canvas, at, (VALUE, high), (form.at, format), field);
    }
}

#[cfg(test)]
mod tests;
