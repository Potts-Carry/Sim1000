// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with a checklist.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-8-64 to 02177-03b#fig-8-66, of which the second has as many
//! pixels as the screen has units. No figure shows the window from which a group or a list is chosen, nor a list that is
//! longer than the page: what they look like is assumed.

use sim_glass::{Align, Canvas, FaceId, LayerId, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::checklist_page::{
    ChecklistPage, Choice, Choosing, Ending, LINES, Line, NAMES, Selected,
};

use super::utility;
use crate::colours::{AMBER, BLACK, CYAN, GREEN, WHITE};
use crate::scroll_bar::{self, Bar};
use crate::submenu::{EDGE, GROUND};

/// The page.
pub(super) const FIELD: Rect = utility::FIELD;

/// The box with the names, and that with the items.
const HEAD: Rect = Rect::new(153.5, 59.5, 862.0, 99.0);
const ITEMS: Rect = Rect::new(153.5, 169.5, 862.0, 561.0);
/// Where the names of the group and of the list stand.
const GROUP: Point = pt(159.0, 76.5);
const LIST: Point = pt(173.0, 105.5);
/// The middle of the first item, and how far the next one is.
const FIRST: f32 = 193.0;
const PITCH: f32 = 39.0;
/// The left edge of the box for the mark, and how wide and high it is.
const BOX_X: f32 = 174.0;
const BOX: f32 = 16.0;
/// Where the words begin, and where those behind the dots end.
const WORDS: f32 = 195.0;
const END: f32 = 987.5;
/// The dots between them: how wide one is, from one to the next, and how far they keep from the letters.
const DOT: f32 = 3.0;
const DOTS: f32 = 12.0;
const FROM_WORDS: f32 = 8.5;
/// The frame around the item at the cursor.
const FRAME: Rect = Rect::new(159.5, FIRST - 17.5, 843.0, 34.0);
/// The line at the foot, and the ground of the question there.
const FOOT: f32 = 715.0;
const ENDING_X: f32 = 163.0;
const QUESTION_END: f32 = 1003.0;
const QUESTION_HIGH: f32 = 25.0;
const QUESTION: &str = "Go to Next Checklist?";

const SIZE: f32 = 14.6;
const LETTERS: Text = Text::new(FaceId::Regular, SIZE, WHITE).left();
/// That of a question that leads nowhere, and what is left of a box of this colour in its shade.
const NO_NEXT: Rgba8 = Rgba8::rgb(78, 78, 78);
const EMPTY: [Rgba8; 3] = [
    Rgba8::rgb(192, 192, 192),
    Rgba8::rgb(160, 160, 160),
    Rgba8::rgb(120, 120, 120),
];
const DONE: [Rgba8; 3] = [GREEN, Rgba8::rgb(0, 208, 0), Rgba8::rgb(0, 144, 0)];

/// The window from which something is chosen: how wide it is, the room above its first name, and from one to the next.
const CHOICE_WIDE: f32 = 380.0;
const CHOICE_MARGIN: f32 = 8.0;
const CHOICE_PITCH: f32 = 24.0;
const CHOICE_EDGE: f32 = 2.0;

/// The bar beside the items.
const BAR: Bar = Bar {
    x: 1009.0,
    ends: [184.0, 696.0],
    thumb: [5.0, 18.0],
};

/// Draws the page.
pub(super) fn draw(canvas: &mut Canvas<'_>, page: &ChecklistPage) {
    canvas.layer(LayerId::Annunciation);
    canvas.fill(FIELD, BLACK);
    canvas.frame(HEAD, 1.0, WHITE);
    canvas.frame(ITEMS, 1.0, WHITE);
    let is_open = |of| page.choice.is_some_and(|choice| choice.of == of);
    name(canvas, GROUP, &page.group, is_open(Choosing::Group));
    name(canvas, LIST, &page.list, is_open(Choosing::List));
    let mut y = FIRST;
    for line in page.lines.iter().flatten() {
        item(canvas, y, line);
        y += PITCH;
    }
    if let Some(Selected::Line(line)) = page.selected {
        let down = PITCH * line as f32;
        let frame = Rect::new(FRAME.x, FRAME.y + down, FRAME.w, FRAME.h);
        canvas.frame(frame, 1.0, CYAN);
    }
    let [above, all] = page.reach;
    scroll_bar::draw(canvas, &BAR, [above, LINES, all]);
    foot(canvas, page);
}

/// A name in the upper box. The one that is being chosen lies dark on a light ground.
fn name(canvas: &mut Canvas<'_>, at: Point, name: &str, is_lit: bool) {
    let room = HEAD.right() - at.x - 6.0;
    let mut style = LETTERS.coloured(CYAN);
    if is_lit {
        let wide = canvas.width(style, name).min(room);
        let high = QUESTION_HIGH;
        let ground = Rect::new(at.x - 1.5, at.y - high / 2.0, wide + 3.0, high);
        canvas.fill(ground, CYAN);
        style = style.coloured(BLACK);
    }
    canvas.text_within(at, style, room, name);
}

/// An item: the box for its mark, its words, and dots from one part to the other.
fn item(canvas: &mut Canvas<'_>, y: f32, line: &Line) {
    let colour = if line.is_checked { GREEN } else { WHITE };
    let style = LETTERS.coloured(colour);
    mark(canvas, y, line.is_checked);
    let what = canvas.width(style, &line.what);
    let response = canvas.width(style, &line.response);
    // Both parts have room side by side unless their letters are very wide. Then each gives way by its share.
    let room = END - WORDS - 2.0 * FROM_WORDS;
    let share = (room / (what + response)).min(1.0);
    let [what, response] = [what * share, response * share];
    canvas.text_within(pt(WORDS, y), style, what, &line.what);
    if line.response.is_empty() {
        return;
    }
    let from = END - response;
    canvas.text_within(pt(from, y), style, response, &line.response);
    let mut x = WORDS + what + FROM_WORDS;
    let low = y + SIZE / 2.0 - DOT;
    while x + DOT + FROM_WORDS < from {
        canvas.fill(Rect::new(x, low, DOT, DOT), colour);
        x += DOTS;
    }
}

/// The box for the mark, lit from above, with the mark if the item is done.
fn mark(canvas: &mut Canvas<'_>, y: f32, is_checked: bool) {
    let [top, side, low] = if is_checked { DONE } else { EMPTY };
    let inset = 0.5;
    let [left, right] = [BOX_X + inset, BOX_X + BOX - inset];
    let [head, foot] = [y - BOX / 2.0 + inset, y + BOX / 2.0 - inset];
    canvas.line(pt(left, head), pt(left, foot), 1.0, side);
    canvas.line(pt(right, head), pt(right, foot), 1.0, side);
    canvas.line(pt(left, foot), pt(right, foot), 1.0, low);
    canvas.line(pt(left, head), pt(right, head), 1.0, top);
    if is_checked {
        let at = |x: f32, down: f32| pt(BOX_X + x, y - BOX / 2.0 + down);
        canvas.path(&[at(1.5, 8.0), at(6.0, 12.5), at(14.5, 2.5)], 3.0, GREEN);
    }
}

/// What is said at the foot, and the question whether to go on.
fn foot(canvas: &mut Canvas<'_>, page: &ChecklistPage) {
    let said = page.ending.map(|ending| match ending {
        Ending::Finished => ("* Checklist Finished *", GREEN),
        Ending::NotFinished => ("* Checklist Not Finished *", AMBER),
    });
    if let Some((words, colour)) = said {
        canvas.text(pt(ENDING_X, FOOT), LETTERS.coloured(colour), words);
    }
    let wide = canvas.width(LETTERS, QUESTION);
    let ground = Rect::new(
        QUESTION_END - wide - 2.0,
        FOOT - QUESTION_HIGH / 2.0,
        wide + 3.0,
        QUESTION_HIGH,
    );
    let is_lit = page.selected == Some(Selected::Next);
    let colour = match (is_lit, page.has_next) {
        (true, true) => {
            canvas.fill(ground, CYAN);
            BLACK
        }
        (true, false) => {
            canvas.fill(ground, NO_NEXT);
            BLACK
        }
        (false, true) => CYAN,
        (false, false) => NO_NEXT,
    };
    let runs = [(LETTERS.coloured(colour), QUESTION)];
    canvas.runs(pt(QUESTION_END, FOOT), Align::Right, &runs);
}

/// Where the window is from which this is chosen: under the name that it is for.
pub(super) fn choice_field(choice: &Choice) -> Rect {
    let under = match choice.of {
        Choosing::Group => GROUP,
        Choosing::List => LIST,
    };
    let lines = choice.names.iter().flatten().count();
    let high = CHOICE_PITCH.mul_add(lines as f32, 2.0 * CHOICE_MARGIN);
    Rect::new(under.x, under.y + 15.0, CHOICE_WIDE, high)
}

/// Draws that window over the page. The name that is chosen is dark on a light ground.
pub(super) fn draw_choice(canvas: &mut Canvas<'_>, choice: &Choice) {
    let field = choice_field(choice);
    canvas.layer(LayerId::Annunciation);
    let inset = CHOICE_EDGE / 2.0;
    let edge = Rect::new(
        field.x + inset,
        field.y + inset,
        field.w - CHOICE_EDGE,
        field.h - CHOICE_EDGE,
    );
    canvas.rounded(edge, 3.0, Some(GROUND), Some((CHOICE_EDGE, EDGE)));
    let [left, room] = [field.x + 12.0, field.w - 36.0];
    let mut y = field.y + CHOICE_MARGIN + CHOICE_PITCH / 2.0;
    for (line, name) in choice.names.iter().flatten().enumerate() {
        let mut colour = WHITE;
        if line == choice.chosen {
            let ground = Rect::new(left - 4.0, y - CHOICE_PITCH / 2.0, room + 8.0, CHOICE_PITCH);
            canvas.fill(ground, CYAN);
            colour = BLACK;
        }
        canvas.text_within(pt(left, y), LETTERS.coloured(colour), room, name);
        y += CHOICE_PITCH;
    }
    let [above, all] = choice.reach;
    let bar = Bar {
        x: field.right() - 10.0,
        ends: [field.y + 14.0, field.y + field.h - 14.0],
        thumb: [5.0, 18.0],
    };
    scroll_bar::draw(canvas, &bar, [above, NAMES, all]);
}

#[cfg(test)]
mod tests;
