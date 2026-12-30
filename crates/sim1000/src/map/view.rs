// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What part of the earth is seen on a map, and where on the screen.

use avionics_base::earth::LatLon;
use sim_glass::{MapProjection, Point, Rect};
use sim1000_avionics::map::{Line, Spot};

use super::line::{self, Chain};

/// Where places fall on a map, within its edges.
#[derive(Debug, Clone, Copy)]
pub(super) struct View {
    pub(super) projection: MapProjection,
    pub(super) window: Rect,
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
        self.window.inset(-far).contains(at)
    }

    /// The chains of a line, also where they go beyond the map.
    pub(super) fn chains(&self, line: &Line) -> Vec<Chain> {
        line::chains(line, &self.projection, self.window)
    }

    /// Places on such a chain that follow each other after `step`, with the direction there.
    pub(super) fn beads(&self, chain: &[Point], step: f32) -> Vec<(Point, f32)> {
        line::beads(chain, step, self.window)
    }
}
