// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the tapes of airspeed and altitude have in common: a strip that moves past a pointer at the
//! height of the nose, and the counter in that pointer.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-83, which has the original size, to about
//! half a unit. What is assumed says so.

use avionics_scales::rolling::Counter;
use avionics_scales::scales::Mark;
use glass_instruments::{Outer, Window, plate};
use sim_glass::{Canvas, FaceId, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::scales::Scale;

use super::{NOSE, Scales};
use crate::FaceError;
use crate::colours::{BLACK, LOST, WHITE};

/// The upper edge of both tapes and their height.
pub(super) const TOP: f32 = 115.0;
pub(super) const HEIGHT: f32 = 340.0;
/// The ground of a strip is painted in slices of this height. The two at its upper edge are one, which has the
/// corner.
const SLICE: f32 = 10.0;
/// To which part of its value the ground darkens the picture beside the pointer, and how much less is left with
/// every unit away from there.
const LEAVES: [f32; 2] = [0.80, 0.0013];
/// So much light goes with a value: the canvas mixes light.
const LIGHT: f32 = 2.2;
/// Width of a tick.
const TICK: f32 = 2.0;

/// Paints the ground of a strip, which lets the most of the picture through beside the pointer. With a `round`
/// corner that is the upper one at the left.
pub(super) fn ground(canvas: &mut Canvas<'_>, field: Rect, round: Option<f32>) {
    let paint = |part: Rect| {
        let [beside, less] = LEAVES;
        let left = beside - less * (part.centre().y - NOSE.y).abs();
        let hides = 255.0 * (1.0 - left.powf(LIGHT));
        Rgba8 {
            a: hides as u8,
            ..BLACK
        }
    };
    let first = Rect::new(field.x, field.y, field.w, 2.0 * SLICE);
    match round {
        Some(round) => {
            let corners = plate(first, Outer::Left, round, [true, false]);
            canvas.polygon(&corners, paint(first));
        }
        None => canvas.fill(first, paint(first)),
    }
    let mut y = first.bottom();
    while y < field.bottom() {
        let part = Rect::new(field.x, y, field.w, SLICE);
        canvas.fill(part, paint(part));
        y += SLICE;
    }
}

/// A strip whose marks move past the pointer, greater values from above.
pub(super) struct Tape {
    /// Its marks.
    pub(super) scale: Scale,
    /// Where it is seen. The pointer stands at the middle of its height.
    pub(super) field: Rect,
    /// Where every tick begins, at the edge that has them.
    pub(super) foot: f32,
    /// Where a long tick ends.
    pub(super) major: f32,
    /// Where a short tick ends.
    pub(super) minor: f32,
}

impl Tape {
    /// How much of the scale is in view.
    fn view(&self, scales: &Scales) -> f32 {
        let views = scales.of(self.scale, Mark::View);
        views.map(|view| view.every).fold(0.0, f32::max)
    }

    /// Where `value` stands while `now` is at the pointer.
    fn height(&self, view: f32, now: f32, value: f32) -> f32 {
        NOSE.y - (value - now) * self.field.h / view
    }

    /// Where a mark for `value` stands while `now` is at the pointer, also far beyond the field.
    pub(super) fn place(&self, scales: &Scales, now: f32, value: f32) -> f32 {
        self.height(self.view(scales), now, value)
    }

    /// Where a mark for `value` stands while `now` is at the pointer. One beyond the field is held at its
    /// edge.
    pub(super) fn held(&self, scales: &Scales, now: f32, value: f32) -> f32 {
        let y = self.place(scales, now, value);
        y.clamp(self.field.y, self.field.bottom())
    }

    /// Draws the ticks with `now` at the pointer. Nothing is seen beyond the field.
    pub(super) fn ticks(
        &self,
        canvas: &mut Canvas<'_>,
        scales: &Scales,
        now: f32,
        colour: Rgba8,
    ) -> Result<(), FaceError> {
        let view = self.view(scales);
        let ends = [now - view / 2.0, now + view / 2.0];
        let mut marked = Ok(());
        canvas.clipped(self.field, |canvas| {
            marked = scales.ticks(self.scale, ends, |value, mark| {
                let end = if mark == Mark::Major {
                    self.major
                } else {
                    self.minor
                };
                let y = self.height(view, now, value);
                canvas.line(pt(self.foot, y), pt(end, y), TICK, colour);
            });
        });
        marked?;
        Ok(())
    }

    /// Calls `label` with the height and the value of each figure in view.
    pub(super) fn figures(
        &self,
        canvas: &mut Canvas<'_>,
        scales: &Scales,
        now: f32,
        label: impl Fn(&mut Canvas<'_>, f32, f32),
    ) -> Result<(), FaceError> {
        let view = self.view(scales);
        for marks in scales.of(self.scale, Mark::Label) {
            // Of a figure at the edge a part is seen when its middle is already beyond it.
            let reach = (view + marks.every) / 2.0;
            let values = marks.between(now - reach, now + reach)?;
            canvas.clipped(self.field, |canvas| {
                for value in values {
                    label(canvas, self.height(view, now, value), value);
                }
            });
        }
        Ok(())
    }

    /// The crossed-out tape. Its ticks stand in it with `rest` at the pointer, and no figure does:
    /// 02177-03b#tab-1-1.
    pub(super) fn lost(
        &self,
        canvas: &mut Canvas<'_>,
        scales: &Scales,
        rest: f32,
    ) -> Result<(), FaceError> {
        LOST.field(canvas, self.field);
        self.ticks(canvas, scales, rest, LOST.over(WHITE))?;
        LOST.cross(canvas, self.field);
        Ok(())
    }
}

/// Half the height of the pointer where the wheels turn that seldom move.
const MAIN: f32 = 20.5;
/// Half its height where the lowest wheel turns.
const DRUM: f32 = 33.5;
/// Half the height of the notch with which it begins.
const NOTCH: f32 = 6.5;
/// Radius of its corners.
const ROUND: f32 = 2.5;
/// Width of its edge.
const EDGE: f32 = 1.2;
/// From the end of the window of the lowest wheel inwards the figures come out of the dark.
const DARK: f32 = 13.0;
/// Height of the figures of the higher wheels.
const TALL: f32 = 22.0;
/// From one of these wheels to the next.
const APART: f32 = 17.6;
/// From one figure of such a wheel to the next. Measured at the altimeter; that the airspeed has the same
/// is assumed.
const NEXT: f32 = 25.7;

/// The pointer with its counter.
pub(super) struct Pointer {
    /// From where to where the higher wheels are, across.
    pub(super) main: [f32; 2],
    /// Where the window of the lowest wheel ends, which begins beside them.
    pub(super) end: f32,
    /// How far out the tip is. It is at the left or at the right end.
    pub(super) tip: f32,
    /// The middle of the wheel next to the lowest.
    pub(super) beside: f32,
    /// Where a figure of the lowest wheel stands, and its letters.
    pub(super) rest: (f32, Text),
    /// From one figure of the lowest wheel to the next.
    pub(super) next: f32,
}

impl Pointer {
    /// Draws the pointer in the colour `ground`, without a figure.
    pub(super) fn body(&self, canvas: &mut Canvas<'_>, ground: Rgba8) {
        let [left, seam] = self.main;
        let foot = if self.tip > self.end { self.end } else { left };
        let at = |x: f32, y: f32| pt(x, NOSE.y + y);
        let notch = [at(foot, -NOTCH), at(self.tip, 0.0), at(foot, NOTCH)];
        // The corners clockwise, first those of the upper half.
        let [a, b, c, d] = [
            at(left, -MAIN),
            at(seam, -MAIN),
            at(seam, -DRUM),
            at(self.end, -DRUM),
        ];
        let [e, f, g, h] = [
            at(self.end, DRUM),
            at(seam, DRUM),
            at(seam, MAIN),
            at(left, MAIN),
        ];
        let window = [
            round(b, c, d),
            round(c, d, e),
            round(d, e, f),
            round(e, f, g),
        ];
        let [first, last] = [round(h, a, b), round(g, h, a)];
        canvas.polygon(&[&first[..], &[b, g], &last].concat(), ground);
        canvas.polygon(&window.concat(), ground);
        canvas.polygon(&notch, ground);
        let [upper_left, upper_right, lower_right, lower_left] = window;
        let mut edge = [&first[..], &[b], &upper_left, &upper_right].concat();
        if self.tip > self.end {
            edge.extend(notch);
        }
        edge.extend([&lower_right[..], &lower_left, &[g], &last].concat());
        if self.tip < left {
            edge.extend(notch.into_iter().rev());
        }
        canvas.outline(&edge, EDGE, WHITE);
    }

    fn window(&self) -> Rect {
        let [_, seam] = self.main;
        Rect::new(seam, NOSE.y - DRUM, self.end - seam, 2.0 * DRUM)
    }

    /// Draws what `counter` shows, in the colour `figures` on `ground`. `name` is how a figure of the lowest wheel is written. With `minus`
    /// a sign stands before the first figure.
    pub(super) fn count<const HIGHER: usize>(
        &self,
        canvas: &mut Canvas<'_>,
        [ground, figures]: [Rgba8; 2],
        counter: &Counter<HIGHER>,
        minus: bool,
        name: impl Fn(u8) -> String,
    ) {
        let (x, style) = self.rest;
        let part = self.window().inset(EDGE);
        let wheel = Window {
            part,
            rest: pt(x, NOSE.y),
            pitch: self.next,
            style: style.coloured(figures),
        };
        wheel.roll(
            canvas,
            counter.lowest.map(|(figure, above)| (name(figure), above)),
        );
        let clear = Rgba8 { a: 0, ..ground };
        let dark = |y: f32| Rect::new(part.x, y, part.w, DARK);
        canvas.shade(dark(part.y), ground, clear);
        canvas.shade(dark(part.bottom() - DARK), clear, ground);
        let style = Text::new(FaceId::Regular, TALL, figures);
        let mut x = self.beside;
        for wheel in &counter.higher {
            let mut wheel_figures = shown(wheel).peekable();
            if wheel_figures.peek().is_none() {
                break;
            }
            let wheel = Window {
                part: Rect::centred(pt(x, NOSE.y), APART, 2.0 * (MAIN - EDGE)),
                rest: pt(x, NOSE.y),
                pitch: NEXT,
                style,
            };
            wheel.roll(canvas, wheel_figures);
            x -= APART;
        }
        if minus {
            canvas.text(pt(x, NOSE.y), style, "-");
        }
    }
}

/// A right corner between two others, cut a little round.
fn round(before: Point, corner: Point, after: Point) -> [Point; 3] {
    // How far along each axis the corner gives way, towards the one and towards the other.
    let toward = |other: Point| {
        let part = |from: f32, to: f32| (to - from).clamp(-ROUND, ROUND);
        [part(corner.x, other.x), part(corner.y, other.y)]
    };
    let ([bx, by], [ax, ay]) = (toward(before), toward(after));
    // A quarter of a circle is this part of its radius from the corner of its square.
    let near = 1.0 - std::f32::consts::FRAC_1_SQRT_2;
    [
        pt(corner.x + bx, corner.y + by),
        pt(corner.x + (bx + ax) * near, corner.y + (by + ay) * near),
        pt(corner.x + ax, corner.y + ay),
    ]
}

/// The figures of a higher wheel that are seen. While it rests its next figure is not, though a part of
/// it would have room: 02177-03b#fig-2-8.
fn shown(figures: &[(Option<u8>, f64); 2]) -> impl Iterator<Item = (String, f64)> {
    let near = figures.iter().filter(|(_, above)| above.abs() < 1.0);
    near.filter_map(|(figure, above)| Some((figure.as_ref()?.to_string(), *above)))
}

/// Whether a sign still has room before the first figure.
pub(super) fn room_for_a_sign<const HIGHER: usize>(counter: &Counter<HIGHER>) -> bool {
    counter
        .higher
        .iter()
        .any(|figures| shown(figures).next().is_none())
}
