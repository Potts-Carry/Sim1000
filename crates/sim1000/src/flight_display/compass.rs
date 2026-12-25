// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The compass: the card that turns with the heading, the heading in figures, the track and the turn.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-83 and #fig-2-16, which have the original
//! size, those of the turn in #fig-2-20 and those of the track in #fig-2-18, to about half a unit. What is
//! assumed says so.
//!
//! Not here yet: the card with a map; the selected heading and the selected course with their boxes; the
//! course pointer with its deviation; the bearing pointers and their ring; and headings from true north.

use avionics_base::readings::{Bearing, DegreesPerSecond, Reading};
use glass_instruments::{Arrowhead, Card, Letters, Tick, Trend, TurnScale, whole_degrees};
use sim_glass::{Canvas, FaceId, LayerId, Point, Rect, Text, pt};
use sim1000_avionics::scales::Scale;

use super::{NOSE, Scales};
use crate::FaceError;
use crate::colours::{BLACK, CARD, LOST, MAGENTA, POINTER, WHITE};

/// The middle of the card, under the nose.
const CENTRE: Point = pt(NOSE.x, 581.0);
/// The radius of the card.
const RADIUS: f32 = 142.5;
/// The box with the heading.
const BOX: Rect = Rect::new(CENTRE.x - 41.7, 396.0, 83.4, 33.3);
/// What is crossed out of it without a heading; a piece at each side stays: 02177-03b#tab-1-1.
pub(super) const FIELD: Rect = Rect::new(BOX.x + 8.0, BOX.y, BOX.w - 16.0, BOX.h);
/// Half the foot of the lubber line, and the height of its tip.
const LUBBER: (f32, f32) = (7.0, 446.5);
/// Half the length and half the width of the diamond of the track.
const DIAMOND: [f32; 2] = [10.7, 4.8];

const fn white(from: f32, to: f32, width: f32) -> Tick {
    Tick {
        from,
        to,
        width,
        colour: WHITE,
    }
}

const ROSE: Card<Scale> = Card {
    scale: Scale::Compass,
    centre: CENTRE,
    major: white(128.3, RADIUS, 1.6),
    minor: white(135.2, RADIUS, 1.6),
    letters: Letters {
        radius: 113.5,
        style: Text::new(FaceId::Regular, 14.7, WHITE),
        cardinal: Text::new(FaceId::Bold, 16.5, WHITE),
        edge: BLACK,
    },
};
/// The mark that stands still at each of these angles from the lubber line.
const FIXED: Tick = white(146.7, 160.5, 2.8);
const FIXED_AT: [f32; 4] = [-90.0, -45.0, 45.0, 90.0];
const TURN: TurnScale<Scale> = TurnScale {
    scale: Scale::Turn,
    centre: CENTRE,
    ring: [RADIUS, 167.5],
    end: 24.0,
    ground: CARD,
    // It goes to the box of the heading. Whether it goes on behind it no figure shows.
    half: white(146.0, 153.5, 1.6),
    standard: white(146.0, 161.5, 1.6),
    half_to: 9.0,
};
const TREND: Trend = Trend {
    centre: CENTRE,
    radius: 149.0,
    width: 5.5,
    colour: MAGENTA,
    seconds: 6.0,
    fastest: 4.0,
    head: Arrowhead {
        ahead: 5.8,
        half: 6.5,
    },
};

/// What the compass shows.
pub(super) struct Shown {
    pub(super) heading: Reading<Bearing>,
    pub(super) track: Reading<Bearing>,
    pub(super) turn: Reading<DegreesPerSecond>,
}

/// Draws the compass, or what is left of it without a heading.
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    scales: &Scales,
    shown: &Shown,
) -> Result<(), FaceError> {
    let heading = shown.heading.valid().map(|heading| heading.0 as f32);
    canvas.layer(LayerId::Tapes);
    canvas.disc(CENTRE, RADIUS, CARD);
    for angle in FIXED_AT {
        FIXED.draw(canvas, CENTRE, angle);
    }
    TURN.draw(canvas, scales)?;
    // Assumed: without a heading the ticks stand as they do at north and have no letters. Nothing then
    // says a direction.
    ROSE.draw_ticks(canvas, scales, heading.unwrap_or_default())?;
    let Some(heading) = heading else {
        aircraft(canvas);
        frame(canvas);
        LOST.field(canvas, FIELD);
        LOST.cross(canvas, FIELD);
        return Ok(());
    };
    ROSE.draw_letters(canvas, scales, heading)?;
    aircraft(canvas);
    canvas.layer(LayerId::Guidance);
    if let Some(track) = shown.track.valid() {
        diamond(canvas, track.0 as f32 - heading);
    }
    // Assumed: without a rate there is no arc, as in straight flight. The scale has nothing else for it.
    if let Some(turn) = shown.turn.valid() {
        TREND.draw(canvas, turn.0 as f32);
    }
    lubber_line(canvas);
    frame(canvas);
    if let Some(degrees) = whole_degrees(heading) {
        let style = Text::new(FaceId::Regular, 22.0, WHITE);
        canvas.text(BOX.centre(), style, &format!("{degrees:03}\u{b0}"));
    }
    Ok(())
}

/// The box of the heading, empty.
fn frame(canvas: &mut Canvas<'_>) {
    canvas.fill(BOX, POINTER);
    let corners = [
        pt(BOX.x, BOX.y),
        pt(BOX.right(), BOX.y),
        pt(BOX.right(), BOX.bottom()),
        pt(BOX.x, BOX.bottom()),
    ];
    canvas.outline(&corners, 1.0, WHITE);
}

/// The track, `angle` degrees to the right of the heading.
fn diamond(canvas: &mut Canvas<'_>, angle: f32) {
    let [long, wide] = DIAMOND;
    canvas.placed(CENTRE, angle.to_radians(), |canvas| {
        let corners = [
            pt(0.0, -RADIUS - long),
            pt(wide, -RADIUS),
            pt(0.0, -RADIUS + long),
            pt(-wide, -RADIUS),
        ];
        canvas.polygon(&corners, MAGENTA);
    });
}

/// The triangle under the box of the heading, whose tip stands at it.
fn lubber_line(canvas: &mut Canvas<'_>) {
    let (half, tip) = LUBBER;
    let foot = BOX.bottom();
    let corners = [
        pt(CENTRE.x - half, foot),
        pt(CENTRE.x + half, foot),
        pt(CENTRE.x, tip),
    ];
    canvas.polygon(&corners, WHITE);
}

/// The symbol of the aircraft in the middle, which stands still.
fn aircraft(canvas: &mut Canvas<'_>) {
    let body = [(1.0, -19.5), (3.4, -15.0), (3.4, 14.0)];
    let wings = [(3.4, -6.0), (18.0, -1.0), (18.0, 2.0), (3.4, 2.4)];
    let tail = [(3.4, 12.5), (8.0, 16.0), (8.0, 18.5)];
    for half in [&body[..], &wings, &tail] {
        // The right half from the front to the back, and the left one back again.
        let right = half.iter().map(|(x, y)| (*x, *y));
        let left = half.iter().rev().map(|(x, y)| (-x, *y));
        let corners: Vec<Point> = right
            .chain(left)
            .map(|(x, y)| pt(CENTRE.x + x, CENTRE.y + y))
            .collect();
        canvas.polygon(&corners, WHITE);
    }
}

#[cfg(test)]
mod tests;
