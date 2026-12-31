// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Sky, ground and horizon behind everything, the scales of pitch and roll, the slip bar and the symbol
//! of the aircraft.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-2-3 and #fig-2-4, and compared with
//! #fig-5-83, which has the original size, to about half a unit. What is assumed says so.

mod notice;
mod steep;
pub(super) use steep::held as steep_held;

use avionics_afcs::demand::Commands;
use avionics_base::readings::Attitude;
use avionics_scales::scales::Mark;
use sim_glass::{Canvas, FaceId, LayerId, Point, Rect, Rgba8, Text, polar, pt};
use sim1000_avionics::attitude_notice::AttitudeNotice;
use sim1000_avionics::scales::Scale;

use super::autopilot::bars;
use super::svt;
use super::{NOSE, Scales};
use crate::FaceError;
use crate::colours::{BLACK, GROUND, LOST, SHADED, SKY, SKY_LOW, WHITE, YELLOW};
use crate::screen::SCREEN;
use sim1000_avionics::flight_display::svt::SvtView;
use sim1000_avionics::terrain::TerrainGrid;

/// How far the eye is from the screen, in units. The pitch scale is seen in perspective: its marks are
/// closest at the nose, and from the nose to one that is `a` degrees away it is this times the tangent
/// of `a`. That holds for each mark in 02177-03b#fig-2-3, #fig-2-53 and #fig-5-83 to a unit. Half the
/// height of the screen: up and down it shows 90 degrees. With synthetic vision it is another.
pub(super) const EYE: f32 = 384.0;
/// So many degrees above the horizon the sky has this colour. Between two of these it changes evenly, and beyond
/// them it does not.
const HAZE: [(f32, Rgba8); 4] = [
    (22.0, SKY),
    (12.3, Rgba8::rgb(25, 85, 255)),
    (8.4, Rgba8::rgb(45, 90, 247)),
    (1.8, SKY_LOW),
];
/// Farther from [`NOSE`] than any corner of the screen.
const FAR: f32 = 800.0;
/// The greatest angle from the nose of which a tangent is taken. The horizon has long left the screen.
const STEEP: f32 = 80.0;
/// The part of the screen in which the pitch scale is seen. Its upper edge stays level in a bank and
/// cuts marks and figures: 02177-03b#fig-2-4. That the lower one does the same, just above
/// the box of the heading, is assumed.
const PITCH_WINDOW: Rect = Rect::new(0.0, NOSE.y - 150.0, SCREEN.w, 257.0);
/// Half the length of a mark each ten degrees, five degrees and two and a half, at the nose.
const TENS: f32 = 54.4;
const FIVES: f32 = 27.5;
const SHORT: f32 = 14.1;
/// The edge of a figure, so that it reads on the sky and on the ground.
const RIM: (f32, Rgba8) = (1.4, BLACK);
/// From the end of a mark to its figure.
const GAP: f32 = 7.0;
/// The greatest pitch, straight up. The scale ends there and straight down.
const ZENITH: f32 = 90.0;
/// Radius of the arc of the roll scale.
const ROLL: f32 = 194.5;
/// How far the ticks of the roll scale go beyond the arc.
const LONG: f32 = 27.5;
const TICK: f32 = 13.0;
/// Width of the horizon and of the roll scale, and of the marks of the pitch scale.
const LINE: f32 = 2.0;
const MARK: f32 = 1.6;
/// How far the slip bar goes for 1 g. Assumed: its own width for a tenth, since the original prints no
/// measure.
const SLIP: f32 = 280.0;
/// The farthest that the slip bar goes. Assumed: twice its width.
const SLIP_END: f32 = 56.0;
/// The field that is crossed out without an attitude: 02177-03b#tab-1-1.
pub(super) const FIELD: Rect = Rect::new(NOSE.x - 194.0, NOSE.y - 218.0, 388.0, 340.0);

