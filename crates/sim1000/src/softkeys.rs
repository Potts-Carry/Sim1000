// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The labels of the softkeys along the lower edge.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-83, which has the original size, to
//! about half a unit, the bar that is on in #fig-4-21, and the word beside a label that says which choice is taken in
//! #fig-8-1.
//!
//! Not here yet: the colour of a word within a label.

use sim_glass::{Canvas, FaceId, LayerId, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::softkeys::levels::{Look, Row, Softkey};

use crate::bar;
use crate::colours::{BLACK, CYAN, IDLE, KEY_ON, WHITE};
use crate::menu_options::WITH_SIGN;
use crate::screen::SCREEN;

/// The whole strip.
pub(super) const FIELD: Rect = Rect::new(0.0, 737.5, SCREEN.w, SCREEN.h - 737.5);
/// The left edge of the first key, and from one key to the next.
const FIRST: f32 = 2.0;
const KEYS: u8 = 12;
const PITCH: f32 = 85.1;
/// The gap between two keys, the radius of the upper corners, and how far down a key that is on is shaded. One that
/// is not is shaded to its foot.
const BETWEEN: f32 = 1.6;
const ROUND: f32 = 4.0;
const SHADED: f32 = 9.0;
/// The middle of the labels, and the most room for one.
const Y: f32 = 751.8;
const ROOM: f32 = 78.0;
/// The bar under a label.
const BAR: [f32; 2] = [32.0, 4.2];
const LABEL: Text = Text::new(FaceId::Regular, 12.0, WHITE);
/// From the letters to the sign of the direct-to, how long that is, and how far into it its letter begins. Derived:
/// 02177-03b#fig-5-57.
const SIGN: [f32; 3] = [9.5, 25.0, 7.5];

/// From the left edge of a key to its label where a choice stands beside it, and from that to the right edge.
const BESIDE: [f32; 2] = [3.5, 5.3];

const EDGE: Rgba8 = Rgba8::rgb(123, 123, 123);
const KEY: [Rgba8; 2] = [Rgba8::rgb(70, 70, 70), Rgba8::rgb(0, 0, 0)];
const MARKED: [Rgba8; 2] = [Rgba8::rgb(252, 253, 255), Rgba8::rgb(213, 242, 249)];
const OFF: Rgba8 = Rgba8::rgb(108, 109, 109);
/// The grounds of a warning and of a caution, which are not shaded: 02177-03b#fig-a-3.
pub(crate) const WARNING: Rgba8 = Rgba8::rgb(255, 0, 0);
pub(crate) const CAUTION: Rgba8 = Rgba8::rgb(255, 255, 0);

/// Draws every key. A slot without one is a blank key.
pub(super) fn draw(canvas: &mut Canvas<'_>, row: &Row) {
    canvas.layer(LayerId::Annunciation);
    canvas.fill(FIELD, BLACK);
    let mut left = FIRST;
    for key in row {
        let place = Rect::new(left, FIELD.y, PITCH - BETWEEN, FIELD.h);
        let look = key.map(|key| key.look).unwrap_or_default();
        ground(canvas, place, look);
        if let Some(key) = key {
            label(canvas, place, key);
        }
        left += PITCH;
    }
}

/// The softkey whose label is at `at`, in units of the original screen; counted from the left and from one.
/// It is there on either display, whether the key has a label or not. The gap to the next key belongs to the
/// key.
#[must_use]
pub fn softkey_at(at: Point) -> Option<u8> {
    let within = at.y >= FIELD.y && at.y < FIELD.y + FIELD.h && at.x >= FIRST;
    // The first key that ends to the right of it.
    let mut slots = 1..=KEYS;
    slots.find(|slot| within && at.x < FIRST + PITCH * f32::from(*slot))
}

fn ground(canvas: &mut Canvas<'_>, place: Rect, look: Look) {
    let [top, low] = match look {
        Look::Plain | Look::Subdued => KEY,
        Look::Marked => MARKED,
        Look::Warning => [WARNING; 2],
        Look::Caution => [CAUTION; 2],
    };
    // The lower corners lie beyond the edge of the screen.
    let whole = Rect::new(place.x, place.y, place.w, place.h + 2.0 * ROUND);
    canvas.clipped(place, |canvas| {
        canvas.rounded(whole, ROUND, Some(low), None);
        let within = |high| Rect::new(place.x + 1.0, place.y + ROUND, place.w - 2.0, high);
        if matches!(look, Look::Plain | Look::Subdued) {
            canvas.gloss(within(place.h - ROUND), top, low);
        } else {
            canvas.shade(within(SHADED), top, low);
        }
        canvas.rounded(whole, ROUND, None, Some((1.0, EDGE)));
    });
}

fn label(canvas: &mut Canvas<'_>, place: Rect, key: &Softkey) {
    let style = match key.look {
        Look::Plain => LABEL,
        Look::Subdued => LABEL.coloured(IDLE),
        Look::Marked | Look::Caution => Text::new(FaceId::Bold, 12.0, BLACK),
        Look::Warning => Text::new(FaceId::Bold, 12.0, WHITE),
    };
    let x = place.centre().x;
    if let Some(choice) = key.choice {
        let [before, after] = BESIDE;
        canvas.text(pt(place.x + before, Y), style.left(), key.label);
        let taken = LABEL.coloured(CYAN).right();
        canvas.text(pt(place.right() - after, Y), taken, choice);
    } else if key.label == WITH_SIGN {
        let [gap, length, inside] = SIGN;
        let word = canvas.width(style, key.label);
        let left = x - (word + gap + length) / 2.0;
        canvas.text(pt(left, Y), style.left(), key.label);
        let foot = pt(left + word + gap, Y);
        bar::direct_sign(canvas, foot, [length, inside], style);
    } else {
        canvas.text_within(pt(x, Y), style, ROOM, key.label);
    }
    if let Some(on) = key.bar {
        let [width, height] = BAR;
        let bar = Rect::new(x - width / 2.0, SCREEN.h - height, width, height);
        canvas.fill(bar, if on { KEY_ON } else { OFF });
    }
}

#[cfg(test)]
mod tests;
