// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the autopilot says and an instrument has no place for.

use super::*;

const ODD: [f64; 3] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];

/// The mode itself stays: it is only what it keeps that nobody knows.
///
/// [2: AFC-109 invalid] [2: AFC-115 invalid]
#[test]
fn a_reference_that_is_no_number_is_not_told() {
    for odd in ODD {
        for reference in [
            Reference::Altitude(odd),
            Reference::VerticalSpeed(odd),
            Reference::Airspeed(odd),
        ] {
            let seen = seen(&beyond(None, false, Some(reference)));
            assert!(seen.modes.vertical.is_some());
            assert_eq!(seen.modes.reference, None);
            assert_eq!(seen.vertical_speed(), None);
            assert_eq!((seen.airspeed, seen.kept_airspeed()), (None, None));
        }
    }
}

/// [2: AFC-084 invalid]
#[test]
fn bars_that_are_asked_for_nowhere_are_not_shown() {
    let bars = |roll_deg, pitch_deg| {
        let commands = Some(Commands {
            roll_deg,
            pitch_deg,
        });
        let director = Director {
            commands,
            ..Director::default()
        };
        seen(&directed(director)).bars
    };
    assert!(bars(12.0, -3.0).is_some());
    for odd in ODD {
        assert_eq!((bars(odd, -3.0), bars(12.0, odd)), (None, None));
    }
}

/// Whatever becomes of the mode that keeps it.
///
/// [2: AFC-115]
#[test]
fn the_box_over_the_tape_and_the_bug_on_it_are_there_together() {
    let since = Duration::ZERO;
    let descent = Lost {
        mode: Vertical::Descent,
        since,
    };
    let mut told = Vec::new();
    for lost_vertical in [None, Some(descent)] {
        for set_back in [None, Some(SetBack::Vertical), Some(SetBack::Both)] {
            for speed in [128.0, f64::NAN] {
                let shown = directed(Director {
                    vertical: Vertical::Airspeed,
                    reference: Some(Reference::Airspeed(speed)),
                    set_back,
                    flashing: Flashing {
                        lost_vertical,
                        ..Flashing::default()
                    },
                    ..Director::default()
                });
                let seen = seen(&shown);
                let bug = seen.kept_airspeed();
                assert_eq!(seen.airspeed, bug.map(AirspeedSign::Kept), "{shown:?}");
                told.extend(bug);
            }
        }
    }
    assert_eq!(told, [128.0; 3], "a mode that is lost keeps nothing");
}
