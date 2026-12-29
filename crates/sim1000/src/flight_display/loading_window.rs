// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window in the lower right corner on which a departure, an arrival or an approach is chosen.
//!
//! No figure shows it. It has the boxes of the page of the other display as lines, without the frequency, for which it
//! has no room. For the legs it has a line with their number, and they stand over the window while the cursor is there.
//! Basis of that, and of its places: assumed.

use avionics_base::navdata::ProcedureKind;
use sim_glass::{Canvas, FaceId, Rect, Text, pt};
use sim1000_avionics::procedure_loading::{Cursor, LoadingPage, steps};

use super::corner::{self, FIELD};
use super::menu;
use super::plan_window::ASKED;
use crate::colours::{BLACK, CYAN, LABEL, WHITE};
use crate::direct_to::button;
use crate::entry::LARGE_ROOM;
use crate::plan_window::{self as waypoint_fields, Places};
use crate::procedure_loading::{self as loading, Letters, ListPlaces, figures, heading, value};
use crate::question;

const LETTERS: Letters = [
    Text::new(FaceId::Regular, 15.0, WHITE).left(),
    Text::new(FaceId::Regular, 11.0, WHITE).left(),
];
const NAME: Text = Text::new(FaceId::Regular, 12.0, LABEL).left();
const LEFT: f32 = FIELD.x + 8.5;
/// Where the values begin and end.
const VALUES: [f32; 2] = [FIELD.x + 88.0, FIELD.x + FIELD.w - 10.0];
const FIRST: f32 = FIELD.y + 84.0;
const PITCH: f32 = 24.0;
const AIRPORT: Places = Places {
    left: LEFT,
    ident: FIELD.y + 36.0,
    whole: 90.0,
    name: Some(([LEFT, FIELD.y + 60.0], FIELD.w - 17.0)),
    city: Some(([FIELD.x + 131.5, FIELD.y + 36.0], FIELD.w - 140.0)),
    sign: pt(FIELD.x + 111.5, FIELD.y + 36.5),
    letters: (LETTERS[0].coloured(CYAN), LARGE_ROOM),
};

/// The question with buttons.
const WITH_BUTTONS: Rect = {
    let [w, h] = question::WITH_BUTTONS;
    Rect::new(FIELD.x + 4.5, FIELD.y + 40.0, w, h)
};

const fn title(kind: ProcedureKind) -> &'static str {
    match kind {
        ProcedureKind::Departure => "Departure Loading",
        ProcedureKind::Arrival => "Arrival Loading",
        ProcedureKind::Approach => "Approach Loading",
    }
}

/// The boxes below the airport, in the order in which the crew goes through them.
const fn lines(kind: ProcedureKind) -> &'static [Cursor] {
    match kind {
        ProcedureKind::Departure => &[Cursor::Title, Cursor::Runway, Cursor::Transition],
        ProcedureKind::Arrival => &[Cursor::Title, Cursor::Transition, Cursor::Runway],
        ProcedureKind::Approach => &[Cursor::Title, Cursor::Transition],
    }
}

/// Draws the window, and what stands over it.
pub(super) fn draw(canvas: &mut Canvas<'_>, page: &LoadingPage) {
    if let Some(open) = &page.menu() {
        menu::draw(canvas, open);
        return;
    }
    corner::draw(canvas, title(page.kind));
    let is_elsewhere = page.is_dark || page.cursor != Cursor::Airport;
    let airport = page.airport.as_ref().map(|found| &found.waypoint);
    waypoint_fields::waypoint(canvas, &AIRPORT, &page.search, is_elsewhere, airport);
    let [left, right] = VALUES;
    let mut y = FIRST;
    let mut list_top = y;
    for cursor in lines(page.kind) {
        let name = match cursor {
            Cursor::Runway => "Runway",
            Cursor::Transition => "Transition",
            _ => heading(page.kind),
        };
        canvas.text(pt(LEFT, y), NAME, name);
        let field = Rect::new(left, y - 11.0, right - left, 22.0);
        value(canvas, field, LETTERS, (page, *cursor));
        if page.cursor == *cursor {
            list_top = y + 12.0;
        }
        y += PITCH;
    }
    if page.minimum.is_some() {
        minimum(canvas, y, page);
        y += PITCH;
    }
    let is_on_legs = page.cursor == Cursor::Sequence;
    sequence(canvas, y, page.sequence.all, is_on_legs);
    buttons(canvas, page);
    // A long list begins higher, so that it stays on the screen.
    let places = |top: f32, count: usize| ListPlaces {
        corner: pt(
            left,
            top.min(FIELD.y + FIELD.h - 20.0 * count as f32 - 12.0),
        ),
        pitch: 20.0,
        wide: [80.0, right - left],
        letters: LETTERS,
    };
    if let Some(list) = &page.list {
        let count = list.lines.iter().flatten().count();
        loading::list(canvas, &places(list_top, count), (list, page.kind));
    } else if is_on_legs {
        let count = page.sequence.all.min(steps(page.kind));
        loading::legs(canvas, &places(y + 12.0, count), page);
    }
    if let Some(over) = page.over {
        loading::over(canvas, [ASKED, WITH_BUTTONS], over);
    }
}

