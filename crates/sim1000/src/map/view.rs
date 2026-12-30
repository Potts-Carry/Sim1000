// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What part of the earth is seen on a map, and where on the screen.

use avionics_base::earth::LatLon;
use sim_glass::{Canvas, MapProjection, Point, Rect, Rgba8, polar, pt};
use sim1000_avionics::map::{Line, Spot};

use super::line::{self, Chain};

/// How far a symbol reaches from its middle.
const SYMBOL: f32 = 9.0;
const THIN: f32 = 1.0;
/// The corners of a circle that is cut at the edge, degrees from one to the next, and how many there are.
const STEP_DEG: f32 = 4.0;
const STEPS: u8 = 90;

/// A round map: its middle and its radius.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Disc {
    pub(super) middle: Point,
    pub(super) radius: f32,
}

/// Where places fall on a map, within its edges.
///
/// A canvas can cut only to a rectangle, so what goes over the edge of a round map is cut here: lines at the edge, and
/// signs and names are there whole or not at all.
#[derive(Debug, Clone, Copy)]
pub(super) struct View {
    pub(super) projection: MapProjection,
    /// The rectangle round it.
    pub(super) window: Rect,
    pub(super) disc: Option<Disc>,
}

impl View {
    /// The place of this one on the screen. None: it is so near to a pole that it has none, requirement MAP-289.
    pub(super) fn at(&self, spot: Spot) -> Option<Point> {
        self.of(spot.place())
    }

    /// The same of a place that is known better.
    pub(super) fn of(&self, place: LatLon) -> Option<Point> {
        line::on_map(&self.projection, place)
    }

    /// This direction from true north, clockwise from straight up on the screen, radians.
    pub(super) fn turned(&self, true_deg: f64) -> f32 {
        self.projection.screen_angle(true_deg)
    }

    /// Whether a symbol there is seen, or a name that reaches so `far` from it.
    pub(super) fn shows(&self, at: Point, far: f32) -> bool {
        match self.disc {
            None => self.window.inset(-far).contains(at),
            Some(disc) => disc.holds(at, SYMBOL),
        }
    }

    /// Whether a name can stand in this field.
    pub(super) fn has_room(&self, field: Rect) -> bool {
        let (left, right) = (field.x, field.right());
        let corners = [left, right].map(|x| [pt(x, field.y), pt(x, field.bottom())]);
        self.disc
            .is_none_or(|disc| corners.iter().flatten().all(|at| disc.holds(*at, 0.0)))
    }

    /// The chains of a line, also where they go beyond the map.
    pub(super) fn whole(&self, line: &Line) -> Vec<Chain> {
        line::chains(line, &self.projection, self.window)
    }

    /// As far as they lie on it, or are cut by its window.
    pub(super) fn chains(&self, line: &Line) -> Vec<Chain> {
        self.cut(self.whole(line))
    }

    /// Places on such a chain that follow each other after `step`, with the direction there.
    pub(super) fn beads(&self, chain: &[Point], step: f32) -> Vec<(Point, f32)> {
        let mut beads = line::beads(chain, step, self.window);
        if let Some(disc) = self.disc {
            beads.retain(|(at, _)| disc.holds(*at, step / 2.0));
        }
        beads
    }

    /// Draws a thin circle round this place.
    pub(super) fn ring(&self, canvas: &mut Canvas<'_>, middle: Point, radius: f32, colour: Rgba8) {
        if self.disc.is_none() {
            canvas.ring(middle, radius, THIN, colour);
            return;
        }
        let corner = |step: u8| polar(middle, radius, (f32::from(step) * STEP_DEG).to_radians());
        self.path(canvas, (0..=STEPS).map(corner).collect(), colour);
    }

    /// Draws a thin line through these points.
    pub(super) fn path(&self, canvas: &mut Canvas<'_>, points: Chain, colour: Rgba8) {
        for chain in self.cut(vec![points]) {
            canvas.path(&chain, THIN, colour);
        }
    }

    /// These, as far as they lie on it.
    pub(super) fn cut(&self, chains: Vec<Chain>) -> Vec<Chain> {
        match self.disc {
            None => chains,
            Some(disc) => chains.iter().flat_map(|chain| disc.cut(chain)).collect(),
        }
    }
}

impl Disc {
    /// Whether what reaches so far from this place is on it.
    fn holds(self, at: Point, far: f32) -> bool {
        (at.x - self.middle.x).hypot(at.y - self.middle.y) <= self.radius - far
    }

    /// The parts of `chain` that lie on it.
    fn cut(self, chain: &[Point]) -> Vec<Chain> {
        let mut parts: Vec<Chain> = Vec::new();
        let mut goes_on = false;
        for (from, to) in chain.iter().zip(chain.iter().skip(1)) {
            let Some([first, last]) = self.within(*from, *to) else {
                goes_on = false;
                continue;
            };
            let at = |part: f64| {
                let (x, y) = (f64::from(to.x - from.x), f64::from(to.y - from.y));
                pt(
                    (f64::from(from.x) + x * part) as f32,
                    (f64::from(from.y) + y * part) as f32,
                )
            };
            if !goes_on {
                parts.push(vec![at(first)]);
            }
            if let Some(part) = parts.last_mut() {
                part.push(at(last));
            }
            goes_on = last >= 1.0;
        }
        parts
    }

    /// Where the way between two places comes onto it and where it leaves it, as parts of that way. None: it passes by.
    fn within(self, from: Point, to: Point) -> Option<[f64; 2]> {
        // A leg can be a million pixels long, whose square has more figures than the smaller numbers hold.
        let [x, y] = [to.x - from.x, to.y - from.y].map(f64::from);
        let [left, up] = [from.x - self.middle.x, from.y - self.middle.y].map(f64::from);
        let radius = f64::from(self.radius);
        let (square, along) = (x * x + y * y, x * left + y * up);
        let rest = along * along - square * (left * left + up * up - radius * radius);
        if square <= 0.0 || rest <= 0.0 {
            return None;
        }
        let part = |root: f64| (root - along) / square;
        let (first, last) = (part(-rest.sqrt()).max(0.0), part(rest.sqrt()).min(1.0));
        (first < last).then_some([first, last])
    }
}

#[cfg(test)]
mod tests;
