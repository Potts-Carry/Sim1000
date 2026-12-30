// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How strong the signals of the satellites are.
//!
//! No source tells the scale of the bars. Assumed: the frame is as high as 60 decibel-hertz, so that a line stands for
//! 15.

use avionics_base::readings::Reception;
use sim_glass::{Canvas, FaceId, Rect, Rgba8, Text, pt};
use sim1000_avionics::gps_page::{GpsPage, InView};

use crate::colours::{BLACK, CYAN, GREEN, WHITE};
use crate::multi_function_display::named_box;

const WHOLE: Rect = Rect::new(176.0, 438.0, 821.0, 252.0);
const NAME_X: f32 = 198.0;
pub(super) const FRAME: Rect = Rect::new(185.0, 450.0, 804.0, 205.0);
/// The edge of the frame. Uncertain: worked out from the figure as printed.
const EDGE: Rgba8 = Rgba8::rgb(95, 95, 95);
pub(super) const FULL: f64 = 60.0;
const LINES: usize = 3;
/// The middle of the first bar, how far the next one is, and how wide one is. They stand closer together when there
/// would be no room for all.
const FIRST: f32 = 38.0;
const PITCH: f32 = 52.0;
const WIDE: f32 = 38.0 / PITCH;
/// How high the number and the letter in the bar stand.
const NUMBER_Y: f32 = 668.0;
const LETTER_Y: f32 = 638.0;
/// Where the number of those that there is no room for ends.
const LEFT_OUT_Y: f32 = 438.0;
/// How wide a square of a bar that is chequered is. It stays so in a narrower bar: many small ones would be more than
/// a scene has room for.
const SQUARE: f32 = 38.0 / 6.0;

const NAME: Text = Text::new(FaceId::Regular, 11.0, WHITE);
const LETTER: Text = Text::new(FaceId::Regular, 13.5, BLACK);

/// Draws the box.
pub(super) fn draw(canvas: &mut Canvas<'_>, page: &GpsPage) {
    named_box::draw(canvas, "GPS Signal Strength", NAME_X, WHOLE);
    canvas.frame(FRAME, 1.0, EDGE);
    for line in 1..=LINES {
        let y = FRAME.y + FRAME.h * line as f32 / (LINES + 1) as f32;
        canvas.line(pt(FRAME.x, y), pt(FRAME.right(), y), 1.0, WHITE);
    }
    let all = || page.satellites.iter().flatten();
    let pitch = PITCH.min(FRAME.w / all().count().max(1) as f32);
    let first = FRAME.x + if pitch < PITCH { pitch / 2.0 } else { FIRST };
    for (number, one) in all().enumerate() {
        let x = first + pitch * number as f32;
        let style = NAME.sized(NAME.size * pitch / PITCH);
        canvas.text(pt(x, NUMBER_Y), style, &format!("{:03}", one.number));
        bar(canvas, x, pitch * WIDE, one);
    }
    if page.left_out > 0 {
        let words = format!("+{}", page.left_out);
        let ground = Rect::new(FRAME.right() - 40.0, LEFT_OUT_Y - 7.0, 32.0, 14.0);
        canvas.fill(ground, named_box::GROUND);
        canvas.text(ground.centre(), NAME, &words);
    }
}

fn bar(canvas: &mut Canvas<'_>, x: f32, wide: f32, one: &InView) {
    let signal = one.signal.filter(|_| one.reception != Reception::Sought);
    let Some(signal) = signal else { return };
    let high = FRAME.h * (signal / FULL).clamp(0.0, 1.0) as f32;
    let foot = FRAME.y + FRAME.h - 1.0;
    let whole = Rect::new(x - wide / 2.0, foot - high, wide, high);
    match one.reception {
        Reception::Used => canvas.fill(whole, GREEN),
        Reception::Ready => canvas.fill(whole, CYAN),
        Reception::Collecting => {
            canvas.fill(whole, named_box::BOX_GROUND);
            canvas.frame(whole, 1.0, CYAN);
        }
        Reception::Excluded => chequer(canvas, whole),
        Reception::Sought => {}
    }
    let is_solid = matches!(one.reception, Reception::Used | Reception::Ready);
    if one.is_corrected && is_solid {
        canvas.text(pt(x, LETTER_Y), LETTER, "D");
    }
}

fn chequer(canvas: &mut Canvas<'_>, whole: Rect) {
    canvas.fill(whole, named_box::BOX_GROUND);
    let across = (whole.w / SQUARE).round().max(2.0);
    let side = whole.w / across;
    let rows = (whole.h / side).ceil() as usize;
    for row in 0..rows {
        let top = whole.y + side * row as f32;
        let high = side.min(whole.y + whole.h - top);
        for column in (row % 2..across as usize).step_by(2) {
            let left = whole.x + side * column as f32;
            canvas.fill(Rect::new(left, top, side, high), CYAN);
        }
    }
    canvas.frame(whole, 1.0, CYAN);
}