/// How many legs there are.
fn sequence(canvas: &mut Canvas<'_>, y: f32, all: usize, is_lit: bool) {
    let [left, _] = VALUES;
    canvas.text(pt(LEFT, y), NAME, "Sequence");
    let count = if all == 0 {
        loading::NOTHING.to_owned()
    } else {
        format!("{all} legs")
    };
    let [large, _] = LETTERS;
    if is_lit {
        let wide = canvas.width(large, &count) + 4.0;
        canvas.fill(Rect::new(left, y - 11.0, wide, 22.0), CYAN);
    }
    let colour = if is_lit { BLACK } else { WHITE };
    canvas.text(pt(left + 2.0, y), large.coloured(colour), &count);
}

/// The minimum altitude in one line, with the temperature where it goes by that.
fn minimum(canvas: &mut Canvas<'_>, y: f32, page: &LoadingPage) {
    let Some(its) = &page.minimum else {
        return;
    };
    let [left, right] = VALUES;
    canvas.text(pt(LEFT, y), NAME, "Minimums");
    let (word, feet) = loading::minimum(its);
    let cyan: Letters = LETTERS.map(|text| text.coloured(CYAN));
    let [large, small] = cyan;
    let is_lit = page.cursor == Cursor::Minimum;
    let letters = if its.set.is_some_and(|set| set.compensated.is_some()) {
        small
    } else {
        large
    };
    if is_lit {
        let wide = canvas.width(letters, word) + 4.0;
        canvas.fill(Rect::new(left, y - 11.0, wide, 22.0), CYAN);
    }
    let colour = if is_lit { BLACK } else { CYAN };
    canvas.text(pt(left + 2.0, y), letters.coloured(colour), word);
    let is_lit = page.cursor == Cursor::MinimumFeet;
    figures(canvas, pt(right - 2.0, y), cyan, [&feet, "FT"], is_lit);
    if its.set.is_some_and(|set| set.compensated.is_some()) {
        let celsius = its.air.and_then(|air| air.celsius);
        let celsius = celsius.map_or_else(|| "___".to_owned(), |celsius| celsius.to_string());
        let is_lit = page.cursor == Cursor::MinimumCelsius;
        let at = pt(right - 75.0, y);
        figures(canvas, at, [small; 2], [&celsius, "\u{b0}C"], is_lit);
    }
}

fn buttons(canvas: &mut Canvas<'_>, page: &LoadingPage) {
    let y = FIELD.y + FIELD.h - 32.0;
    let letters = Text::new(FaceId::Regular, 15.0, WHITE);
    let load = ("Load?", page.cursor == Cursor::Load);
    button(
        canvas,
        Rect::new(FIELD.x + 8.0, y, 70.0, 25.0),
        letters,
        load,
    );
    if page.minimum.is_some() {
        let activate = ("Activate?", page.cursor == Cursor::Activate);
        let field = Rect::new(FIELD.x + FIELD.w - 105.0, y, 97.0, 25.0);
        button(canvas, field, letters, activate);
    }
}

#[cfg(test)]
mod tests;
