// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The box with the messages for a later time.
//!
//! Places and sizes are derived as those of the page are. How an event stands on its line, and that its time
//! is universal time, is assumed: no figure has one.

use sim_glass::{Canvas, Rect, Rgba8, pt};
use sim1000_avionics::utility::{
    Entry, Field, Kind, LETTERS, Letters, Part, Scheduled, UtilityPage, long_figures,
};

use super::{CELL, PITCH, UNIT, VALUE, WORD, field, named_box};
use crate::colours::{BLACK, CYAN, LABEL, WHITE};

/// The left edge of the box, where its name begins, and its upper and its lower edge.
const BOX_X: f32 = 600.3;
const NAME_X: f32 = 623.3;
const EDGES: [f32; 2] = [80.6, 631.0];
const LABEL_X: f32 = 608.2;
const VALUE_X: f32 = 980.6;
/// The first line, and from one message to the next.
const FIRST: f32 = 104.1;
const NEXT: f32 = 133.4;
/// The rule under a message: how far below its first line, its left edge, its width and its height.
const RULE: [f32; 4] = [108.6, 608.2, 378.0, 1.2];
/// The room of a letter that is being entered, and of one that is not there.
const LETTER: f32 = 13.0;
/// The ground of what the cursor stands on.
const LIT: f32 = 19.0;

const MONTHS: [&str; 12] = [
    "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
];

/// What the cursor does on a part of a message.
#[derive(Clone, Copy, Default)]
struct At {
    is_lit: bool,
    entry: Option<Entry>,
}

/// Draws the box.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &UtilityPage) {
    named_box::draw(canvas, "Scheduler", NAME_X, field(BOX_X, EDGES));
    let free = shown.scheduled.iter().position(|set| set.words.is_empty());
    let mut top = FIRST;
    for (number, set) in shown.scheduled.iter().enumerate() {
        let at = |part| {
            let cursor = shown
                .cursor
                .filter(|cursor| cursor.field == Field::Scheduled(number, part));
            cursor.map_or_else(At::default, |cursor| At {
                is_lit: !cursor.is_dark,
                entry: cursor.entry,
            })
        };
        let mut y = top;
        for label in ["Message", "Type", "Time", "Remaining"] {
            canvas.text(pt(LABEL_X, y), WORD, label);
            y += PITCH;
        }
        // The first that is free is the next to be entered.
        let colour = if free == Some(number) { CYAN } else { WHITE };
        words(canvas, top, set, colour, at(Part::Words));
        kind(canvas, top + PITCH, set, at(Part::Kind));
        let y = top + PITCH * 2.0;
        if set.kind == Kind::Event {
            event(canvas, y, set, [at(Part::Time), at(Part::Clock)]);
        } else {
            timer(canvas, y, set, at(Part::Time));
        }
        let remaining = written(set.remaining.map(long_figures));
        cells(canvas, top + PITCH * 3.0, CELL, &remaining, WHITE, |_| {
            false
        });
        let [below, left, wide, high] = RULE;
        canvas.fill(Rect::new(left, top + below, wide, high), LABEL);
        top += NEXT;
    }
}

fn words(canvas: &mut Canvas<'_>, y: f32, set: &Scheduled, colour: Rgba8, at: At) {
    if let Some(Entry::Words(letters, place)) = at.entry {
        let text = shown_letters(&letters);
        cells(canvas, y, LETTER, &text, CYAN, |cell| {
            at.is_lit && cell == place
        });
    } else if set.words.is_empty() {
        cells(canvas, y, LETTER, &"_".repeat(LETTERS), colour, |_| {
            at.is_lit
        });
    } else {
        pieces(
            canvas,
            [VALUE_X, y],
            &[(set.words.to_string(), at.is_lit)],
            colour,
        );
    }
}

/// The letters that are being entered, with a dash where there is none.
fn shown_letters(letters: &Letters) -> String {
    let letter = |letter: &u8| match letter {
        b' ' => '_',
        letter => char::from(*letter),
    };
    letters.iter().map(letter).collect()
}

fn kind(canvas: &mut Canvas<'_>, y: f32, set: &Scheduled, at: At) {
    let (kind, colour) = match at.entry {
        Some(Entry::Kind(kind)) => (kind, CYAN),
        _ => (set.kind, WHITE),
    };
    pieces(
        canvas,
        [VALUE_X, y],
        &[(String::from(kind.name()), at.is_lit)],
        colour,
    );
}

