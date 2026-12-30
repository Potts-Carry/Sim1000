// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::time::Duration;
use std::vec::Vec;

use avionics_afcs::demand::Commands;
use avionics_afcs::modes::{Lateral, Vertical};
use avionics_afcs::shown::{
    Armed, Director, Disconnected, FailedServos, Flashing, Lost, Nose, Reference, ServoTest,
    ServosShown, SetBack, Shown, SpeedLimit, SpeedShown, TrimShown,
};
use avionics_base::legs::Side;
use avionics_base::time::Time;

use super::{Active, AirspeedSign, Autopilot, Look, Sign, StatusAlert, Waiting};

mod odd_values;

const LIT: Time = Time::from_micros(0);
const DARK: Time = Time::from_micros(500_000);

fn at(shown: &Shown, now: Time) -> Autopilot {
    Autopilot::of(shown, now, false)
}

fn seen(shown: &Shown) -> Autopilot {
    at(shown, LIT)
}

fn directed(director: Director) -> Shown {
    Shown {
        director: Some(director),
        has_attitude: true,
        ..Shown::default()
    }
}

fn millis(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

/// The word of the active mode of the pitch now and half a second later.
fn looks(flashing: Flashing) -> [Active<Vertical>; 2] {
    let look = |more| {
        let later = |since: Duration| since.saturating_add(more);
        let flashing = Flashing {
            vertical: flashing.vertical.map(later),
            lost_vertical: flashing.lost_vertical.map(|lost| Lost {
                since: later(lost.since),
                ..lost
            }),
            ..flashing
        };
        let director = Director {
            vertical: Vertical::Altitude,
            flashing,
            ..Director::default()
        };
        seen(&directed(director)).modes.vertical.unwrap()
    };
    [look(Duration::ZERO), look(millis(500))]
}

/// [2: AFC-062]
#[test]
fn an_autopilot_that_is_off_shows_nothing() {
    assert_eq!(seen(&Shown::default()), Autopilot::default());
    let engaged = Shown {
        is_engaged: true,
        ..Shown::default()
    };
    let modes = seen(&engaged).modes;
    assert_eq!((modes.lateral, modes.vertical), (None, None));
}

/// [2: AFC-061]
#[test]
fn each_mode_comes_into_its_place() {
    let shown = directed(Director {
        lateral: Lateral::Heading,
        vertical: Vertical::VerticalSpeed,
        lateral_armed: Some(Lateral::Gps),
        reference: Some(Reference::VerticalSpeed(500.0)),
        vertical_armed: Armed {
            altitude: Some(Vertical::SelectedCapture),
            ..Armed::default()
        },
        ..Director::default()
    });
    let modes = seen(&shown).modes;
    assert_eq!(modes.lateral_armed, Some(Lateral::Gps));
    let look = Look::Steady;
    let mode = Lateral::Heading;
    assert_eq!(modes.lateral, Some(Active { mode, look }));
    let mode = Vertical::VerticalSpeed;
    assert_eq!(modes.vertical, Some(Active { mode, look }));
    assert_eq!(modes.reference, Some(Reference::VerticalSpeed(500.0)));
    let capture = Waiting::One(Vertical::SelectedCapture);
    assert_eq!(modes.vertical_armed, [Some(capture), None]);
}

/// [2: AFC-069]
#[test]
fn the_modes_that_wait_share_two_places() {
    use Vertical::{Altitude, Descent, DescentCapture, Glidepath, Glideslope};
    use Waiting::{AndDescent, One};
    let cases = [
        (None, false, None, [None, None]),
        (Some(Altitude), false, None, [Some(One(Altitude)), None]),
        (None, true, None, [Some(One(Descent)), None]),
        (
            None,
            true,
            Some(Glidepath),
            [Some(One(Descent)), Some(One(Glidepath))],
        ),
        (
            Some(DescentCapture),
            true,
            Some(Glidepath),
            [Some(One(DescentCapture)), Some(AndDescent(Glidepath))],
        ),
        (
            Some(DescentCapture),
            true,
            None,
            [Some(One(DescentCapture)), Some(One(Descent))],
        ),
        (
            Some(Altitude),
            false,
            Some(Glideslope),
            [Some(One(Altitude)), Some(One(Glideslope))],
        ),
        (None, false, Some(Glideslope), [None, Some(One(Glideslope))]),
    ];
    for (altitude, descent, path, places) in cases {
        let vertical_armed = Armed {
            altitude,
            descent,
            path,
        };
        let shown = directed(Director {
            vertical_armed,
            ..Director::default()
        });
        assert_eq!(seen(&shown).modes.vertical_armed, places);
    }
}

/// [2: AFC-094]
#[test]
fn a_pitch_that_is_kept_is_not_told() {
    let kept = |reference| {
        let director = Director {
            reference,
            ..Director::default()
        };
        seen(&directed(director)).modes.reference
    };
    assert_eq!(kept(Some(Reference::Pitch(5.0))), None);
    for told in [
        Reference::Altitude(6_200.0),
        Reference::VerticalSpeed(-700.0),
        Reference::Airspeed(128.0),
    ] {
        assert_eq!(kept(Some(told)), Some(told));
    }
}

/// [2: AFC-074]
#[test]
fn a_mode_that_comes_by_itself_flashes() {
    let mode = Vertical::Altitude;
    let active = |look| Active { mode, look };
    let came = Flashing {
        vertical: Some(Duration::ZERO),
        ..Flashing::default()
    };
    assert_eq!(looks(came), [active(Look::Plate), active(Look::Steady)]);
    let steady = active(Look::Steady);
    assert_eq!(looks(Flashing::default()), [steady, steady]);
    let shown = directed(Director {
        flashing: Flashing {
            lateral: Some(millis(1_000)),
            ..Flashing::default()
        },
        ..Director::default()
    });
    let modes = seen(&shown).modes;
    assert_eq!(modes.lateral.unwrap().look, Look::Plate);
    assert_eq!(modes.vertical.unwrap().look, Look::Steady);
}

/// [2: AFC-076, AFC-384]
#[test]
fn a_mode_that_is_lost_stands_in_the_place_of_the_active_one() {
    let mode = Vertical::Glidepath;
    let since = millis(9_000);
    let lost = Flashing {
        lost_vertical: Some(Lost { mode, since }),
        ..Flashing::default()
    };
    let is = |on_plate| Active {
        mode,
        look: Look::Lost { on_plate },
    };
    assert_eq!(looks(lost), [is(true), is(false)]);
    let mode = Lateral::Gps;
    let shown = directed(Director {
        reference: Some(Reference::Altitude(6_000.0)),
        flashing: Flashing {
            lost_lateral: Some(Lost { mode, since }),
            ..Flashing::default()
        },
        ..Director::default()
    });
    let modes = seen(&shown).modes;
    let look = Look::Lost { on_plate: true };
    assert_eq!(modes.lateral, Some(Active { mode, look }));
    assert!(modes.reference.is_some());
}

/// [2: AFC-384]
#[test]
fn a_lost_mode_has_no_reference_beside_it() {
    let shown = directed(Director {
        vertical: Vertical::SelectedCapture,
        reference: Some(Reference::Altitude(6_000.0)),
        flashing: Flashing {
            lost_vertical: Some(Lost {
                mode: Vertical::Descent,
                since: Duration::ZERO,
            }),
            ..Flashing::default()
        },
        ..Director::default()
    });
    assert_eq!(seen(&shown).modes.reference, None);
}

#[test]
fn a_low_airspeed_sets_back_the_modes() {
    let both = |set_back| {
        let director = Director {
            set_back,
            ..Director::default()
        };
        let modes = seen(&directed(director)).modes;
        (modes.lateral.unwrap().look, modes.vertical.unwrap().look)
    };
    assert_eq!(both(None), (Look::Steady, Look::Steady));
    let vertical = both(Some(SetBack::Vertical));
    assert_eq!(vertical, (Look::Steady, Look::SetBack));
    assert_eq!(both(Some(SetBack::Both)), (Look::SetBack, Look::SetBack));
}

/// [2: AFC-198, AFC-205]
#[test]
fn the_crew_sees_who_flies() {
    let sign = |is_engaged, is_steered_by_hand| {
        let shown = Shown {
            is_engaged,
            is_steered_by_hand,
            ..Shown::default()
        };
        seen(&shown).sign
    };
    assert_eq!(sign(false, false), None);
    assert_eq!(sign(true, false), Some(Sign::Engaged));
    assert_eq!(sign(true, true), Some(Sign::ByHand));
    // The button also moves what the director keeps, without an autopilot.
    assert_eq!(sign(false, true), None);
}

fn let_go(by_itself: bool, since: Duration, flashes: bool) -> Shown {
    Shown {
        disconnected: Some(Disconnected {
            by_itself,
            since,
            flashes,
            sounds: true,
        }),
        ..Shown::default()
    }
}

#[test]
fn the_word_flashes_after_the_crew_has_disconnected_it() {
    let sign = |since, flashes| seen(&let_go(false, since, flashes)).sign;
    let is = |is_dark| Some(Sign::Disconnected { is_dark });
    assert_eq!(sign(Duration::ZERO, true), is(false));
    assert_eq!(sign(millis(500), true), is(true));
    assert_eq!(sign(millis(4_000), true), is(false));
    assert_eq!(sign(millis(4_000), false), None);
}

/// [2: AFC-203]
#[test]
fn the_word_has_two_colours_when_it_has_let_go_by_itself() {
    let sign = |since, flashes| seen(&let_go(true, since, flashes)).sign;
    let is = |is_warning| Some(Sign::LetGo { is_warning });
    assert_eq!(sign(Duration::ZERO, true), is(true));
    assert_eq!(sign(millis(500), true), is(false));
    assert_eq!(sign(millis(60_000), true), is(true));
    assert_eq!(sign(millis(60_000), false), None);
}

/// [2: AFC-085]
#[test]
fn the_bars_need_an_attitude_that_is_not_unusual() {
    let commands = Some(Commands {
        roll_deg: 12.0,
        pitch_deg: -3.0,
    });
    let mut shown = directed(Director {
        commands,
        ..Director::default()
    });
    assert_eq!(seen(&shown).bars, commands);
    assert_eq!(Autopilot::of(&shown, LIT, true).bars, None);
    shown.has_attitude = false;
    assert_eq!(seen(&shown).bars, None);
}

/// An alert, and what makes it hold.
type Cause = (StatusAlert, fn(&mut ServosShown));

/// Every one, from the lightest.
fn causes() -> [Cause; 10] {
    [
        (StatusAlert::AileronRight, |its| {
            its.roll_effort = Some(Side::Right);
        }),
        (StatusAlert::AileronLeft, |its| {
            its.roll_effort = Some(Side::Left);
        }),
        (StatusAlert::ElevatorDown, |its| {
            its.pitch_effort = Some(Nose::Down);
        }),
        (StatusAlert::ElevatorUp, |its| {
            its.pitch_effort = Some(Nose::Up);
        }),
        (StatusAlert::Roll, |its| {
            its.failed = FailedServos {
                roll: true,
                ..its.failed
            };
        }),
        (StatusAlert::Trim, |its| its.trim = TrimShown::Failed),
        (StatusAlert::Pitch, |its| {
            its.failed = FailedServos {
                pitch: true,
                ..its.failed
            };
        }),
        (StatusAlert::System, |its| its.has_system_failed = true),
        (StatusAlert::Tested, |its| its.test = ServoTest::Runs),
        (StatusAlert::TestFailed, |its| its.test = ServoTest::Failed),
    ]
}

/// [2: AFC-206, AFC-207]
#[test]
fn the_heaviest_alert_is_shown() {
    let of = |servos| {
        let shown = Shown {
            servos,
            ..Shown::default()
        };
        seen(&shown).alert
    };
    assert_eq!(of(ServosShown::default()), None);
    let mut all = ServosShown::default();
    for (alert, holds) in causes() {
        let mut alone = ServosShown::default();
        holds(&mut alone);
        assert_eq!(of(alone), Some(alert));
        holds(&mut all);
        assert_eq!(of(all), Some(alert), "each is heavier than those before it");
    }
    let listed: Vec<_> = causes().iter().map(|(alert, _)| *alert).collect();
    assert_eq!(listed, StatusAlert::ALL);
}

/// The aircraft has no servo for the rudder. A test that is passed is no alert, and a stuck switch is one.
///
/// [2: AFC-213]
#[test]
fn what_is_no_failure_is_no_alert() {
    let of = |change: fn(&mut ServosShown)| {
        let mut shown = Shown::default();
        change(&mut shown.servos);
        seen(&shown).alert
    };
    assert_eq!(of(|its| its.failed.yaw = true), None);
    assert_eq!(of(|its| its.test = ServoTest::Passed), None);
    let stuck = of(|its| its.trim = TrimShown::SwitchStuck);
    assert_eq!(stuck, Some(StatusAlert::Trim));
}

fn beyond(beyond: Option<SpeedLimit>, acts: bool, reference: Option<Reference>) -> Shown {
    let mut shown = directed(Director {
        reference,
        ..Director::default()
    });
    shown.speed = SpeedShown {
        beyond,
        acts,
        ..SpeedShown::default()
    };
    shown
}

/// [2: AFC-220, AFC-388]
#[test]
fn the_sign_of_an_airspeed_that_is_too_high_flashes() {
    let kept = Some(Reference::Airspeed(150.0));
    let fast = beyond(Some(SpeedLimit::Fastest), true, kept);
    assert_eq!(at(&fast, LIT).airspeed, Some(AirspeedSign::TooFast));
    let between = Some(AirspeedSign::Kept(150.0));
    assert_eq!(at(&fast, DARK).airspeed, between);
    let climbing = beyond(Some(SpeedLimit::Fastest), true, None);
    assert_eq!(at(&climbing, LIT).airspeed, Some(AirspeedSign::TooFast));
    assert_eq!(at(&climbing, DARK).airspeed, None);
    // The altitude counts more than the limit in some modes, and then nothing acts.
    let idle = beyond(Some(SpeedLimit::Fastest), false, None);
    assert_eq!(at(&idle, LIT).airspeed, None);
}

/// [2: AFC-223]
#[test]
fn the_sign_of_an_airspeed_that_is_too_low_stays() {
    for acts in [false, true] {
        let slow = beyond(Some(SpeedLimit::Slowest), acts, None);
        for now in [LIT, DARK] {
            assert_eq!(at(&slow, now).airspeed, Some(AirspeedSign::TooSlow));
        }
    }
}

/// [2: AFC-109, AFC-115]
#[test]
fn what_is_kept_stands_beside_its_instrument_too() {
    let of = |reference| seen(&beyond(None, false, Some(reference)));
    let speed = of(Reference::Airspeed(128.0));
    assert_eq!(speed.airspeed, Some(AirspeedSign::Kept(128.0)));
    assert_eq!(speed.kept_airspeed(), Some(128.0));
    assert_eq!(speed.vertical_speed(), None);
    let climb = of(Reference::VerticalSpeed(500.0));
    assert_eq!(climb.vertical_speed(), Some(500.0));
    assert_eq!((climb.airspeed, climb.kept_airspeed()), (None, None));
}

/// [2: PFD-212, AFC-385]
#[test]
fn an_unusual_attitude_leaves_the_airspeed_alone() {
    let mut shown = directed(Director {
        reference: Some(Reference::Airspeed(128.0)),
        commands: Some(Commands::default()),
        ..Director::default()
    });
    shown.is_engaged = true;
    shown.servos.has_system_failed = true;
    let unusual = |shown: &Shown| Autopilot::of(shown, LIT, true);
    assert_eq!(unusual(&shown), Autopilot::default());
    for (limit, sign) in [
        (SpeedLimit::Fastest, AirspeedSign::TooFast),
        (SpeedLimit::Slowest, AirspeedSign::TooSlow),
    ] {
        shown.speed.beyond = Some(limit);
        shown.speed.acts = true;
        let only = Autopilot {
            airspeed: Some(sign),
            ..Autopilot::default()
        };
        assert_eq!(unusual(&shown), only);
    }
}
