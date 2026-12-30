// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which messages say that there is no way down, and when they come and go.

use super::*;
use crate::system_messages::{About, Bar};

/// So many steps are three seconds.
const SETTLED: usize = 150;

impl Flight {
    /// What the crew is told of the way down.
    fn messages(&self) -> Vec<About> {
        let notices = self.deck.counted.utility.messages().system.notices;
        let told = About::ALL.into_iter().zip(notices);
        told.filter_map(|(about, notice)| notice.and(Some(about)))
            .collect()
    }

    /// The same after so many steps where the aircraft is.
    fn told_after(&mut self, steps: usize) -> Vec<About> {
        for _ in 0..steps {
            self.step();
        }
        self.messages()
    }
}

/// A cause that lasts three seconds is told, and goes with the cause once it was read.
///
/// [2: ANN-283 limit] [2: ANN-284 limit]
#[test]
fn a_course_that_is_left_is_told_and_why() {
    let there = LatLon::new(1.0, 0.0).moved(180.0, 5.0);
    for (at, track_deg, bar) in [
        (there.moved(90.0, 10.1), 0.0, Bar::BesideCourse),
        (there, 91.0, Bar::OffTrack),
        // It is told of one of them.
        (there.moved(90.0, 10.1), 91.0, Bar::BesideCourse),
    ] {
        let mut flight = on_the_way_down();
        flight.at = Some(there);
        assert_eq!(flight.told_after(SETTLED + 10), []);
        flight.at = Some(at);
        flight.says.track_deg = Some(track_deg);
        assert_eq!(flight.told_after(SETTLED), []);
        assert_eq!(flight.told_after(3), [About::NoWayDown(bar)], "{bar:?}");
    }
}

/// Without an altitude that is ahead nobody has to be told why nothing leads there, and neither when the crew does not
/// want to be led.
///
/// [2: ANN-283] [2: ANN-286]
#[test]
fn nobody_is_told_what_is_not_wanted() {
    let mut flight = Flight::new(&[&two_points]);
    flight.activate(1);
    flight.says.track_deg = Some(180.0);
    let _there = flight.told_at(5.0, 5_000.0);
    assert_eq!(flight.told_after(2 * SETTLED), []);
    flight.set_altitude(1, at(3_000.0));
    flight.deck.counted.vertical.turn(false);
    assert_eq!(flight.told_after(2 * SETTLED), []);
    flight.deck.counted.vertical.turn(true);
    let told = flight.told_after(2 * SETTLED);
    assert_eq!(told, [About::NoWayDown(Bar::OffTrack)]);
}

/// [2: ANN-286 limit]
#[test]
fn a_leg_of_no_known_length_before_the_altitude_is_told() {
    let mut flight = departs(Code::Fm);
    flight.says.altitude_ft = Some(5_000.0);
    flight.set_altitude(3, at(3_000.0));
    flight.at = Some(LatLon::new(0.7, 0.0));
    flight.activate(2);
    let told = flight.told_after(2 * SETTLED);
    assert_eq!(told, [About::NoWayDown(Bar::Leg)]);
    let mut flight = departs(Code::Fm);
    flight.set_altitude(3, at(3_000.0));
    flight.at = Some(LatLon::new(0.7, 0.0));
    flight.activate(3);
    assert_eq!(flight.told_after(2 * SETTLED), []);
}

/// The next altitude takes its place at once, and is told of in its own time.
///
/// [2: ANN-282 limit]
#[test]
fn an_altitude_that_cannot_be_reached_is_told_whether_there_is_another_or_not() {
    for next in [None, Some(1_000.0)] {
        let mut flight = down();
        if let Some(feet) = next {
            flight.set_altitude(2, at(feet));
        }
        let _near = flight.told_at(2.0, 10_000.0);
        assert_eq!(flight.told_after(2 * SETTLED), [About::AltitudeOutOfReach]);
        let target = flight.told().path.map(|path| path.target);
        assert_eq!(target, next.is_none().then_some(Feet(3_000.0)));
    }
}

/// Before the takeoff and far away there is no deviation that could be lost, whichever way the aircraft goes.
///
/// [2: VNV-111] [2: ANN-283 limit] [2: ANN-284 limit]
#[test]
fn nobody_is_told_before_a_path_would_be_shown() {
    let away = LatLon::new(1.0, 0.0);
    for (nm, feet, is_told) in [
        (30.0, 5_000.0, false),
        (5.0, 2_000.0, false),
        (5.0, 5_000.0, true),
    ] {
        for (east_nm, track_deg, bar) in
            [(10.1, 0.0, Bar::BesideCourse), (0.0, 180.0, Bar::OffTrack)]
        {
            let mut flight = down();
            flight.at = Some(away.moved(180.0, nm).moved(90.0, east_nm));
            flight.says.altitude_ft = Some(feet);
            flight.says.track_deg = Some(track_deg);
            let told = flight.told_after(2 * SETTLED);
            let expected: &[_] = if is_told {
                &[About::NoWayDown(bar)]
            } else {
                &[]
            };
            assert_eq!(told, expected, "{nm} {feet} {bar:?}");
        }
    }
}

/// More than 250 feet below the target nothing is shown, and so nothing can be lost.
///
/// [2: VNV-111 limit]
#[test]
fn nobody_is_told_of_a_course_that_is_left_too_low() {
    for (feet, is_told) in [(2_760.0, true), (2_740.0, false)] {
        let mut flight = on_the_way_down();
        let path = flight.told_at(1.5, feet).path;
        assert_eq!(path.is_some(), is_told, "{feet}");
        flight.says.track_deg = Some(180.0);
        let told = flight.told_after(2 * SETTLED);
        let expected: &[_] = if is_told {
            &[About::NoWayDown(Bar::OffTrack)]
        } else {
            &[]
        };
        assert_eq!(told, expected, "{feet}");
    }
}
