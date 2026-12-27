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
    let heard = signal.filter(|signal| signal.hears_slope.known() == Some(true));
    let above = heard.and_then(|signal| signal.slope.by.valid());
    Some(above.map_or(Glideslope::Missing, |above| Glideslope::Above(above.0)))
}

#[cfg(test)]
mod tests;
