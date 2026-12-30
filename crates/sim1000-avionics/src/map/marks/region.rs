// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What part of the earth can be on a map.
//!
//! The maps are those of Mercator, as the ground beneath them is: requirement MAP-289. There a degree of the equator is
//! as long everywhere, and everything else grows with the latitude. So a length on the map is told here in degrees of
//! the equator.

use avionics_base::earth::{LatLon, wrap_180};
use avionics_base::time::Time;
use libm::{asinh, atan, cos, hypot, sinh, tan};

use crate::map::few::{EDGE_DEG, is_on_maps};
use crate::map::{Detail, MapRange};

/// So many ranges the corners of the largest map are away from its middle on the screen, and a little more.
const CORNERS: f64 = 3.25;
/// So far around its middle it is asked for. In between it can move by a quarter of its range.
const REACH: f64 = 3.5;

/// A map for which the symbols are looked for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct View {
    /// The instant.
    pub(crate) now: Time,
    /// The place in its middle, which is on the maps.
    pub(crate) at: LatLon,
    /// Its range.
    pub(crate) range: MapRange,
    /// How much stands on it.
    pub(crate) detail: Detail,
}

impl View {
    /// So many ranges.
    fn ranges(&self, many: f64) -> f64 {
        self.range.metres() / 1_852.0 * many / 60.0 / cos(self.at.lat_deg.to_radians())
    }

    /// How far the region reaches from its middle.
    fn reach(&self) -> f64 {
        self.ranges(REACH)
    }

    /// Whether all that can be on this map is in the region of the `other`.
    pub(in crate::map) fn is_in(&self, other: &Self) -> bool {
        let [east, north] = self.beside(other.at);
        hypot(east, north) + self.ranges(CORNERS) <= other.reach()
    }

    /// The same in nautical miles, on the side where a mile is the shortest on the map.
    pub(in crate::map) fn farthest_nm(&self) -> f64 {
        let [south, north] = self.sides();
        let lat_deg = 0.0_f64.clamp(south, north);
        self.reach() * 60.0 * cos(lat_deg.to_radians())
    }

    /// How far to the east and to the north of the middle a place lies on the map.
    fn beside(&self, at: LatLon) -> [f64; 2] {
        let north = up(at.lat_deg) - up(self.at.lat_deg);
        [wrap_180(at.lon_deg - self.at.lon_deg), north]
    }

    /// How far from the middle it lies on the map. None: it is not in the region.
    pub(super) fn far(&self, at: LatLon) -> Option<f64> {
        let [east, north] = self.beside(at);
        let far = hypot(east, north);
        (is_on_maps(at) && far <= self.reach()).then_some(far)
    }

    /// The same of the nearest place of a leg between these two.
    pub(super) fn far_from_leg(&self, ends: [LatLon; 2]) -> Option<f64> {
        let [from, to] = ends.map(|end| self.beside(end));
        let goes = [wrap_180(to[0] - from[0]), to[1] - from[1]];
        let square = goes[0] * goes[0] + goes[1] * goes[1];
        let along = -(from[0] * goes[0] + from[1] * goes[1]);
        let part = if square > 0.0 {
            (along / square).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let far = hypot(from[0] + goes[0] * part, from[1] + goes[1] * part);
        (far <= self.reach()).then_some(far)
    }

    /// The latitudes between which it lies.
    fn sides(&self) -> [f64; 2] {
        let (middle, reach) = (up(self.at.lat_deg), self.reach());
        [middle - reach, middle + reach].map(latitude)
    }

    /// The fields in which all of the region lies, each from its south-west to its north-east corner. Of one on both
    /// sides of the date line there are two.
    pub(super) fn fields(&self) -> impl Iterator<Item = [LatLon; 2]> {
        let ([south, north], reach) = (self.sides(), self.reach());
        let [west, east] = [self.at.lon_deg - reach, self.at.lon_deg + reach];
        let [one, other] = if reach >= 180.0 {
            [Some([-180.0, 180.0]), None]
        } else if west < -180.0 {
            [Some([-180.0, east]), Some([west + 360.0, 180.0])]
        } else if east > 180.0 {
            [Some([west, 180.0]), Some([-180.0, east - 360.0])]
        } else {
            [Some([west, east]), None]
        };
        let fields = [one, other].into_iter().flatten();
        fields.map(move |[west, east]| [LatLon::new(south, west), LatLon::new(north, east)])
    }
}

/// How far one place lies to the east and to the north of another on a map with this `middle`, in nautical miles that are
/// as long as those there.
pub(in crate::map) fn apart(middle: LatLon, from: LatLon, to: LatLon) -> [f64; 2] {
    let mile = 60.0 * cos(middle.lat_deg.to_radians());
    let north = up(to.lat_deg) - up(from.lat_deg);
    [wrap_180(to.lon_deg - from.lon_deg), north].map(|degrees| degrees * mile)
}

/// The place that lies so many of these miles to the east and to the north of the `middle`. It is on the maps, or at their
/// edge.
pub(in crate::map) fn beside(middle: LatLon, miles: [f64; 2]) -> LatLon {
    let mile = 60.0 * cos(middle.lat_deg.to_radians());
    let [east, north] = miles.map(|miles| miles / mile);
    let lat_deg = latitude(up(middle.lat_deg) + north);
    LatLon::new(lat_deg, wrap_180(middle.lon_deg + east))
}

/// How far north of the equator a latitude lies on a map.
fn up(lat_deg: f64) -> f64 {
    let lat_deg = lat_deg.clamp(-EDGE_DEG, EDGE_DEG);
    asinh(tan(lat_deg.to_radians())).to_degrees()
}

/// The latitude there, or that of the edge if it is beyond.
fn latitude(up: f64) -> f64 {
    let lat_deg = atan(sinh(up.to_radians())).to_degrees();
    lat_deg.clamp(-EDGE_DEG, EDGE_DEG)
}

#[cfg(test)]
mod tests;
