// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What each alert says and how it sounds, from the sensors on.

use super::*;
use crate::chimes::Chime;
use crate::crew_alerts::{CrewAlerts, Holds};
use crate::crew_window::Scroll;

/// What goes wrong in an aircraft.
type Fails = fn(&mut Aircraft);

/// What the window of the alerts says.
fn said(aircraft: &Aircraft) -> Vec<&'static str> {
    let window = Scroll::default().window(aircraft.deck.crew_alerts(), false);
    let lines = window.lines.into_iter().flatten();
    lines.map(|line| line.words).collect()
}

/// The chimes of the steps of eighty seconds, in which one tank has the time to count as low.
fn chimes(aircraft: &mut Aircraft) -> Vec<Option<Chime>> {
    (0..80)
        .map(|_| {
            aircraft.go(1);
            aircraft.deck.sounds().chime
        })
        .collect()
}

/// [2: ANN-029, ANN-030, ANN-031]
#[test]
fn each_warning_has_its_words_and_a_chime_that_repeats() {
    let cases: [(&str, Fails); 3] = [
        ("HIGH VOLTS", |aircraft| aircraft.main = is(32.0)),
        ("LOW VOLTS", |aircraft| aircraft.main = is(20.0)),
        ("OIL PRESSURE", |aircraft| aircraft.psi = is(0.0)),
    ];
    for (words, fails) in cases {
        let mut aircraft = Aircraft::in_flight();
        fails(&mut aircraft);
        let heard = chimes(&mut aircraft);
        assert_eq!(said(&aircraft), [words]);
        assert_eq!(aircraft.waiting(), [Warning]);
        assert_eq!(heard, [Some(Chime::Repeats); 80], "{words}");
    }
}

/// [2: ANN-033, ANN-034, ANN-037]
#[test]
fn each_caution_has_its_words_and_one_chime() {
    let cases: [(&str, Fails); 3] = [
        ("LOW FUEL L", |aircraft| aircraft.left = is(3.0 * GALLON_LB)),
        ("LOW FUEL R", |aircraft| {
            aircraft.right = is(3.0 * GALLON_LB)
        }),
        ("STBY BATT", |aircraft| aircraft.standby = is(-5.0)),
    ];
    for (words, fails) in cases {
        let mut aircraft = Aircraft::in_flight();
        fails(&mut aircraft);
        let heard = chimes(&mut aircraft);
        assert_eq!(said(&aircraft), [words]);
        assert_eq!(aircraft.waiting(), [Caution]);
        let rang: Vec<_> = heard.into_iter().flatten().collect();
        assert_eq!(rang, [Chime::Once], "{words}");
    }
}

/// [2: ANN-017, ANN-018]
#[test]
fn advisory_and_safe_alerts_make_no_sound() {
    use crate::crew_alerts::Cause::{PropellerHeat, ProtectionOff};
    use crate::crew_alerts::Level::{Advisory, Safe};

    let mut alerts = CrewAlerts::default();
    alerts.follow(
        Time::START,
        &[Some(Holds {
            cause: ProtectionOff,
            level: Advisory,
            was_there: false,
        })],
    );
    assert_eq!(alerts.came(), Some(Advisory));
    assert_eq!(Chime::of(&alerts), None);

    let mut safe_alerts = CrewAlerts::default();
    safe_alerts.follow(
        Time::START,
        &[Some(Holds {
            cause: PropellerHeat,
            level: Safe,
            was_there: false,
        })],
    );
    assert_eq!(safe_alerts.came(), None);
    assert_eq!(Chime::of(&safe_alerts), None);
}
