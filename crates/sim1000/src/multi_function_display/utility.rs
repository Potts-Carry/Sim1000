// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the timers and the statistics of the trip.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-1-18, scaled so that its title and its softkeys
//! lie where they do here, to about a unit.

use sim_glass::{Align, Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::utility::{Cursor, Entry, Field, UtilityPage, direction, figures};

use super::{engine_strip, title};
use crate::colours::{BLACK, CYAN, LABEL, WHITE};
use crate::screen::SCREEN;
use crate::softkeys;

const TOP: f32 = title::FIELD.y + title::FIELD.h;
const LEFT: f32 = engine_strip::FIELD.x + engine_strip::FIELD.w;
mod scheduler;

/// The page.
pub(super) const FIELD: Rect = Rect::new(LEFT, TOP, SCREEN.w - LEFT, softkeys::FIELD.y - TOP);

/// The left edge of the boxes and their width, and where their names, their labels and their values stand.
const BOX_X: f32 = 175.0;
const BOX_WIDTH: f32 = 400.0;
const NAME_X: f32 = 198.0;
const LABEL_X: f32 = 184.6;
const VALUE_X: f32 = 566.5;
/// The upper and the lower edge of each box.
const TIMERS: [f32; 2] = [80.6, 213.9];
const TRIP: [f32; 2] = [237.4, 371.5];
/// The first line in each box, and how far the next one is.
const FIRST_TIMER: f32 = 104.5;
const FIRST_OF_TRIP: f32 = 262.1;
const PITCH: f32 = 29.8;
/// The middle of what stands before the times: the direction, the button, and when a count begins.
const COUNTS_X: f32 = 343.7;
const BUTTON: Rect = Rect::new(369.4, FIRST_TIMER - 13.7, 103.5, 27.4);
const BEGINS_X: f32 = 383.0;
/// The room of each character of a time.
const CELL: f32 = 10.0;

const GROUND: Rgba8 = Rgba8::rgb(54, 58, 60);
const BOX_GROUND: Rgba8 = Rgba8::rgb(38, 42, 45);
const EDGE: Rgba8 = Rgba8::rgb(110, 124, 132);

const NAME: Text = Text::new(FaceId::Regular, 11.0, WHITE).left();
const WORD: Text = Text::new(FaceId::Regular, 11.0, LABEL).left();
const VALUE: Text = Text::new(FaceId::Regular, 12.0, WHITE);
const UNIT: Text = VALUE.sized(9.0);

/// Draws the page.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &UtilityPage) {
    canvas.layer(LayerId::Annunciation);
    canvas.fill(FIELD, GROUND);
    named_box(canvas, "Timers", BOX_X, TIMERS);
    timers(canvas, shown);
    named_box(canvas, "Trip Statistics", BOX_X, TRIP);
    let rows = [
        ("Odometer", Some(shown.odometer), "NM"),
        ("Trip Odometer", Some(shown.trip), "NM"),
        ("Trip Average GS", shown.average, "KT"),
        ("Maximum GS", Some(shown.maximum), "KT"),
    ];
    let mut y = FIRST_OF_TRIP;
    for (label, value, unit) in rows {
        canvas.text(pt(LABEL_X, y), WORD, label);
        let value = value.map_or_else(|| String::from("____"), |value| format!("{value:.1}"));
        with_unit(canvas, y, &value, unit);
        y += PITCH;
    }
    scheduler::draw(canvas, shown);
}

/// A box with its name in its upper edge.
fn named_box(canvas: &mut Canvas<'_>, name: &str, left: f32, [top, foot]: [f32; 2]) {
    let x = left + NAME_X - BOX_X;
    let whole = Rect::new(left, top, BOX_WIDTH, foot - top);
    canvas.rounded(whole, 6.0, Some(BOX_GROUND), Some((1.5, EDGE)));
    let wide = canvas.width(NAME, name);
    canvas.fill(Rect::new(x - 3.0, top - 7.0, wide + 6.0, 8.0), GROUND);
    canvas.fill(Rect::new(x - 3.0, top + 1.0, wide + 6.0, 6.0), BOX_GROUND);
    canvas.text(pt(x, top), NAME, name);
}

/// A value at the right edge with its unit behind it.
fn with_unit(canvas: &mut Canvas<'_>, y: f32, value: &str, unit: &str) {
    let runs = [(VALUE, value), (UNIT, unit)];
    canvas.runs(pt(VALUE_X, y), Align::Right, &runs);
}

