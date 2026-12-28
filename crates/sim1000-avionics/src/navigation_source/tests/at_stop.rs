// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

/// What the flight display shows by radio `number`, which stands on a localizer with a glideslope and
/// measures both no further than `by`. The crew has turned the course by so many clicks from north.
fn measured_no_further(number: u8, by: f64, clicks: i8) -> (Option<Deviation>, Option<Glideslope>) {
    let deflection = Deflection {
        by: is(by),
        is_least: true,
    };
    let signal = NavSignal {
        beam: deflection,
        hears_slope: yes(true),
        slope: deflection,
        ..on_localizer(LOCALIZER, 90.0, 0.0)
    };
    let mut flight = Flight::new();
    flight.tuned = [LOCALIZER; 2];
    flight.heading = Some(90.0);
    flight.signals.push((number, signal));
    for _ in 0..number {
        flight.work(&[Act::Softkey(6)]);
    }
    let course = flight.work(&[Act::SelectedCourse(clicks)]);
    let shown = flight.deck.flight_display().unwrap().unit.shown();
    (course.deviation, shown.glideslope)
}

/// Either radio, and whichever way the pointer leads: the beam moves the bar, and not the course.
///
/// [2: PFD-244 limit] [2: PFD-245 limit]
#[test]
fn a_needle_that_is_measured_no_further_is_at_its_stop_on_its_side() {
    for number in [1, 2] {
        for (by, side) in [(1.16, true), (-1.16, false), (0.4, true), (-0.4, false)] {
            let wanted = (
                Some(Deviation::AtStop { right: side }),
                Some(Glideslope::AtStop { above: side }),
            );
            assert_eq!(measured_no_further(number, by, 90), wanted, "{number} {by}");
            // The heading is too far from the opposite course for a glideslope.
            let (bar, _) = measured_no_further(number, by, -90);
            assert_eq!(bar, wanted.0, "{number} {by}");
        }
    }
}

/// In the middle it would say that the aircraft is where it is to be.
///
/// [2: PFD-244 invalid] [2: PFD-245 invalid]
#[test]
fn a_needle_at_a_stop_without_a_side_is_not_in_the_middle() {
    for by in [0.0, -0.0] {
        let shown = measured_no_further(1, by, 90);
        assert_eq!(shown, (None, Some(Glideslope::Missing)));
    }
}
