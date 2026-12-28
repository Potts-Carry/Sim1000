// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Deflection, Range};

use super::*;
use crate::navigation_source::Source;
use crate::radios::Which;

fn heading(degrees: f64) -> Reading<Bearing> {
    Reading::measured(degrees, Range::new(0.0, 360.0).unwrap())
}

fn localizer(degrees: u16) -> Course {
    Course {
        source: Source::Radio(Which::First),
        is_localizer: true,
        degrees: Some(degrees),
        ..Course::default()
    }
}

fn slope(above: f64) -> NavSignal {
    NavSignal {
        hears_slope: Reading::told(true),
        slope: Deflection {
            by: Reading::measured(above, Range::new(-9.0, 9.0).unwrap()),
            is_least: false,
        },
        ..NavSignal::default()
    }
}

/// [2: PFD-060]
#[test]
fn it_is_there_on_a_localizer_that_is_flown_in_to() {
    let above = Some(Glideslope::Above(0.4));
    for (course, at, wanted) in [
        (90, 90.0, above),
        (90, 197.0, above),
        (90, 197.1, None),
        (20, 273.0, above),
        (20, 272.9, None),
    ] {
        let shown = beside(&localizer(course), Some(slope(0.4)), heading(at));
        assert_eq!(shown, wanted, "{course} {at}");
    }
    let vor = Course {
        is_localizer: false,
        ..localizer(90)
    };
    assert_eq!(beside(&vor, Some(slope(0.4)), heading(90.0)), None);
    let lost = beside(&localizer(90), Some(slope(0.4)), Reading::no_data());
    assert_eq!(lost, None);
}

/// [2: PFD-061]
#[test]
fn a_localizer_without_a_glideslope_says_so() {
    let silent = NavSignal {
        hears_slope: Reading::told(false),
        ..slope(0.4)
    };
    let unsaid = NavSignal {
        hears_slope: Reading::no_data(),
        ..slope(0.4)
    };
    let lost = NavSignal {
        slope: Deflection::default(),
        ..slope(0.4)
    };
    for signal in [None, Some(silent), Some(unsaid), Some(lost)] {
        let shown = beside(&localizer(90), signal, heading(90.0));
        assert_eq!(shown, Some(Glideslope::Missing), "{signal:?}");
    }
}

/// [2: PFD-245 limit]
#[test]
fn a_glideslope_that_is_measured_no_further_is_at_its_stop_if_it_has_a_side() {
    for (by, wanted) in [
        (1.0, Glideslope::AtStop { above: true }),
        (-1.0, Glideslope::AtStop { above: false }),
        (0.4, Glideslope::AtStop { above: true }),
        (0.0, Glideslope::Missing),
        (-0.0, Glideslope::Missing),
    ] {
        let mut signal = slope(by);
        signal.slope.is_least = true;
        let shown = beside(&localizer(90), Some(signal), heading(90.0));
        assert_eq!(shown, Some(wanted), "{by}");
    }
}