fn timers(canvas: &mut Canvas<'_>, shown: &UtilityPage) {
    let cursor = shown.cursor;
    let at = |field| cursor.filter(|cursor| cursor.field == field);
    let entered = |field| at(field).and_then(|cursor| cursor.entry);
    let [generic, flight, departure] = [0.0, 1.0, 2.0].map(|line| FIRST_TIMER + PITCH * line);

    canvas.text(pt(LABEL_X, generic), WORD, "Generic");
    let counts = match entered(Field::Counts) {
        Some(Entry::Counts(counts)) => counts,
        _ => shown.generic.counts,
    };
    choice(
        canvas,
        [COUNTS_X, generic],
        direction(counts),
        at(Field::Counts),
    );
    canvas.rounded(BUTTON, 8.0, None, Some((1.0, EDGE)));
    let middle = BUTTON.centre().x;
    let button = shown.generic.button.name();
    match at(Field::Button) {
        Some(cursor) => choice(canvas, [middle, generic], button, Some(cursor)),
        None => canvas.text(pt(middle, generic), VALUE, button),
    }
    match entered(Field::Time) {
        Some(Entry::Time(entered, place)) => {
            let cursor = at(Field::Time).map(|cursor| (cursor, Some(place)));
            time(canvas, generic, entered, CYAN, cursor);
        }
        _ => {
            let cursor = at(Field::Time).map(|cursor| (cursor, None));
            time(canvas, generic, figures(shown.generic.time), CYAN, cursor);
        }
    }

    canvas.text(pt(LABEL_X, flight), WORD, "Flight");
    canvas.text(pt(LABEL_X, departure), WORD, "Departure Time");
    let (begins, passed) = shown.flight;
    let (departs, seconds) = shown.departure;
    for (y, field, is) in [
        (flight, Field::Flight, begins),
        (departure, Field::Departure, departs),
    ] {
        let begins = match entered(field) {
            Some(Entry::Begins(chosen)) => chosen,
            _ => is,
        };
        choice(canvas, [BEGINS_X, y], begins.name(), at(field));
    }
    time(canvas, flight, figures(passed), WHITE, None);
    let of_day = seconds.map_or_else(|| String::from("__:__"), hours_and_minutes);
    with_unit(canvas, departure, &of_day, "UTC");
}

/// The time of day at so many seconds after midnight, without the seconds.
fn hours_and_minutes(seconds: f64) -> String {
    let minutes = (seconds / 60.0).floor();
    let hours = (minutes / 60.0).floor();
    format!("{hours:02.0}:{:02.0}", minutes - hours * 60.0)
}

/// Something that the crew can choose. Under the cursor it is dark on cyan, and in the dark half of the
/// flashing as it is without.
fn choice(canvas: &mut Canvas<'_>, [x, y]: [f32; 2], word: &str, cursor: Option<Cursor>) {
    let is_lit = cursor.is_some_and(|cursor| !cursor.is_dark);
    let colour = if is_lit {
        let wide = canvas.width(VALUE, word) + 6.0;
        canvas.fill(Rect::new(x - wide / 2.0, y - 9.5, wide, 19.0), CYAN);
        BLACK
    } else {
        CYAN
    };
    canvas.text(pt(x, y), VALUE.coloured(colour), word);
}

/// A time at the right edge. The cursor stands on one of its six figures or on all of it.
fn time(
    canvas: &mut Canvas<'_>,
    y: f32,
    figures: [u8; 6],
    colour: Rgba8,
    cursor: Option<(Cursor, Option<usize>)>,
) {
    let [a, b, c, d, e, f] = figures;
    let written = format!("{a}{b}:{c}{d}:{e}{f}");
    let first = VALUE_X - CELL * 7.5;
    let lit = cursor.filter(|(cursor, _)| !cursor.is_dark);
    for (place, letter) in written.chars().enumerate() {
        let x = first + CELL * place as f32;
        let is_lit = lit.is_some_and(|(_, at)| {
            // A colon stands before every third figure.
            at.is_none_or(|figure| figure + figure / 2 == place)
        });
        if is_lit {
            canvas.fill(Rect::new(x - CELL / 2.0, y - 9.5, CELL, 19.0), CYAN);
        }
        let colour = if is_lit { BLACK } else { colour };
        canvas.text(
            pt(x, y),
            VALUE.coloured(colour),
            letter.encode_utf8(&mut [0; 4]),
        );
    }
}

#[cfg(test)]
mod tests;