/// Draws the attitude, or what stands in its place.
/// Draws the attitude indicator with optional Synthetic Vision (SVT) backdrop and overlays.
pub(super) fn draw_with_svt(
    canvas: &mut Canvas<'_>,
    scales: &Scales,
    attitude: &Attitude,
    notice: Option<AttitudeNotice>,
    commands: Option<Commands>,
    svt: Option<(&SvtView, &TerrainGrid, bool)>,
) -> Result<(), FaceError> {
    if let Some(words @ (AttitudeNotice::StandStill | AttitudeNotice::WingsLevel)) = notice {
        let marked = still(canvas, scales, |colour| colour);
        notice::draw(canvas, words);
        return marked;
    }
    let pitch = attitude.pitch.valid().map(|pitch| pitch.0 as f32);
    let bank = attitude.bank.valid().map(|bank| bank.0 as f32);
    let (Some(pitch), Some(bank)) = (pitch, bank) else {
        return without(canvas, scales);
    };
    let svt_on = svt.filter(|(view, _, _)| view.active);
    // With the right wing down the horizon goes up at the right.
    let turned = -bank.to_radians();
    canvas.clipped(SCREEN, |canvas| {
        canvas.placed(NOSE, turned, |canvas| {
            canvas.layer(LayerId::Background);
            match svt_on {
                Some((view, terrain, host_svt)) => {
                    let line = down(pitch).clamp(-FAR, FAR);
                    if host_svt && steep_held(line, turned).is_none() {
                        canvas.line(pt(-FAR, line), pt(FAR, line), LINE, WHITE);
                    } else {
                        svt::draw_backdrop(canvas, pitch, turned, Some(view), terrain);
                    }
                }
                None => horizon(canvas, pitch, turned),
            }
        });
    });
    if let Some((view, _, host_svt)) = svt_on {
        svt::draw_overlays(canvas, view, pitch, bank, host_svt);
    }
    let mut marked = Ok(());
    canvas.clipped(PITCH_WINDOW, |canvas| {
        canvas.placed(NOSE, turned, |canvas| {
            canvas.layer(LayerId::Attitude);
            steep::chevrons(canvas, pitch);
            marked = pitch_scale(canvas, scales, pitch);
        });
    });
    marked?;
    canvas.layer(LayerId::Attitude);
    // The scale turns with the horizon, and the pointer stays at the top.
    canvas.placed(NOSE, turned, |canvas| {
        marked = roll_scale(canvas, scales, WHITE);
    });
    marked?;
    pointer(canvas, WHITE);
    // Assumed: without a side force there is no bar. One that stood still would say that there is no slip.
    if let Some(force) = attitude.side_force.valid() {
        slip_bar(canvas, force.0 as f32);
    }
    canvas.layer(LayerId::Guidance);
    // Below the symbol, which they never cover.
    if let Some(commands) = commands {
        bars::draw(canvas, commands, [pitch, bank]);
    }
    aircraft(canvas, |colour| colour);
    // Assumed: without an attitude the cross says enough, and the message of the fault has the rest.
    if let Some(words) = notice {
        notice::draw(canvas, words);
    }
    Ok(())
}

/// The crossed-out field. What does not depend on the attitude stands in it, the scale at zero.
fn without(canvas: &mut Canvas<'_>, scales: &Scales) -> Result<(), FaceError> {
    let mut marked = Ok(());
    canvas.layer(LayerId::Attitude);
    LOST.field(canvas, FIELD);
    canvas.clipped(FIELD, |canvas| {
        marked = still(canvas, scales, |colour| LOST.over(colour));
    });
    LOST.cross(canvas, FIELD);
    marked
}

/// The scale at zero with its pointer, and the symbol of the aircraft. `look` is what becomes of their colours.
fn still(
    canvas: &mut Canvas<'_>,
    scales: &Scales,
    look: impl Fn(Rgba8) -> Rgba8,
) -> Result<(), FaceError> {
    let mut marked = Ok(());
    canvas.layer(LayerId::Attitude);
    canvas.placed(NOSE, 0.0, |canvas| {
        marked = roll_scale(canvas, scales, look(WHITE));
    });
    pointer(canvas, look(WHITE));
    aircraft(canvas, look);
    marked
}

/// How far from the nose something stands that is `angle` degrees below it.
pub(super) fn down(angle: f32) -> f32 {
    EYE * angle.clamp(-STEEP, STEEP).to_radians().tan()
}

/// Sky and ground round the origin, with the horizon where a nose at `pitch` leaves it in a picture that
/// is `turned`.
fn horizon(canvas: &mut Canvas<'_>, pitch: f32, turned: f32) {
    let at = |angle: f32| down(angle).clamp(-FAR, FAR);
    let band = |top: f32, foot: f32| Rect::new(-FAR, top, 2.0 * FAR, foot - top);
    let line = at(pitch);
    if let Some(edge) = steep::held(line, turned) {
        // This is not where the horizon is, so it has no line: 02177-03b#fig-2-53.
        let sky = if edge > 0.0 { SKY } else { SKY_LOW };
        canvas.fill(band(-FAR, edge), sky);
        canvas.fill(band(edge, FAR), GROUND);
        return;
    }
    canvas.fill(band(-FAR, line), SKY);
    canvas.fill(band(line, FAR), GROUND);
    let mut foot = -FAR;
    for [(from, upper), (to, lower)] in HAZE.array_windows() {
        foot = at(pitch - to);
        canvas.shade(band(at(pitch - from), foot), *upper, *lower);
    }
    canvas.fill(band(foot, line), SKY_LOW);
    canvas.line(pt(-FAR, line), pt(FAR, line), LINE, WHITE);
}

