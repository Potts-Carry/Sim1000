// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window in which a waypoint is chosen to fly to direct, as far as both displays have it alike.
//!
//! Not here yet: the hold, whose button does nothing.

use sim_glass::{Align, Canvas, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::direct_to::{CrossingEntry, Cursor, DirectWindow};
use sim1000_avionics::setup::North;

use crate::colours::{BLACK, CYAN, LABEL, WHITE};
use crate::entry::{self, LIT};
use crate::plan_list::altitude;
use crate::{direction, plan_window};

#[cfg(test)]
pub(crate) mod tests;

/// What the window is called.
pub(crate) const TITLE: &str = "Direct To";

/// The edge of a button and its ground, as the timer of the references has them.
/// The edge of a button.
pub(crate) const EDGE: Rgba8 = Rgba8::rgb(114, 138, 150);
const GROUND: Rgba8 = Rgba8::rgb(0, 0, 0);

/// Where a display has what is in the window.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Places {
    pub(crate) waypoint: plan_window::Places,
    /// The names of the lines, with their left ends.
    pub(crate) names: &'static [(Point, &'static str)],
    /// Where the distance before the waypoint ends, so that three figures have room in the window.
    pub(crate) offset: Point,
    /// Where the altitude, the bearing, the distance and the course begin.
    pub(crate) altitude: Point,
    pub(crate) way: [Point; 2],
    pub(crate) course: Point,
    /// The buttons that begin to fly there, and that make a hold.
    pub(crate) buttons: [Rect; 2],
    /// The letters of the values, of units and names, and of the buttons.
    pub(crate) value: Text,
    pub(crate) small: Text,
    pub(crate) button: Text,
}

/// Draws all that stands in the window.
pub(crate) fn draw(canvas: &mut Canvas<'_>, places: &Places, window: &DirectWindow, north: North) {
    let found = window.found.as_ref().map(|found| &found.waypoint);
    // The window of a waypoint has no other field to which its cursor could go.
    let is_dark = window.is_dark || window.lists.is_some() || window.cursor != Cursor::Waypoint;
    plan_window::waypoint(canvas, &places.waypoint, &window.search, is_dark, found);
    for (at, name) in places.names {
        canvas.text(*at, places.small.coloured(LABEL).left(), name);
    }
    crossing(canvas, places, window);
    let [figures, unit] = [places.value, places.small].map(|text| text.coloured(WHITE));
    plan_window::way_to(canvas, places.way, [figures, unit], (window.way, north));
    course(canvas, places, window, north);
    let [activate, hold] = places.buttons;
    let is_here = window.cursor == Cursor::Activate;
    button(canvas, activate, places.button, ("Activate?", is_here));
    let is_hold = window.cursor == Cursor::Hold;
    button(canvas, hold, places.button, ("Hold?", is_hold));
}

/// Draws the altitude at the waypoint and the distance before it. What is entered there looks as it does in the list
/// of a plan, and a field without an entry is dark on cyan under the cursor, which is assumed.
fn crossing(canvas: &mut Canvas<'_>, places: &Places, window: &DirectWindow) {
    let letters = [places.value, places.small];
    let crossing = &window.crossing;
    let is_dark = window.is_dark;
    let is_at = |cursor| window.cursor == cursor && !is_dark;
    let at = places.altitude;
    if let Some(CrossingEntry::Altitude(entry)) = &crossing.entry {
        let end = pt(at.x + altitude::wide(canvas, letters, entry), at.y);
        altitude::entered(canvas, end, letters, entry, is_dark);
    } else {
        let none = || (altitude::ROOM.to_owned(), "FT");
        let (figures, unit) = crossing.altitude.map_or_else(none, altitude::written);
        whole(
            canvas,
            at,
            letters,
            (&figures, unit),
            is_at(Cursor::Altitude),
        );
    }
    let end = pt(
        places.offset.x - canvas.width(places.small, "NM"),
        places.offset.y,
    );
    if let Some(CrossingEntry::Before(figures)) = &crossing.entry {
        let mut figures = entry::letters(figures, is_dark);
        figures.insert(0, ('-', false));
        entry::draw_letters(canvas, [end.x, end.y], (places.value, LIT), figures);
        entry::beside(
            canvas,
            end,
            [places.value, places.small.coloured(CYAN)],
            "NM",
        );
    } else {
        let figures = match crossing.before_nm {
            0 => "+0".to_owned(),
            nm => format!("-{nm}"),
        };
        let left = pt(end.x - canvas.width(places.value, &figures), end.y);
        whole(
            canvas,
            left,
            letters,
            (&figures, "NM"),
            is_at(Cursor::Before),
        );
    }
}

/// Draws figures and their unit from `left` on, dark on cyan where they are lit.
fn whole(
    canvas: &mut Canvas<'_>,
    left: Point,
    letters: [Text; 2],
    (figures, unit): (&str, &str),
    is_lit: bool,
) {
    let [value, small] = letters;
    if is_lit {
        let wide = canvas.width(value, figures) + canvas.width(small, unit);
        canvas.fill(Rect::new(left.x, left.y - LIT / 2.0, wide, LIT), CYAN);
    }
    let [value, small] = letters.map(|text| text.coloured(if is_lit { BLACK } else { CYAN }));
    canvas.runs(left, Align::Left, &[(value, figures), (small, unit)]);
}

/// Draws the course: the figures that are entered, with the cursor on one of them, or else those of the way
/// straight there.
fn course(canvas: &mut Canvas<'_>, places: &Places, window: &DirectWindow, north: North) {
    let figures = match (&window.course, window.straight) {
        (Some(entry), _) => entry
            .figures
            .map(|figure| char::from(b'0'.saturating_add(figure))),
        (None, Some(degrees)) => [100, 10, 1]
            .map(|ten| char::from_digit(u32::from(degrees) / ten % 10, 10).unwrap_or('_')),
        (None, None) => ['_'; 3],
    };
    let is_here = window.cursor == Cursor::Course && !window.is_dark;
    let high = places.waypoint.letters.1[1];
    let mut left = places.course;
    for (place, figure) in figures.into_iter().enumerate() {
        let at = window.course.map(|entry| entry.place);
        let is_lit = is_here && at.is_none_or(|at| at == place);
        let figure = figure.to_string();
        let wide = canvas.width(places.value, &figure);
        if is_lit {
            canvas.fill(Rect::new(left.x, left.y - high / 2.0, wide, high), CYAN);
        }
        let colour = if is_lit { BLACK } else { CYAN };
        canvas.text(left, places.value.coloured(colour).left(), &figure);
        left.x += wide;
    }
    let [value, small] = [places.value, places.small].map(|text| text.coloured(CYAN));
    let runs = [(value, "\u{b0}"), (small, direction::letter(north))];
    canvas.runs(left, Align::Left, &runs);
}

/// Draws a button, whose word is dark on cyan under the cursor.
pub(crate) fn button(
    canvas: &mut Canvas<'_>,
    field: Rect,
    letters: Text,
    (word, is_here): (&str, bool),
) {
    canvas.rounded(field, 8.0, Some(GROUND), Some((1.0, EDGE)));
    let middle = field.centre();
    if is_here {
        let wide = canvas.width(letters, word) + 2.0;
        let high = field.h - 5.0;
        canvas.fill(
            Rect::new(middle.x - wide / 2.0, middle.y - high / 2.0, wide, high),
            CYAN,
        );
    }
    let colour = if is_here { BLACK } else { WHITE };
    canvas.text(pt(middle.x, middle.y), letters.coloured(colour), word);
}
