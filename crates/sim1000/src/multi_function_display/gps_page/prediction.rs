// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The box that asks whether a receiver will vouch for its place at another time.
//!
//! Places and sizes are derived: measured in the picture of 02177-03b#s1-3-predicting-raim-availability-at-a-selected-waypoint.
//! How the cursor looks there and what is entered, no source shows: assumed, as on the other pages.

use sim_glass::{Align, Canvas, Rect, Text, pt};
use sim1000_avionics::gps_page::{Entry, Field, GpsPage, Prediction, Verdict};
use sim1000_avionics::trip_page::End;

use super::{FIRST_SERVICE, LIT, NAME_IN, SERVICES, UNIT, VALUE, VALUE_IN, WORD};
use crate::clock;
use crate::colours::{BLACK, CYAN, WHITE};
use crate::entry;
use crate::multi_function_display::named_box;

/// The first line, and from one to the next.
const FIRST: f32 = FIRST_SERVICE - 10.0;
const PITCH: f32 = 29.5;
const LABEL_IN: f32 = 8.0;
/// The button: where its middle is, how high it is, and how much wider than its words.
const BUTTON: [f32; 2] = [872.5, 382.0];
const BUTTON_HIGH: f32 = 24.0;
const BESIDE: f32 = 8.0;
/// The letters of a name that is entered.
const LETTERS: f32 = 6.0;

/// Draws it in the place of the services.
pub(super) fn draw(canvas: &mut Canvas<'_>, page: &GpsPage, of: &Prediction) {
    named_box::draw(canvas, "RAIM Prediction", SERVICES.x + NAME_IN, SERVICES);
    let labels = ["Waypoint", "ARV Time", "ARV Date"];
    for (label, y) in labels.into_iter().zip(lines()) {
        canvas.text(pt(SERVICES.x + LABEL_IN, y), WORD, label);
    }
    let [waypoint_y, time_y, date_y] = lines();
    let at = |field| At {
        is_lit: !page.is_dark && of.cursor.is_some_and(|(at, _)| at == field),
        entry: of.cursor.map_or(Entry::Nothing, |(_, entry)| entry),
    };
    waypoint(canvas, waypoint_y, of.waypoint, at(Field::Waypoint));
    time(canvas, time_y, page, (of, at(Field::Time)));
    date(canvas, date_y, of, at(Field::Date));
    button(canvas, of.verdict, at(Field::Compute).is_lit);
}

fn lines() -> [f32; 3] {
    [0.0, 1.0, 2.0].map(|line| FIRST + PITCH * line)
}

/// What the cursor does on a field: whether it lights it now, and what is entered where it stands.
#[derive(Clone, Copy)]
struct At {
    is_lit: bool,
    entry: Entry,
}

fn waypoint(canvas: &mut Canvas<'_>, y: f32, end: End, at: At) {
    let right = SERVICES.x + VALUE_IN;
    if let Entry::Name(name) = at.entry {
        let left = right - LETTERS * entry::ROOM[0];
        entry::draw(canvas, [left, y], (VALUE, entry::ROOM), name, !at.is_lit);
        return;
    }
    let name = match &end {
        End::Unknown => "______",
        End::Here => "P.POS",
        End::Waypoint(ident) => ident,
    };
    pieces(canvas, y, &[(VALUE, name, at.is_lit)]);
}

/// The hours and the minutes. What is entered of them is lit alone.
fn time(canvas: &mut Canvas<'_>, y: f32, page: &GpsPage, (of, at): (&Prediction, At)) {
    let (time, place) = match at.entry {
        Entry::Clock([hours, minutes], place) => {
            let minutes = u64::from(hours) * 60 + u64::from(minutes);
            let time = std::time::Duration::from_secs(minutes * 60);
            (Some(time), Some(place))
        }
        _ => (of.time, None),
    };
    let written = time.map(|time| clock::minutes(time, page.format));
    let (figures, half) = written.unwrap_or_else(|| ("__:__".to_owned(), ""));
    let unit = format!("{half}{}", clock::name(page.format));
    let (hours, minutes) = figures.split_once(':').unwrap_or((&figures, ""));
    let is = |one| at.is_lit && place.is_none_or(|place| place == one);
    let whole = at.is_lit && place.is_none();
    let all = [
        (VALUE, hours, is(0)),
        (VALUE, ":", whole),
        (VALUE, minutes, is(1)),
        (UNIT, unit.as_str(), whole),
    ];
    pieces(canvas, y, &all);
}

fn date(canvas: &mut Canvas<'_>, y: f32, of: &Prediction, at: At) {
    let (date, place) = match at.entry {
        Entry::Day(day, place) => (Some(day), Some(place)),
        _ => (of.date, None),
    };
    let [day, month, year] = clock::date(date);
    let is = |one| at.is_lit && place.is_none_or(|place| place == one);
    let whole = at.is_lit && place.is_none();
    let all = [
        (VALUE, day.as_str(), is(0)),
        (VALUE, "-", whole),
        (VALUE, month.as_str(), is(1)),
        (VALUE, "-", whole),
        (VALUE, year.as_str(), is(2)),
    ];
    pieces(canvas, y, &all);
}

/// Draws pieces of a value one behind the other, up to the edge of the box. Those that are lit are dark on cyan.
fn pieces(canvas: &mut Canvas<'_>, y: f32, pieces: &[(Text, &str, bool)]) {
    let mut right = SERVICES.x + VALUE_IN;
    for (style, words, is_lit) in pieces.iter().rev() {
        let wide = canvas.width(*style, words);
        let left = right - wide;
        if *is_lit {
            canvas.fill(Rect::new(left, y - LIT / 2.0, wide, LIT), CYAN);
        }
        let colour = if *is_lit { BLACK } else { CYAN };
        // A smaller unit stands on the foot of the figures.
        let runs = [(VALUE, ""), (style.coloured(colour), *words)];
        canvas.runs(pt(right, y), Align::Right, &runs);
        right = left;
    }
}

fn button(canvas: &mut Canvas<'_>, verdict: Verdict, is_lit: bool) {
    let [x, y] = BUTTON;
    let words = verdict.name();
    let wide = canvas.width(VALUE, words) + 2.0 * BESIDE;
    let edge = Rect::new(x - wide / 2.0, y - BUTTON_HIGH / 2.0, wide, BUTTON_HIGH);
    let colour = if is_lit { BLACK } else { WHITE };
    canvas.rounded(edge, 9.0, is_lit.then_some(CYAN), Some((1.0, WHITE)));
    canvas.text(pt(x, y), VALUE.coloured(colour), words);
}

#[cfg(test)]
mod tests;