fn pitch_scale(canvas: &mut Canvas<'_>, scales: &Scales, pitch: f32) -> Result<(), FaceError> {
    // Assumed: in a steep bank as far as the arc of the roll scale, so that no mark runs over a tape.
    let reach = (ROLL / EYE).atan().to_degrees();
    let view = [(pitch - reach).max(-ZENITH), (pitch + reach).min(ZENITH)];
    // What is farther from the nose is seen larger.
    let long = |half: f32, value: f32| half / (pitch - value).to_radians().cos();
    let kinds = || [Mark::Major, Mark::Minor].into_iter();
    let all = || kinds().flat_map(|kind| scales.of(Scale::Pitch, kind));
    for marks in all() {
        let half = match marks.every {
            10.0 => TENS,
            5.0 => FIVES,
            _ => SHORT,
        };
        for value in marks.between(view[0], view[1])? {
            // The horizon stands at zero, and a longer mark in place of a shorter one.
            let longer = all().any(|other| other.every > marks.every && other.has(value));
            if value != 0.0 && !longer {
                let (half, y) = (long(half, value), down(pitch - value));
                canvas.line(pt(-half, y), pt(half, y), MARK, WHITE);
            }
        }
    }
    let style = Text::new(FaceId::Bold, 14.0, WHITE);
    for marks in scales.of(Scale::Pitch, Mark::Label) {
        let values = marks.between(view[0], view[1])?;
        for value in values.filter(|value| *value != 0.0) {
            let figure = format!("{}", value.abs());
            let (out, y) = (long(TENS, value) + GAP, down(pitch - value));
            canvas.rimmed_text(pt(-out, y), style.right(), RIM, &figure);
            canvas.rimmed_text(pt(out, y), style.left(), RIM, &figure);
        }
    }
    Ok(())
}

/// The arc with its ticks and the triangle at zero, round the origin.
fn roll_scale(canvas: &mut Canvas<'_>, scales: &Scales, colour: Rgba8) -> Result<(), FaceError> {
    let origin = pt(0.0, 0.0);
    let ends = scales.of(Scale::Roll, Mark::Major);
    let end = ends.filter_map(|marks| marks.to).fold(0.0, f32::max);
    let sweep = [-end.to_radians(), 2.0 * end.to_radians()];
    canvas.arc(origin, ROLL, sweep, LINE, colour);
    scales.ticks(Scale::Roll, [-end, end], |value, mark| {
        // The triangle stands there.
        if value != 0.0 {
            let long = if mark == Mark::Major { LONG } else { TICK };
            let at = |out: f32| polar(origin, ROLL + out, value.to_radians());
            canvas.line(at(0.0), at(long), LINE, colour);
        }
    })?;
    triangle(canvas, pt(0.0, -196.5), -18.5, colour);
    Ok(())
}

/// The pointer under the arc.
fn pointer(canvas: &mut Canvas<'_>, colour: Rgba8) {
    triangle(canvas, pt(NOSE.x, NOSE.y - 192.0), 19.0, colour);
}

/// The bar under the pointer. It goes where a ball in a tube would: away from the force.
fn slip_bar(canvas: &mut Canvas<'_>, force: f32) {
    let aside = (-force * SLIP).clamp(-SLIP_END, SLIP_END);
    let corners = [
        (-12.3, -167.5),
        (12.3, -167.5),
        (15.7, -162.0),
        (-15.7, -162.0),
    ];
    let corners = corners.map(|(x, y)| pt(NOSE.x + aside + x, NOSE.y + y));
    canvas.polygon(&corners, WHITE);
}

/// A triangle with its point at `tip` and its foot, 19.5 units wide, `down` below that.
fn triangle(canvas: &mut Canvas<'_>, tip: Point, down: f32, colour: Rgba8) {
    let foot = tip.y + down;
    let corners = [tip, pt(tip.x + 9.75, foot), pt(tip.x - 9.75, foot)];
    canvas.polygon(&corners, colour);
}

/// The symbol of the aircraft: two wedges from the nose and a mark for each wing. `look` is what
/// becomes of its colours.
fn aircraft(canvas: &mut Canvas<'_>, look: impl Fn(Rgba8) -> Rgba8) {
    let [bright, shaded, edge] = [YELLOW, SHADED, BLACK].map(look);
    for side in [-1.0, 1.0] {
        let at = |x: f32, y: f32| pt(NOSE.x + side * x, NOSE.y + y);
        let foot = 29.5;
        let wedge = [NOSE, at(122.0, foot), at(68.0, foot)];
        canvas.edged_polygon(&wedge, shaded, 1.5, edge);
        canvas.polygon(&[NOSE, at(119.0, foot - 0.7), at(88.5, foot - 0.7)], bright);
        let bar = [
            at(164.0, 0.0),
            at(168.5, -4.3),
            at(211.0, -4.3),
            at(211.0, 4.3),
            at(168.5, 4.3),
        ];
        canvas.edged_polygon(&bar, bright, 1.5, edge);
        let below = [
            at(165.0, 0.8),
            at(210.0, 0.8),
            at(210.0, 3.6),
            at(168.8, 3.6),
        ];
        canvas.polygon(&below, shaded);
    }
}

#[cfg(test)]
mod tests;
