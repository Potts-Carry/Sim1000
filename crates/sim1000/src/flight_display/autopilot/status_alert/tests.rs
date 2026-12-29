// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::autopilot::Autopilot;
use sim1000_avionics::flight_display::FlightDisplay;

use super::*;
use crate::seen::{Seen, Shape, areas, instrument, texts};

fn told(alert: Option<StatusAlert>) -> Vec<Seen> {
    let display = FlightDisplay {
        autopilot: Autopilot {
            alert,
            ..Autopilot::default()
        },
        ..FlightDisplay::default()
    };
    instrument(&display, 19)
}

/// The words and colours of 02177-03b#tab-7-6.
///
/// [2: AFC-212, AFC-213, AFC-214, AFC-215, AFC-216, AFC-217]
#[test]
fn a_failure_is_white_on_red_and_the_test_black_on_white() {
    for (alert, word, colour, ground) in [
        (StatusAlert::Roll, "ROLL", WHITE, RANGE_RED),
        (StatusAlert::Trim, "PTRM", WHITE, RANGE_RED),
        (StatusAlert::Pitch, "PTCH", WHITE, RANGE_RED),
        (StatusAlert::System, "AFCS", WHITE, RANGE_RED),
        (StatusAlert::Tested, "PFT", BLACK, WHITE),
        (StatusAlert::TestFailed, "PFT", WHITE, RANGE_RED),
    ] {
        let seen = told(Some(alert));
        let [(said, at)] = &texts(&seen, colour)[..] else {
            panic!("{alert:?}");
        };
        assert_eq!((said.as_str(), at[0]), (word, 271.5));
        assert_eq!(areas(&seen, ground).len(), 1, "{alert:?}");
        // A white plate would be none on a bright sky.
        let edge = |one: &&Seen| matches!(one.shape, Shape::Line(..)) && one.colour == BLACK;
        let edges = seen.iter().filter(edge).count();
        assert_eq!(edges == 1, alert == StatusAlert::Tested, "{alert:?}");
    }
}

/// [2: AFC-208, AFC-209, AFC-210, AFC-211]
#[test]
fn an_arrow_points_to_where_a_servo_has_to_hold() {
    for (alert, word, before, way) in [
        (StatusAlert::AileronRight, "AIL", false, [1.0, 0.0]),
        (StatusAlert::AileronLeft, "AIL", true, [-1.0, 0.0]),
        (StatusAlert::ElevatorDown, "ELE", true, [0.0, 1.0]),
        (StatusAlert::ElevatorUp, "ELE", true, [0.0, -1.0]),
    ] {
        let seen = told(Some(alert));
        assert_eq!(areas(&seen, AMBER).len(), 1);
        let [(said, at)] = &texts(&seen, BLACK)[..] else {
            panic!("{alert:?}");
        };
        assert_eq!(said, word);
        let all = seen.iter().filter_map(|one| match &one.shape {
            Shape::Line(points, _) if one.colour == BLACK => Some(points.clone()),
            _ => None,
        });
        let [stem, _] = &all.collect::<Vec<_>>()[..] else {
            panic!("{alert:?}");
        };
        assert_eq!(stem[0][0] < at[0], before, "{alert:?}");
        for axis in [0, 1] {
            let goes = stem[1][axis] - stem[0][axis];
            assert!((goes - way[axis] * 12.5).abs() < 0.1, "{alert:?} {goes}");
        }
    }
}

/// Right of the tape of the airspeed and higher than it: 02177-00b#fig-7-31.
///
/// [2: AFC-206, AFC-386]
#[test]
fn the_alert_stands_between_the_airspeed_and_the_attitude() {
    use crate::flight_display::{airspeed, tape};
    assert!(PLACE.x > airspeed::FIELD.right());
    assert!(PLACE.bottom() < tape::TOP);
    assert_eq!(told(None).len(), 0);
}

/// What is wide is narrowed and stays on its ground.
#[test]
fn every_word_stays_on_its_ground() {
    let mut buffers = sim_glass::CanvasBuffers::new(sim_glass::Faces::load().unwrap());
    let measured = |canvas: &mut Canvas<'_>| {
        const { assert!(WIDE < PLACE.w - 5.0) };
        let beside = canvas.width(WORD, "ELE") / 2.0;
        // As high an arrow as 3.8 goes to each side, and one that lies 6.5.
        assert!(ASIDE + beside < PLACE.w / 2.0 - 2.0);
        const { assert!(ARROW + 6.5 < PLACE.w / 2.0) };
        assert!(beside - ASIDE < ARROW - 6.5);
        Ok(())
    };
    crate::screen::instrument(&mut buffers, crate::screen::SCREEN, measured).unwrap();
}
