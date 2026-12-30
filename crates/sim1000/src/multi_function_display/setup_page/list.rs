// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The lists from which the crew chooses what a field of the data bar tells, and a profile. Each opens with the first
//! click: 02177-03b#s5-1-changing-a-field-in-the-mfd-navigation-data-bar, 02177-03b#s1-4-crew-profiles. No figure
//! shows one, so that its place under the field, its size and its colours are assumed.

use sim_glass::{Canvas, FaceId, LayerId, Point, Rect, Text, pt};
use sim1000_avionics::data_bar::Item;
use sim1000_avionics::setup::DataBar;
use sim1000_avionics::setup_page::{Field, SetupPage};

use super::{DATA_BAR, profiles};
use crate::colours::{BLACK, CYAN, WHITE};
use crate::scroll_bar::{self, Bar};
use crate::submenu::{EDGE, GROUND};

/// How many of them it has at a time, and from one to the next.
const LINES: usize = 8;
const PITCH: f32 = 20.0;
const EDGE_WIDTH: f32 = 2.0;
/// The width of that for the bar, and how far above its first and below its last line a list goes.
const WIDE: f32 = 78.0;
const MARGIN: f32 = 6.0;
/// From the left edge to the names, and from the right edge to the end of their ground and to the scroll bar.
const LEFT: f32 = 9.0;
const BESIDE: f32 = 26.0;
const BAR: f32 = 10.0;
const NAME: Text = Text::new(FaceId::Regular, 13.5, WHITE).left();

/// What a list has.
pub(super) struct Names<'a> {
    /// Its upper left corner and its width.
    pub(super) at: Point,
    pub(super) wide: f32,
    /// Those that are seen.
    pub(super) names: Vec<&'a str>,
    /// Which of these is chosen.
    pub(super) lit: usize,
    /// How many are above them, and how many there are.
    pub(super) above: usize,
    pub(super) all: usize,
}

impl Names<'_> {
    fn field(&self) -> Rect {
        let high = PITCH.mul_add(self.names.len() as f32, 2.0 * MARGIN);
        Rect::new(self.at.x, self.at.y, self.wide, high)
    }
}

/// What is chosen for a field of the data bar.
fn items(page: &SetupPage) -> Option<Names<'static>> {
    let cursor = page.cursor.filter(|cursor| cursor.chooses)?;
    let DataBar(items) = page.setup.data_bar;
    let mut fields = (0..).zip(Field::OF_THE_BAR.into_iter().zip(items));
    let (number, (_, chosen)) = fields.find(|(_, (field, _))| *field == cursor.field)?;
    let line = DATA_BAR.line(number);
    let all = Item::ALL.len();
    let at = Item::ALL.into_iter().position(|item| item == chosen);
    let at = at.unwrap_or_default();
    let above = at.saturating_sub(LINES / 2).min(all - LINES);
    let names = Item::ALL.into_iter().skip(above).take(LINES);
    Some(Names {
        at: pt(line.left + super::pen::WIDE - WIDE, line.y + 12.0),
        wide: WIDE,
        names: names.map(Item::name).collect(),
        lit: at - above,
        above,
        all,
    })
}

fn open(page: &SetupPage) -> Option<Names<'_>> {
    profiles::list(page).or_else(|| items(page))
}

/// Where the list is, while one is open.
pub(in crate::multi_function_display) fn field(page: &SetupPage) -> Option<Rect> {
    open(page).map(|names| names.field())
}

/// Draws the list, in which the one that is chosen is dark on cyan.
pub(in crate::multi_function_display) fn draw(canvas: &mut Canvas<'_>, page: &SetupPage) {
    let Some(shown) = open(page) else {
        return;
    };
    canvas.layer(LayerId::Annunciation);
    let field = shown.field();
    let edge = field.inset(EDGE_WIDTH / 2.0);
    canvas.rounded(edge, 3.0, Some(GROUND), Some((EDGE_WIDTH, EDGE)));
    let wide = field.w - LEFT - BESIDE;
    let mut y = field.y + MARGIN + PITCH / 2.0;
    for (place, name) in shown.names.iter().enumerate() {
        let is_lit = place == shown.lit;
        if is_lit {
            let ground = Rect::new(field.x + LEFT - 3.0, y - PITCH / 2.0, wide + 3.0, PITCH);
            canvas.fill(ground, CYAN);
        }
        let colour = if is_lit { BLACK } else { WHITE };
        canvas.text_within(pt(field.x + LEFT, y), NAME.coloured(colour), wide, name);
        y += PITCH;
    }
    let bar = Bar {
        x: field.right() - BAR,
        ends: [field.y + 12.0, field.y + field.h - 12.0],
        thumb: [5.0, 18.0],
    };
    scroll_bar::draw(canvas, &bar, [shown.above, shown.names.len(), shown.all]);
}