fn timer(canvas: &mut Canvas<'_>, y: f32, set: &Scheduled, at: At) {
    if let Some(Entry::Timer(figures, place)) = at.entry {
        cells(canvas, y, CELL, &written(Some(figures)), CYAN, |cell| {
            // A colon stands before the fourth figure and before the sixth.
            let colons = usize::from(place > 2) + usize::from(place > 4);
            at.is_lit && cell == place + colons
        });
    } else {
        let text = written(set.timer.map(long_figures));
        cells(canvas, y, CELL, &text, WHITE, |_| at.is_lit);
    }
}

/// A time of seven figures, or dashes for one that is not known.
fn written(figures: Option<[u8; 7]>) -> String {
    figures.map_or_else(
        || String::from("___:__:__"),
        |[a, b, c, d, e, f, g]| format!("{a}{b}{c}:{d}{e}:{f}{g}"),
    )
}

/// The day of an event and its time.
fn event(canvas: &mut Canvas<'_>, y: f32, set: &Scheduled, [on, at]: [At; 2]) {
    let (day, place) = match on.entry {
        Some(Entry::Day(day, place)) => (Some(day), Some(place)),
        _ => (set.day, None),
    };
    let day = day.map_or_else(
        || ["__", "___", "__"].map(String::from),
        |day| {
            let month = usize::from(day.month).checked_sub(1);
            let month = month.and_then(|month| MONTHS.get(month));
            let year = day.year.rem_euclid(100);
            let month = month.copied().unwrap_or("___");
            [
                format!("{:02}", day.day),
                String::from(month),
                format!("{year:02}"),
            ]
        },
    );
    let (clock, of_clock) = match at.entry {
        Some(Entry::Clock(clock, place)) => (Some(clock), Some(place)),
        _ => (set.clock, None),
    };
    let clock = clock.map_or_else(
        || ["__", "__"].map(String::from),
        |clock| clock.map(|number| format!("{number:02}")),
    );
    let is =
        |at: At, place: Option<usize>, one| at.is_lit && place.is_none_or(|place| place == one);
    // What stands between two of them is lit only with the whole.
    let between = |at: At, place: Option<usize>| at.is_lit && place.is_none();
    let [d, m, y2] = day;
    let [hour, minute] = clock;
    let dash = || String::from("-");
    let all = [
        (d, is(on, place, 0)),
        (dash(), between(on, place)),
        (m, is(on, place, 1)),
        (dash(), between(on, place)),
        (y2, is(on, place, 2)),
        (String::from("  "), false),
        (hour, is(at, of_clock, 0)),
        (String::from(":"), between(at, of_clock)),
        (minute, is(at, of_clock, 1)),
    ];
    let colour = if place.or(of_clock).is_some() {
        CYAN
    } else {
        WHITE
    };
    canvas.text(pt(VALUE_X, y), UNIT.right(), "UTC");
    let right = VALUE_X - canvas.width(UNIT, "UTC");
    pieces(canvas, [right, y], &all, colour);
}

/// Draws pieces of text one after the other, up to this right edge. Those that are lit are dark on cyan.
fn pieces(
    canvas: &mut Canvas<'_>,
    [mut right, y]: [f32; 2],
    pieces: &[(String, bool)],
    colour: Rgba8,
) {
    for (text, is_lit) in pieces.iter().rev() {
        let wide = canvas.width(VALUE, text);
        right -= wide;
        if *is_lit {
            canvas.fill(Rect::new(right, y - LIT / 2.0, wide, LIT), CYAN);
        }
        let colour = if *is_lit { BLACK } else { colour };
        canvas.text(pt(right, y), VALUE.coloured(colour).left(), text);
    }
}

/// Draws letters in cells of the same width, up to the right edge.
fn cells(
    canvas: &mut Canvas<'_>,
    y: f32,
    pitch: f32,
    text: &str,
    colour: Rgba8,
    is_lit: impl Fn(usize) -> bool,
) {
    let mut left = VALUE_X - pitch * text.chars().count() as f32;
    for (cell, letter) in text.chars().enumerate() {
        let is_lit = is_lit(cell);
        if is_lit {
            canvas.fill(Rect::new(left, y - LIT / 2.0, pitch, LIT), CYAN);
        }
        let colour = if is_lit { BLACK } else { colour };
        let place = pt(left + pitch / 2.0, y);
        canvas.text(
            place,
            VALUE.coloured(colour),
            letter.encode_utf8(&mut [0; 4]),
        );
        left += pitch;
    }
}

#[cfg(test)]
mod tests;
