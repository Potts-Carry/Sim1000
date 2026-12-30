// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What is being entered, letter by letter.

use sim_glass::{Align, Canvas, Point, Rect, Text, pt};
use sim1000_avionics::setup_page::NumberEntry;
use sim1000_avionics::user_page::Entry;

use crate::colours::{BLACK, CYAN};

/// How high the ground of the cursor is behind letters of 15 units.
pub(crate) const LIT: f32 = 21.0;
/// The room of a letter with that ground: of 15 units, and of 12.
pub(crate) const LARGE_ROOM: [f32; 2] = [13.0, LIT];
pub(crate) const ROOM: [f32; 2] = [11.0, 19.0];

/// Draws it from `left` on, each letter in a room of its own, with a dash where there is no letter. The one at
/// the cursor is dark on cyan, unless the cursor `is_dark`.
pub(crate) fn draw(
    canvas: &mut Canvas<'_>,
    [mut left, y]: [f32; 2],
    (style, [wide, high]): (Text, [f32; 2]),
    entry: Entry,
    is_dark: bool,
) {
    for (place, letter) in entry.letters.into_iter().enumerate() {
        let is_lit = !is_dark && place == entry.place;
        if is_lit {
            canvas.fill(Rect::new(left, y - high / 2.0, wide, high), CYAN);
        }
        let colour = if is_lit { BLACK } else { CYAN };
        let letter = if letter == b' ' {
            '_'
        } else {
            char::from(letter)
        };
        let word = letter.encode_utf8(&mut [0; 4]).to_owned();
        canvas.text_within(
            pt(left + wide / 2.0, y),
            style.coloured(colour),
            wide,
            &word,
        );
        left += wide;
    }
}

/// Draws a number that is being entered so that it ends at `end`, and hands back where it begins. The figure at the
/// cursor is dark on cyan, unless the cursor `is_dark`. A sign that nobody enters stands before so many of the last
/// figures.
pub(crate) fn draw_number(
    canvas: &mut Canvas<'_>,
    at: [f32; 2],
    look: (Text, f32),
    (entry, is_dark): (&NumberEntry, bool),
    sign: Option<(char, usize)>,
) -> f32 {
    let mut letters = letters(entry, is_dark);
    if let Some((sign, behind)) = sign {
        letters.insert(letters.len().saturating_sub(behind), (sign, false));
    }
    draw_letters(canvas, at, look, letters)
}

/// The figures and the sign of a number that is being entered, and whether each is dark on cyan.
pub(crate) fn letters(entry: &NumberEntry, is_dark: bool) -> Vec<(char, bool)> {
    let mut letters: Vec<_> = entry.letters().map(|letter| (letter, false)).collect();
    if let Some((_, is_here)) = letters.get_mut(entry.place) {
        *is_here = !is_dark;
    }
    letters
}

/// Draws these so that they end at `end`, and hands back where they begin.
pub(crate) fn draw_letters(
    canvas: &mut Canvas<'_>,
    [mut end, y]: [f32; 2],
    (style, high): (Text, f32),
    letters: Vec<(char, bool)>,
) -> f32 {
    for (letter, is_lit) in letters.into_iter().rev() {
        let letter = letter.to_string();
        let wide = canvas.width(style, &letter);
        if is_lit {
            canvas.fill(Rect::new(end - wide, y - high / 2.0, wide, high), CYAN);
        }
        let colour = if is_lit { BLACK } else { CYAN };
        canvas.text(pt(end, y), style.right().coloured(colour), &letter);
        end -= wide;
    }
    end
}

/// Writes a word from `left` on, in its own size on the line of `figures`, as a unit stands beside a value.
pub(crate) fn beside(canvas: &mut Canvas<'_>, left: Point, [figures, word]: [Text; 2], is: &str) {
    canvas.runs(left, Align::Left, &[(figures, ""), (word, is)]);
}

/// How wide letters are that stand one behind the other, each on its own.
pub(crate) fn wide(canvas: &mut Canvas<'_>, style: Text, letters: &[(char, bool)]) -> f32 {
    let mut width = |(letter, _): &(char, bool)| canvas.width(style, &letter.to_string());
    letters.iter().map(&mut width).sum()
}

/// Draws a name of which no letter is being entered, dark on cyan in the field that is `lit`. Without a name there
/// are dashes.
pub(crate) fn draw_whole(
    canvas: &mut Canvas<'_>,
    [left, y]: [f32; 2],
    style: Text,
    name: &str,
    lit: Option<Rect>,
) {
    if let Some(lit) = lit {
        canvas.fill(lit, CYAN);
    }
    let colour = if lit.is_some() { BLACK } else { CYAN };
    let shown = if name.is_empty() { "______" } else { name };
    canvas.text(pt(left, y), style.coloured(colour).left(), shown);
}

/// Draws `words` in `room`, of which so many letters are entered and the last of them is dark on cyan. Without
/// any the whole field is. Basis: assumed, for the guide shows it with the identifier only. Of longer ones the
/// beginning is cut off, so that the cursor stays in the room, and the letters keep their size.
pub(crate) fn draw_words(
    canvas: &mut Canvas<'_>,
    room: Rect,
    style: Text,
    words: &str,
    entered: usize,
) {
    let y = room.centre().y;
    let (begun, behind) = words.split_at_checked(entered).unwrap_or((words, ""));
    let Some((last, at)) = begun.char_indices().next_back().map(|(at, ch)| (ch, at)) else {
        canvas.fill(room, CYAN);
        let dark = style.coloured(BLACK).left();
        canvas.text_within(pt(room.x, y), dark, room.w, words);
        return;
    };
    let mut before = begun.get(..at).unwrap_or_default();
    // A blank has too little width to be seen.
    let last = if last == ' ' { '_' } else { last };
    let last = last.encode_utf8(&mut [0; 4]).to_owned();
    let lit = canvas.width(style, &last);
    while canvas.width(style, before) + lit > room.w && !before.is_empty() {
        let mut fewer = before.chars();
        fewer.next();
        before = fewer.as_str();
    }
    let x = room.x + canvas.width(style, before);
    canvas.text(pt(room.x, y), style.left(), before);
    canvas.fill(Rect::new(x, room.y, lit, room.h), CYAN);
    canvas.text(pt(x, y), style.coloured(BLACK).left(), &last);
    canvas.clipped(room, |canvas| {
        canvas.text(pt(x + lit, y), style.left(), behind)
    });
}
