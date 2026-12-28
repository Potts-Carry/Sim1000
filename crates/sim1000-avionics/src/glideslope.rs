// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The glideslope of the localizer that is the source of the navigation.

use avionics_base::earth::wrap_180;
use avionics_base::readings::{Bearing, Deflection, NavSignal, Reading};

use crate::navigation_source::Course;

/// Farther than so many degrees between course and heading there is no scale: 02177-03b#s2-1-vertical-deviation.
const TOWARDS: f64 = 107.0;

/// What the scale beside the altitude shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Glideslope {
    /// How far the glideslope lies above the aircraft. One is the second dot.
    Above(f64),
    /// At the stop of its scale, because the receiver measures no further. Nothing says how far it is.
    AtStop {
        /// It lies above the aircraft, and not below it.
        above: bool,
    },
    /// None is received.
    Missing,
}

impl Glideslope {
    /// One at a stop that has no side is as good as none: a diamond in the middle would say that the
    /// aircraft is on it.
    fn of(slope: Deflection) -> Self {
        match slope.by.valid() {
            Some(above) if !slope.is_least => Self::Above(above.0),
            Some(above) if above.0 != 0.0 => Self::AtStop {
                above: above.0 > 0.0,
            },
            _ => Self::Missing,
        }
    }
}

/// The glideslope at this course and heading, by the signal that is the source. There is no scale without a
/// localizer, and none while nobody knows the heading.
pub(crate) fn beside(
    course: &Course,
    signal: Option<NavSignal>,
    heading: Reading<Bearing>,
) -> Option<Glideslope> {
    let heading = heading.valid()?;
    let away = wrap_180(f64::from(course.degrees?) - heading.0).abs();
    if !course.is_localizer || away > TOWARDS {
        return None;
    }
    let heard = signal.filter(|signal| signal.hears_slope.known() == Some(true));
    Some(heard.map_or(Glideslope::Missing, |signal| Glideslope::of(signal.slope)))
}

#[cfg(test)]
mod tests;
