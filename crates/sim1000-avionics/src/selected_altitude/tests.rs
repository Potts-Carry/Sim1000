// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::vec::Vec;

use super::*;

const HALF: Duration = Duration::from_millis(500);

/// An alerter with 4000 feet selected.
struct Tried {
    alerter: Alerter,
    now: Time,
}

impl Tried {
    fn new() -> Self {
        let mut alerter = Alerter::default();
        alerter.turn(4, LARGE, None);
        Self {
            alerter,
            now: Time::START,
        }
    }

    /// Goes on by half a second to this altitude.
    fn at(&mut self, altitude: f64) -> Stage {
        self.now = self.now.after(HALF);
        self.alerter.step(self.now, Some(altitude));
        self.alerter.shown(self.now).stage
    }

    /// For how many half seconds it goes on flashing at this altitude, the present one among them.
    fn flashes(&mut self, altitude: f64) -> usize {
        let looks: Vec<_> = (0..20)
            .map(|_| {
                let is_dark = self.alerter.shown(self.now).is_dark;
                self.at(altitude);
                is_dark
            })
            .collect();
        let last = looks.iter().rposition(|is_dark| *is_dark);
        let Some(last) = last else { return 0 };
        let first = looks.iter().position(|is_dark| *is_dark).unwrap();
        assert!(first < 2 && looks[first..=last].windows(2).all(|two| two[0] != two[1]));
        last.saturating_add(1)
    }
}

/// [2: PFD-038]
#[test]
fn the_rings_select_thousands_and_hundreds() {
    let selected = |altitude, turns: &[(i8, i32)]| {
        let mut alerter = Alerter::default();
        for (clicks, step) in turns {
            alerter.turn(*clicks, *step, altitude);
        }
        alerter.feet
    };
    assert_eq!(selected(None, &[(3, LARGE), (-2, SMALL)]), Some(2_800));
    assert_eq!(selected(None, &[(0, LARGE)]), None);
    for (altitude, first) in [
        (4_449.0, 4_500),
        (4_451.0, 4_600),
        (-49.0, 100),
        (-151.0, -100),
        (f64::INFINITY, 50_000),
    ] {
        assert_eq!(selected(Some(altitude), &[(1, SMALL)]), Some(first));
    }
    // Only the first one is counted from the altitude.
    let later = selected(Some(4_449.0), &[(1, SMALL), (1, LARGE)]);
    assert_eq!(later, Some(5_500));
    assert_eq!(selected(None, &[(100, LARGE)]), Some(50_000));
    assert_eq!(selected(None, &[(-100, LARGE)]), Some(-1_000));
}

/// [2: PFD-174, PFD-175, PFD-176]
#[test]
fn the_alerter_calls_for_five_seconds_at_each_of_its_marks() {
    let mut tried = Tried::new();
    assert_eq!(tried.at(2_999.0), Stage::Far);
    assert_eq!(tried.flashes(2_999.0), 0);
    for (altitude, stage) in [
        (3_000.0, Stage::Approaching),
        (3_800.0, Stage::Reached),
        (4_201.0, Stage::Left),
        (4_200.0, Stage::Reached),
        (3_799.0, Stage::Left),
    ] {
        assert_eq!(tried.at(altitude), stage, "{altitude}");
        let halves = tried.flashes(altitude);
        assert!((9..=10).contains(&halves), "{altitude}: {halves}");
        assert_eq!(tried.at(altitude), stage, "{altitude}");
    }
    // What was reached and left stays left, however far away.
    assert_eq!(tried.at(9_000.0), Stage::Left);
}

/// [2: PFD-241]
#[test]
fn an_approach_that_is_broken_off_is_no_alert() {
    let mut tried = Tried::new();
    tried.at(6_000.0);
    assert_eq!(tried.at(4_900.0), Stage::Approaching);
    assert_eq!(tried.at(5_100.0), Stage::Far);
    assert_eq!(tried.flashes(5_100.0), 0);
}

/// [2: PFD-173, PFD-241]
#[test]
fn another_altitude_starts_the_alerter_anew() {
    let mut tried = Tried::new();
    tried.at(4_000.0);
    assert_eq!(tried.at(4_300.0), Stage::Left);
    tried.alerter.turn(6, SMALL, None);
    assert_eq!(tried.at(4_300.0), Stage::Approaching);
    assert_eq!(tried.flashes(4_300.0), 0);
    // A turn beyond the last altitude changes nothing.
    tried.alerter.turn(100, LARGE, None);
    tried.at(50_000.0);
    assert_eq!(tried.at(49_000.0), Stage::Left);
    tried.alerter.turn(1, LARGE, None);
    assert_eq!(tried.at(49_000.0), Stage::Left);
}

/// [2: PFD-241]
#[test]
fn without_an_altitude_it_starts_anew_too() {
    let mut tried = Tried::new();
    tried.at(4_000.0);
    tried.at(4_300.0);
    tried.alerter.step(tried.now, None);
    let lost = tried.alerter.shown(tried.now);
    let expected = SelectedAltitude {
        feet: Some(4_000),
        ..SelectedAltitude::default()
    };
    assert_eq!(lost, expected);
    assert_eq!(tried.at(4_300.0), Stage::Approaching);
    // Nor does it go on with the call that it had begun.
    assert_eq!(tried.flashes(4_300.0), 0);
}

#[test]
fn a_clock_that_was_set_back_begins_the_time_anew() {
    let mut tried = Tried::new();
    tried.now = Time::START.after(FLASHING * 10);
    tried.at(6_000.0);
    tried.at(4_900.0);
    tried.now = Time::START;
    tried.at(4_900.0);
    let halves = tried.flashes(4_900.0);
    assert!((9..=10).contains(&halves), "{halves}");
}
