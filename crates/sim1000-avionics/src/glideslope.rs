// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The glideslope of the localizer that is the source of the navigation.

use avionics_base::earth::wrap_180;
use avionics_base::readings::{Bearing, NavSignal, Reading};

use crate::navigation_source::Course;

/// Farther than so many degrees between course and heading there is no scale: 02177-03b#s2-1-vertical-deviation.
const TOWARDS: f64 = 107.0;

/// What the scale beside the altitude shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Glideslope {
    /// How far the glideslope lies above the aircraft. One is the second dot.
    Above(f64),
    /// At or beyond the scale stop on the given side.
    AtStop {
        /// True when the glideslope lies above the aircraft.
        above: bool,
    },
    /// None is received.
    Missing,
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
    let Some(slope) = signal
        .filter(|signal| signal.hears_slope.known() == Some(true))
        .map(|signal| signal.slope)
    else {
        return Some(Glideslope::Missing);
    };
    let Some(above) = slope.by.valid() else {
        return Some(Glideslope::Missing);
    };
    if slope.is_least && above.0 != 0.0 {
        return Some(Glideslope::AtStop {
            above: above.0 > 0.0,
        });
    }
    Some(Glideslope::Above(above.0))
}

#[cfg(test)]
mod tests;
