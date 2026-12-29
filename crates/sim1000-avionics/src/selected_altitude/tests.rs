// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use core::time::Duration;
use std::vec::Vec;

use super::*;
use HeightUnit::{Feet as InFeet, Meters};

const HALF: Duration = Duration::from_millis(500);
const LONG: Duration = Duration::from_secs(50);

/// An alerter with 4000 feet selected.
struct Tried {
    alerter: Alerter,
    now: Time,
}

impl Tried {
    fn new() -> Self {
        let mut alerter = Alerter::default();
        alerter.turn(4, LARGE, InFeet, None, None);
        Self {
            alerter,
            now: Time::START,
        }
    }

    /// Goes on by half a second to this altitude.
    fn at(&mut self, altitude: f64) -> Stage {
        self.now = self.now.after(HALF);
        self.alerter.step(self.now, Some(Feet(altitude)));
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
    let selected = |altitude: Option<f64>, turns: &[(i8, i32)]| {
        let mut alerter = Alerter::default();
        for (clicks, step) in turns {
            alerter.turn(*clicks, *step, InFeet, altitude.map(Feet), None);
        }
        alerter.core.feet()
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
    tried.alerter.turn(6, SMALL, InFeet, None, None);
    assert_eq!(tried.at(4_300.0), Stage::Approaching);
    assert_eq!(tried.flashes(4_300.0), 0);
    // A turn beyond the last altitude changes nothing.
    tried.alerter.turn(100, LARGE, InFeet, None, None);
    tried.at(50_000.0);
    assert_eq!(tried.at(49_000.0), Stage::Left);
    tried.alerter.turn(1, LARGE, InFeet, None, None);
    assert_eq!(tried.at(49_000.0), Stage::Left);
}

/// It is taken as it is, and the same one again is no change.
///
/// [2: PFD-173 normal]
#[test]
fn a_finished_altitude_is_selected_as_it_is() {
    let mut tried = Tried::new();
    let feet = |tried: &Tried| tried.alerter.shown(tried.now).feet;
    tried.alerter.select(0);
    assert_eq!(feet(&tried), Some(0));
    tried.alerter.select(4_321);
    assert_eq!(feet(&tried), Some(4_321));
    tried.at(4_321.0);
    assert_eq!(tried.at(4_700.0), Stage::Left);
    for same in [4_321, -1_001, 50_001, i32::MIN, i32::MAX] {
        tried.alerter.select(same);
        assert_eq!(feet(&tried), Some(4_321), "{same}");
        assert_eq!(tried.at(4_700.0), Stage::Left);
    }
    tried.alerter.select(5_000);
    assert_eq!(tried.at(4_700.0), Stage::Approaching);
    for last in [-1_000, 50_000] {
        tried.alerter.select(last);
        assert_eq!(feet(&tried), Some(last));
    }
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

    // And what sounded before is news again, although the aircraft has not been farther back.
    let mut tried = Tried::new();
    for _ in 0..2 {
        tried.at(4_199.0);
        tried.at(4_201.0);
        assert!(tried.alerter.sounds());
        tried.alerter.step(tried.now, None);
    }
}

#[test]
fn a_clock_that_was_set_back_begins_the_time_anew() {
    let mut tried = Tried::new();
    tried.now = Time::START.after(LONG);
    tried.at(6_000.0);
    tried.at(4_900.0);
    tried.now = Time::START;
    tried.at(4_900.0);
    let halves = tried.flashes(4_900.0);
    assert!((9..=10).contains(&halves), "{halves}");
}

/// [2: PFD-040]
#[test]
fn a_minimum_altitude_lies_between_the_steps() {
    let way = |from: i32, step, clicks: &[i8], minimum| {
        let unit = InFeet;
        let mut alerter = Alerter::default();
        alerter.core.turn(by(from), SELECTABLE, None);
        let mut seen = Vec::new();
        for clicks in clicks {
            alerter.turn(*clicks, step, unit, None, minimum);
            seen.push(alerter.core.feet().unwrap());
        }
        seen
    };
    let minimum = Some(1_180);
    let small = |from, clicks: &[i8]| way(from, SMALL, clicks, minimum);
    let large = |from, clicks: &[i8]| way(from, LARGE, clicks, minimum);
    assert_eq!(small(1_000, &[1, 1, 1, 1]), [1_100, 1_180, 1_200, 1_300]);
    assert_eq!(small(1_300, &[-1, -1, -1]), [1_200, 1_180, 1_100]);
    assert_eq!(small(1_000, &[4, -4]), [1_300, 1_000]);
    assert_eq!(large(1_000, &[1, 1, 1]), [1_180, 2_100, 3_100]);
    assert_eq!(large(3_000, &[-1, -1, -1]), [2_000, 1_180, 200]);
    // One of whole hundreds has a step of its own already.
    assert_eq!(way(1_000, LARGE, &[1, 1], Some(1_300)), [2_000, 3_000]);
    // Without it the steps go on from the next hundred.
    assert_eq!(way(1_180, SMALL, &[1, 1], None), [1_200, 1_300]);
    assert_eq!(way(1_180, SMALL, &[-1, -1], None), [1_100, 1_000]);
    assert_eq!(way(-150, SMALL, &[1], None), [-100]);
    assert_eq!(way(-150, SMALL, &[-1], None), [-200]);
}

/// What stands in the box while the tape is in meters, after each of these turns.
fn in_meters(altitude: Option<f64>, minimum: Option<i32>, turns: &[(i8, i32)]) -> Vec<i32> {
    let mut alerter = Alerter::default();
    let mut seen = Vec::new();
    for (clicks, step) in turns {
        alerter.turn(*clicks, *step, Meters, altitude.map(Feet), minimum);
        let feet = f64::from(alerter.core.feet().unwrap());
        seen.push((feet * 0.3048).round() as i32);
    }
    seen
}

#[test]
fn in_meters_the_rings_select_five_hundreds_and_fifties() {
    let turns = [(3, LARGE), (-2, SMALL), (-4, LARGE), (1, SMALL)];
    assert_eq!(in_meters(None, None, &turns), [1_500, 1_400, -300, -250]);
    for (meters, first) in [(1_024.0, 1_050), (1_026.0, 1_100), (-26.0, 0), (-24.0, 50)] {
        let altitude = Some(meters / 0.3048);
        assert_eq!(
            in_meters(altitude, None, &[(1, SMALL)]),
            [first],
            "{meters}"
        );
    }
    // Every step is a whole fifty, up to the last and down again.
    let up = in_meters(None, None, &[(1, SMALL); 304]);
    assert!(up.iter().copied().eq((1..=304).map(|step| step * 50)));
    let ends = [
        (127, LARGE),
        (1, SMALL),
        (-1, SMALL),
        (-127, LARGE),
        (1, SMALL),
    ];
    assert_eq!(
        in_meters(None, None, &ends),
        [15_200, 15_200, 15_150, -300, -250]
    );
}

/// [2: PFD-040]
#[test]
fn a_minimum_altitude_lies_between_the_steps_in_meters_too() {
    // 1180 ft are 360 m, and 1640 ft are 500 m, which have a step of their own.
    let up = [(6, SMALL), (1, SMALL), (1, SMALL), (1, SMALL)];
    assert_eq!(in_meters(None, Some(1_180), &up), [300, 350, 360, 400]);
    let down = [(1, LARGE), (-1, LARGE)];
    assert_eq!(in_meters(None, Some(1_180), &down), [360, -100]);
    assert_eq!(in_meters(None, Some(1_640), &[(2, LARGE)]), [1_000]);
}

/// Another unit on the tape leaves the selected altitude as it is, and the next click goes by its steps.
#[test]
fn an_altitude_selected_in_feet_goes_on_in_meters() {
    let mut alerter = Alerter::default();
    alerter.turn(1, LARGE, InFeet, None, None);
    alerter.turn(1, SMALL, Meters, None, None);
    assert_eq!(alerter.core.feet(), Some(1_148), "350 m");
    alerter.turn(-1, SMALL, InFeet, None, None);
    assert_eq!(alerter.core.feet(), Some(1_100));
}

/// It sounds in one step when a thousand feet are left, and when the aircraft leaves the altitude. Coming within
/// two hundred feet makes no sound.
///
/// [2: PFD-174, PFD-175, PFD-176]
#[test]
fn the_tone_sounds_once_a_thousand_feet_before_and_when_the_altitude_is_left() {
    let mut tried = Tried::new();
    for (altitude, sounds) in [
        (2_999.0, false),
        (3_000.0, true),
        (3_100.0, false),
        (3_800.0, false),
        (4_201.0, true),
        (4_300.0, false),
        (4_200.0, false),
        (4_000.0, false),
        (3_799.0, true),
    ] {
        tried.at(altitude);
        assert_eq!(tried.alerter.sounds(), sounds, "{altitude}");
    }
    // Neither a lost altitude nor another selected one sounds, nor where the aircraft is then.
    tried.alerter.step(tried.now, None);
    assert!(!tried.alerter.sounds());
    tried.at(4_300.0);
    assert!(!tried.alerter.sounds());
    tried.alerter.turn(1, LARGE, InFeet, None, None);
    tried.at(4_300.0);
    assert!(!tried.alerter.sounds());
}

/// An approach that is broken off and flown again is told again. A new flight is silent.
///
/// [2: PFD-174 normal]
#[test]
fn each_approach_is_told_and_a_new_flight_is_not() {
    let mut tried = Tried::new();
    tried.at(2_900.0);
    for _ in 0..2 {
        tried.at(3_100.0);
        assert!(tried.alerter.sounds());
        tried.at(2_900.0);
        assert!(!tried.alerter.sounds());
    }
    tried.at(3_100.0);
    tried.alerter.new_flight();
    assert!(!tried.alerter.sounds());
}

/// An aircraft that flies level at a mark goes to and fro over it. It hears the tone once, and again when it has been
/// farther back.
///
/// [2: PFD-268]
#[test]
fn to_and_fro_over_a_mark_makes_one_tone() {
    let mut tried = Tried::new();
    let mut tones = |[before, beyond]: [f64; 2]| {
        tried.at(before);
        let looks = (0..9).flat_map(|_| [beyond, before]);
        let sounds = looks.map(|altitude| {
            tried.at(altitude);
            tried.alerter.sounds()
        });
        sounds.filter(|sounds| *sounds).count()
    };
    // A thousand feet are left.
    assert_eq!(tones([2_999.5, 3_000.5]), 1);
    assert_eq!(tones([2_951.0, 3_000.5]), 0);
    assert_eq!(tones([2_949.0, 3_001.0]), 9);
    // The aircraft leaves the altitude.
    let _comes = tones([4_000.0, 4_000.0]);
    assert_eq!(tones([4_199.5, 4_200.5]), 1);
    assert_eq!(tones([4_149.0, 4_201.0]), 9);
}

/// Another altitude has tones of its own, also when the aircraft is where it was.
///
/// [2: PFD-268 normal]
#[test]
fn another_altitude_has_its_own_tones() {
    let mut tried = Tried::new();
    for _ in 0..3 {
        tried.at(2_990.0);
        tried.at(3_010.0);
        assert!(tried.alerter.sounds());
        tried.alerter.turn(1, LARGE, InFeet, None, None);
        tried.alerter.turn(-1, LARGE, InFeet, None, None);
    }
}

/// Who comes past both marks in one step has passed the first. The way back to an altitude that was left makes no
/// tone: its amber stays until the aircraft is there.
///
/// [2: PFD-268 limit]
#[test]
fn a_jump_to_the_altitude_is_told_and_the_way_back_is_not() {
    let mut tried = Tried::new();
    for (altitude, sounds) in [
        (2_000.0, false),
        (3_900.0, true),
        (4_201.0, true),
        (6_000.0, false),
        (4_900.0, false),
        (4_000.0, false),
    ] {
        tried.at(altitude);
        assert_eq!(tried.alerter.sounds(), sounds, "{altitude}");
    }
}
