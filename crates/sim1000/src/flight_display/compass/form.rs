// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The two forms of the compass: the whole card, and the larger one with a map, whose foot the band hides.
//!
//! Places and sizes are derived: those of the whole card are measured in 02177-03b#fig-5-83 and #fig-2-16, which have
//! the original size, and those of its turn in #fig-2-20, to about half a unit; those of the card with a map in
//! #fig-2-17, #fig-5-2 and #fig-5-15.

use glass_instruments::{Arrowhead, Card, Letters, Tick, Trend, TurnScale};
use sim_glass::{Canvas, FaceId, Point, Rect, Text, polar, pt};
use sim1000_avionics::scales::Scale;

use crate::colours::{BLACK, CARD, MAGENTA, WHITE};
use crate::flight_display::NOSE;

/// The middle of the whole card, under the nose.
pub(super) const CENTRE: Point = pt(NOSE.x, 581.0);
/// The radius of that card.
pub(super) const RADIUS: f32 = 142.5;
/// The middle and the radius of the card with a map.
const LARGE: Point = pt(CENTRE.x, 640.5);
const LARGE_RADIUS: f32 = 174.5;
/// The marks that stand still, at each of these angles from the lubber line.
const FIXED_AT: [f32; 4] = [-90.0, -45.0, 45.0, 90.0];
const FIXED: Tick = white(146.7, 160.5, 2.8);
/// On the card with a map they are triangles: how far their foot and their tip are from the middle, and half their
/// foot.
const INWARD: [f32; 3] = [LARGE_RADIUS, 161.0, 5.0];
const INWARD_EDGE: f32 = 1.0;

/// How the compass is laid out.
pub(super) struct Form {
    /// The middle of the card, and its radius.
    pub(super) centre: Point,
    pub(super) radius: f32,
    /// The box with the heading.
    pub(super) heading: Rect,
    /// Half the foot of the lubber line, and the height of its tip.
    pub(super) lubber: (f32, f32),
    /// The bug: how far its outer and its inner edge and the tip of its notch are from the middle; half its width, and
    /// half that of the notch.
    pub(super) bug: [f32; 3],
    pub(super) bug_half: [f32; 2],
    pub(super) rose: Card<Scale>,
    pub(super) turn: TurnScale<Scale>,
    pub(super) trend: Trend,
    /// It has a map.
    pub(super) has_map: bool,
}

const fn white(from: f32, to: f32, width: f32) -> Tick {
    Tick {
        from,
        to,
        width,
        colour: WHITE,
    }
}

const LETTERS: Letters = Letters {
    radius: 113.5,
    style: Text::new(FaceId::Regular, 14.7, WHITE),
    cardinal: Text::new(FaceId::Bold, 16.5, WHITE),
    edge: BLACK,
};

impl Form {
    /// The whole card.
    pub(super) const WHOLE: Self = Self {
        centre: CENTRE,
        radius: RADIUS,
        heading: Rect::new(CENTRE.x - 41.7, 396.0, 83.4, 33.3),
        lubber: (7.0, 446.5),
        bug: [140.0, 128.0, 132.5],
        bug_half: [11.4, 5.3],
        rose: Card {
            scale: Scale::Compass,
            centre: CENTRE,
            major: white(128.3, RADIUS, 1.6),
            minor: white(135.2, RADIUS, 1.6),
            letters: LETTERS,
        },
        turn: TurnScale {
            scale: Scale::Turn,
            centre: CENTRE,
            ring: [RADIUS, 167.5],
            end: 24.0,
            ground: CARD,
            // It goes to the box of the heading. Whether it goes on behind it no figure shows.
            half: white(146.0, 153.5, 1.6),
            standard: white(146.0, 161.5, 1.6),
            half_to: 9.0,
        },
        trend: Trend {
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
        },
        has_map: false,
    };
    /// The card with a map.
    pub(super) const WITH_MAP: Self = Self {
        centre: LARGE,
        radius: LARGE_RADIUS,
        heading: Rect::new(CENTRE.x - 42.0, 425.5, 84.0, 33.3),
        lubber: (9.6, 476.5),
        bug: [168.0, 156.5, 161.0],
        bug_half: [13.5, 6.3],
        rose: Card {
            scale: Scale::Compass,
            centre: LARGE,
            major: white(160.3, LARGE_RADIUS, 1.6),
            minor: white(167.5, LARGE_RADIUS, 1.6),
            letters: Letters {
                radius: 151.4,
                ..LETTERS
            },
        },
        turn: TurnScale {
            centre: LARGE,
            ring: [LARGE_RADIUS, 196.0],
            half: white(178.0, 183.0, 1.6),
            standard: white(178.0, 192.3, 1.6),
            ..Self::WHOLE.turn
        },
        trend: Trend {
            centre: LARGE,
            radius: 181.0,
            ..Self::WHOLE.trend
        },
        has_map: true,
    };

    /// What is crossed out of the box of the heading without one; a piece at each side stays: 02177-03b#tab-1-1.
    pub(super) const fn field(&self) -> Rect {
        let its = self.heading;
        Rect::new(its.x + 8.0, its.y, its.w - 16.0, its.h)
    }

    /// Draws the marks that stand still.
    pub(super) fn fixed(&self, canvas: &mut Canvas<'_>) {
        for angle in FIXED_AT {
            if self.has_map {
                let [foot, tip, half] = INWARD;
                let angle = angle.to_radians();
                let side = angle + core::f32::consts::FRAC_PI_2;
                let at = polar(self.centre, foot, angle);
                let corners = [
                    polar(self.centre, tip, angle),
                    polar(at, half, side),
                    polar(at, -half, side),
                ];
                canvas.edged_polygon(&corners, WHITE, INWARD_EDGE, BLACK);
            } else {
                FIXED.draw(canvas, self.centre, angle);
            }
        }
    }
}
