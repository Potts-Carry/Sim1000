// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The list from which the crew chooses what a field of the data bar tells. It opens with the first click:
//! 02177-03b#s5-1-changing-a-field-in-the-mfd-navigation-data-bar. No figure shows it, so that its place under
//! the field, its size and its colours are assumed.

use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::data_bar::Item;
use sim1000_avionics::setup::DataBar;
use sim1000_avionics::setup_page::{Field, SetupPage};

use super::DATA_BAR;
use crate::colours::{BLACK, CYAN, WHITE};
use crate::scroll_bar::{self, Bar};
use crate::submenu::{EDGE, GROUND};

/// How many of them it has at a time, and from one to the next.
const LINES: usize = 8;
const PITCH: f32 = 20.0;
const EDGE_WIDTH: f32 = 2.0;
/// Its width, and how far above its first and below its last line it goes.
const WIDE: f32 = 78.0;
const MARGIN: f32 = 6.0;
/// From the left edge to the names, the width of their ground, and from the right edge to the scroll bar.
const LEFT: f32 = 9.0;
const LIT: f32 = 46.0;
const BAR: f32 = 10.0;
const NAME: Text = Text::new(FaceId::Regular, 13.5, WHITE).left();

/// The field for which something is chosen: the place that the list has under it, and what is chosen.
fn open(page: &SetupPage) -> Option<(Rect, Item)> {
    let cursor = page.cursor.filter(|cursor| cursor.chooses)?;
    let DataBar(items) = page.setup.data_bar;
    let mut fields = (0..).zip(Field::OF_THE_BAR.into_iter().zip(items));
    let (number, (_, item)) = fields.find(|(_, (field, _))| *field == cursor.field)?;
    let line = DATA_BAR.line(number);
    let high = PITCH.mul_add(LINES as f32, 2.0 * MARGIN);
    let left = line.left + super::pen::WIDE - WIDE;
    Some((Rect::new(left, line.y + 12.0, WIDE, high), item))
}

/// Where the list is, while it is open.
pub(in crate::multi_function_display) fn field(page: &SetupPage) -> Option<Rect> {
    open(page).map(|(field, _)| field)
}

/// Draws the list, in which the one that is chosen is dark on cyan.
pub(in crate::multi_function_display) fn draw(canvas: &mut Canvas<'_>, page: &SetupPage) {
    let Some((field, chosen)) = open(page) else {
        return;
    };
    canvas.layer(LayerId::Annunciation);
    let inset = EDGE_WIDTH / 2.0;
    let edge = Rect::new(
        field.x + inset,
        field.y + inset,
        field.w - EDGE_WIDTH,
        field.h - EDGE_WIDTH,
    );
    canvas.rounded(edge, 3.0, Some(GROUND), Some((EDGE_WIDTH, EDGE)));
    let all = Item::ALL.len();
    let at = Item::ALL.into_iter().position(|item| item == chosen);
    let above = at.unwrap_or_default().saturating_sub(LINES / 2);
    let above = above.min(all - LINES);
    let mut y = field.y + MARGIN + PITCH / 2.0;
    for item in Item::ALL.into_iter().skip(above).take(LINES) {
        let is_lit = item == chosen;
        if is_lit {
            let ground = Rect::new(field.x + LEFT - 3.0, y - PITCH / 2.0, LIT, PITCH);
            canvas.fill(ground, CYAN);
        }
        let colour = if is_lit { BLACK } else { WHITE };
        canvas.text(pt(field.x + LEFT, y), NAME.coloured(colour), item.name());
        y += PITCH;
    }
    let bar = Bar {
        x: field.right() - BAR,
        ends: [field.y + 12.0, field.y + field.h - 12.0],
        thumb: [5.0, 18.0],
    };
    scroll_bar::draw(canvas, &bar, [above, LINES, all]);
}
