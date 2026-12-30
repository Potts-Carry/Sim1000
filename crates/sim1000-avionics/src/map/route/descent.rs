// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Where on the line of the plan the way down begins and ends: 02177-03b#tab-5-10.

use avionics_base::earth::LatLon;
use avionics_plan::PlanLeg;

use super::{Along, Line, Route};
use crate::map::few::Spot;
use crate::vertical_navigation::WayDown;

/// Farther apart than this, nautical miles, two pieces do not go on from one to the other, and nobody can tell from
/// the line how long the way between them is.
const GAP_NM: f64 = 0.2;

impl Line {
    /// Where it begins and where it ends.
    fn ends(&self) -> [LatLon; 2] {
        match *self {
            Self::Straight(ends) => ends.map(Spot::place),
            Self::Arc {
                centre,
                radius_nm,
                from_deg,
                sweep_deg,
            } => [from_deg, from_deg + sweep_deg]
                .map(|deg| centre.place().moved(deg.into(), radius_nm.into())),
        }
    }

    /// Its length, nautical miles.
    fn nm(&self) -> f64 {
        match self {
            Self::Straight(ends) => ends[0].place().distance_nm(ends[1].place()),
            Self::Arc {
                radius_nm,
                sweep_deg,
                ..
            } => f64::from(*radius_nm) * f64::from(sweep_deg.abs()).to_radians(),
        }
    }

    /// The place on it that lies so many nautical miles before its end.
    fn before_end(&self, nm: f64) -> LatLon {
        let [from, to] = self.ends();
        match *self {
            Self::Straight(_) if nm <= 0.0 => to,
            Self::Straight(_) => to.moved(to.course_deg(from), nm),
            Self::Arc {
                centre,
                radius_nm,
                from_deg,
                sweep_deg,
            } => {
                let radius = f64::from(radius_nm);
                let back = (nm / radius).to_degrees() * f64::from(sweep_deg.signum());
                let deg = f64::from(from_deg) + f64::from(sweep_deg) - back;
                centre.place().moved(deg, radius)
            }
        }
    }
}

impl Route {
    /// Marks the ends of the way `down`, if it leads to the end of this `leg`, whose last piece was drawn just now.
    pub(super) fn mark(&mut self, leg: &PlanLeg, down: &WayDown<'_>) {
        let ends = down.ends.filter(|ends| ends.leg == leg.id());
        // The way to the fix of a hold and the hold are one leg, and the way down leads to the first of them.
        let Some(ends) = ends.filter(|_| self.bottom.is_none()) else {
            return;
        };
        let end = leg.known_end();
        self.bottom = self.before(end, ends.bottom_nm);
        self.top = ends.top_nm.and_then(|nm| self.before(end, nm));
    }

    /// The place on the line so many nautical miles before the `end` of the leg of the last piece. A corner that is cut
    /// counts as if it was flown to its point, as the way down is reckoned. None: the line does not reach back so far
    /// without a gap.
    fn before(&self, end: Option<LatLon>, nm: f64) -> Option<Spot> {
        let mut left = nm;
        let mut behind = end;
        let pieces = self
            .pieces
            .back()
            .filter(|piece| piece.along != Along::Corner);
        for line in pieces.map(|piece| &piece.line) {
            let [from, to] = line.ends();
            if behind.is_some_and(|at| at.distance_nm(to) > GAP_NM) {
                return None;
            }
            let long = line.nm();
            if left <= long {
                return Some(Spot::of(line.before_end(left)));
            }
            left -= long;
            behind = Some(from);
        }
        None
    }
}
