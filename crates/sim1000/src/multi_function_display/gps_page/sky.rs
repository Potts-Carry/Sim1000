// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The sky with the satellites, as one sees it who lies with the head to the south.

use avionics_base::readings::Reception;
use sim_glass::{Canvas, FaceId, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::gps_page::{GpsPage, InView};

use crate::box_edge;
use crate::colours::{BLACK, CYAN, GREEN, WHITE};
use crate::multi_function_display::named_box::{self, BOX_GROUND};

const WHOLE: Rect = Rect::new(176.5, 80.0, 257.0, 333.0);
const NAME_X: f32 = 198.0;
/// The button that says which way is up.
const NORTH: Rect = Rect::new(344.0, 84.0, 85.0, 23.0);
pub(super) const MIDDLE: Point = pt(304.5, 247.0);
/// The circle around what is overhead, and that of the horizon. Between the two the radius goes with the angle.
pub(super) const OVERHEAD: f32 = 12.0;
pub(super) const HORIZON: f32 = 115.5;
/// Half as wide and as high as the oval of a satellite, and so far its two wings reach.
const HALF: [f32; 2] = [16.0, 8.5];
const WING: f32 = 21.0;

const NAME: Text = Text::new(FaceId::Regular, 11.0, WHITE);
const NUMBER: Text = Text::new(FaceId::Regular, 8.5, BLACK);

/// So far from the middle stands what is so many degrees above the horizon.
fn radius(elevation_deg: f64) -> f32 {
    let down = 1.0 - elevation_deg.clamp(0.0, 90.0) as f32 / 90.0;
    OVERHEAD + (HORIZON - OVERHEAD) * down
}

fn place([azimuth, elevation]: [f64; 2]) -> Point {
    let (sin, cos) = (azimuth as f32).to_radians().sin_cos();
    let radius = radius(elevation);
    pt(MIDDLE.x + radius * sin, MIDDLE.y - radius * cos)
}

/// Draws the box.
pub(super) fn draw(canvas: &mut Canvas<'_>, page: &GpsPage) {
    named_box::draw(canvas, "Constellation", NAME_X, WHOLE);
    box_edge::draw(canvas, NORTH, 8.0, 1.0);
    canvas.text(NORTH.centre(), NAME, "North Up");
    for radius in [HORIZON, radius(45.0), OVERHEAD] {
        canvas.ring(MIDDLE, radius, 1.0, WHITE);
    }
    // Those that are not in use lie below those that are.
    let all = || page.satellites.iter().flatten();
    let rank = |one: &InView| match one.reception {
        Reception::Used => 2,
        Reception::Ready => 1,
        _ => 0,
    };
    for wanted in 0..3 {
        for one in all().filter(|one| rank(one) == wanted) {
            if let Some(toward) = one.toward {
                satellite(canvas, place(toward), one);
            }
        }
    }
}

fn satellite(canvas: &mut Canvas<'_>, at: Point, one: &InView) {
    let (colour, is_solid): (Rgba8, bool) = match one.reception {
        Reception::Used => (GREEN, true),
        Reception::Ready => (CYAN, true),
        Reception::Sought | Reception::Collecting | Reception::Excluded => (CYAN, false),
    };
    canvas.line(pt(at.x - WING, at.y), pt(at.x + WING, at.y), 1.0, colour);
    let [wide, high] = HALF;
    let oval: [Point; CORNERS] = std::array::from_fn(|corner| {
        let turn = corner as f32 / CORNERS as f32 * std::f32::consts::TAU;
        pt(at.x + wide * turn.cos(), at.y + high * turn.sin())
    });
    let ground = if is_solid { colour } else { BOX_GROUND };
    canvas.edged_polygon(&oval, ground, 1.0, colour);
    let ink = if is_solid { BLACK } else { colour };
    canvas.text(at, NUMBER.coloured(ink), &format!("{:03}", one.number));
}

/// The oval has so many corners, and one does not see them.
const CORNERS: usize = 20;
