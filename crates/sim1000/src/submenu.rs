// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The small window with the lists of waypoints, alike on both displays.
//!
//! Its places, sizes and colours are derived: measured in 02177-03b#fig-5-48, which has as many pixels as the
//! window has units. Where it stands over the window of the waypoint is assumed, and so are the words for a list
//! that is empty or lacks something.

use sim_glass::{Canvas, FaceId, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::nearest::Nobody;
use sim1000_avionics::submenu::{LINES, List, Submenu};

use crate::colours::{BLACK, CYAN, WHITE};
use crate::nearest_words::{INCOMPLETE, NONE_LISTED};
use crate::scroll_bar::{self, Bar};

/// How wide and how high it is.
pub(crate) const SIZE: [f32; 2] = [180.0, 167.0];

const EDGE_WIDTH: f32 = 4.0;
pub(crate) const EDGE: Rgba8 = Rgba8::rgb(183, 188, 191);
pub(crate) const GROUND: Rgba8 = Rgba8::rgb(38, 42, 43);
/// The middle of the name of the list, how high its ground is, and the line below.
const TITLE: f32 = 28.0;
const TITLE_HIGH: f32 = 24.0;
const RULE: f32 = 44.0;
/// The triangles beside it, for the list before and the one behind: how far from its ground, how wide and how high.
const TRIANGLE: [f32; 3] = [4.0, 7.0, 13.0];
const ANOTHER: Rgba8 = Rgba8::rgb(122, 194, 87);
const NO_OTHER: Rgba8 = Rgba8::rgb(90, 94, 95);
/// The left end of the lines, their room, the middle of the first and from one to the next.
const LEFT: f32 = 15.0;
const WIDE: f32 = 140.0;
const FIRST: f32 = 63.5;
const PITCH: f32 = 24.0;
const LETTERS: Text = Text::new(FaceId::Regular, 15.0, WHITE);
const SMALL: Text = LETTERS.sized(9.0);
/// The middle of the word for a list that lacks something.
const FOOT: f32 = 154.0;
/// The bar beside the list.
const BAR_X: f32 = 162.0;
const BAR: [f32; 2] = [57.0, 144.0];

/// Draws the window with its upper left corner there.
pub(crate) fn draw(canvas: &mut Canvas<'_>, corner: Point, lists: &Submenu) {
    let at = |x: f32, y: f32| pt(corner.x + x, corner.y + y);
    let [wide, high] = SIZE;
    let inset = EDGE_WIDTH / 2.0;
    let edge = at(inset, inset);
    let edge = Rect::new(edge.x, edge.y, wide - EDGE_WIDTH, high - EDGE_WIDTH);
    canvas.rounded(edge, 5.0, Some(GROUND), Some((EDGE_WIDTH, EDGE)));
    let rule = at(LEFT, RULE);
    canvas.fill(Rect::new(rule.x, rule.y, wide - 2.0 * LEFT, 1.0), WHITE);
    title(canvas, at(wide / 2.0, TITLE), lists);
    if let Some(why) = lists.nobody {
        for (line, words) in nobody(why).into_iter().enumerate() {
            let middle = at(wide / 2.0, FIRST + PITCH * line as f32);
            canvas.text(middle, SMALL, words);
        }
        return;
    }
    for (line, ident) in lists.lines.iter().flatten().enumerate() {
        let left = at(LEFT, FIRST + PITCH * line as f32);
        let is_lit = lists.selected == Some(lists.above + line);
        if is_lit {
            let wide = canvas.width(LETTERS, ident) + 2.0;
            let ground = Rect::new(left.x - 1.0, left.y - PITCH / 2.0 + 1.0, wide, PITCH - 2.0);
            canvas.fill(ground, CYAN);
        }
        let colour = if is_lit { BLACK } else { WHITE };
        canvas.text_within(left, LETTERS.coloured(colour).left(), WIDE, ident);
    }
    let bar = Bar {
        x: at(BAR_X, 0.0).x,
        ends: BAR.map(|y| at(0.0, y).y),
        thumb: [5.0, 18.0],
    };
    scroll_bar::draw(canvas, &bar, [lists.above, LINES, lists.all]);
    if lists.may_lack {
        canvas.text(at(LEFT, FOOT), SMALL.left(), INCOMPLETE);
    }
}

/// Draws the name of the list, dark on cyan while the cursor is there, between the triangles.
fn title(canvas: &mut Canvas<'_>, middle: Point, lists: &Submenu) {
    let name = lists.list.name();
    let half = canvas.width(LETTERS, name) / 2.0 + 1.0;
    let is_lit = lists.selected.is_none();
    if is_lit {
        let ground = Rect::new(
            middle.x - half,
            middle.y - TITLE_HIGH / 2.0,
            2.0 * half,
            TITLE_HIGH,
        );
        canvas.fill(ground, CYAN);
    }
    let colour = if is_lit { BLACK } else { CYAN };
    canvas.text(middle, LETTERS.coloured(colour), name);
    let [gap, wide, high] = TRIANGLE;
    let [first, last] = [List::ALL.first(), List::ALL.last()];
    for (side, end) in [(-1.0, first), (1.0, last)] {
        let near = middle.x + side * (half + gap);
        let corners = [
            pt(near, middle.y - high / 2.0),
            pt(near, middle.y + high / 2.0),
            pt(near + side * wide, middle.y),
        ];
        let has_another = end != Some(&lists.list);
        canvas.polygon(&corners, if has_another { ANOTHER } else { NO_OTHER });
    }
}

/// Why the list of the nearest is empty, in two lines at most.
const fn nobody(why: Nobody) -> [&'static str; 2] {
    match why {
        Nobody::NoneNear => ["None Within 200nm", ""],
        Nobody::NoneListed => [NONE_LISTED, ""],
        Nobody::NoPosition => ["NO GPS POSITION", ""],
        Nobody::Unreadable => ["Navigation database", "cannot be read."],
    }
}

#[cfg(test)]
mod tests;
