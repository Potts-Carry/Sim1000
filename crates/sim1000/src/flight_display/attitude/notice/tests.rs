// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Attitude, Failure, Reading};
use sim_glass::{Faces, Rgba8};
use sim1000_avionics::flight_display::FlightDisplay;

use super::*;
use crate::colours::{GROUND, SKY, SKY_LOW, YELLOW};
use crate::seen::{Seen, areas, instrument, lines, near, texts};

const ALIGNING: [(AttitudeNotice, &str); 2] = [
    (AttitudeNotice::StandStill, "AHRS ALIGN: Remain Stationary"),
    (AttitudeNotice::WingsLevel, "AHRS ALIGN: Keep Wings Level"),
];

fn told(attitude: Attitude, notice: Option<AttitudeNotice>) -> Vec<Seen> {
    let display = FlightDisplay {
        attitude,
        attitude_notice: notice,
        ..FlightDisplay::default()
    };
    instrument(&display, 1)
}

fn has(seen: &[Seen], colour: Rgba8) -> bool {
    seen.iter().any(|one| one.colour == colour)
}

/// The areas above the symbol of the aircraft that have the colour of a caution, which is also that of the symbol.
fn boxes(seen: &[Seen]) -> Vec<Vec<[f32; 2]>> {
    let mut all = areas(seen, AMBER);
    all.retain(|area| area.iter().all(|[_, y]| *y < NOSE.y - 50.0));
    all
}

/// [2: SYS-063] [2: SYS-083]
#[test]
fn an_alignment_leaves_the_scale_and_the_symbol_without_a_horizon() {
    for (notice, words) in ALIGNING {
        let seen = told(Attitude::default(), Some(notice));
        let all = texts(&seen, WHITE);
        let [(word, at)] = &all[..] else {
            panic!("{all:?}");
        };
        assert_eq!(word, words);
        assert!((at[1] - (NOSE.y - 48.3)).abs() < 1.0);
        for gone in [SKY, SKY_LOW, GROUND, Rgba8::rgb(255, 0, 0)] {
            assert!(!has(&seen, gone), "{gone:?}");
        }
        // The two triangles stand one above the other at the top.
        let tips: Vec<_> = areas(&seen, WHITE).iter().map(|area| area[0]).collect();
        assert!(near(tips[0], [NOSE.x, NOSE.y - 196.5]));
        assert!(near(tips[1], [NOSE.x, NOSE.y - 192.0]));
        assert_eq!(tips.len(), 2);
        assert!(has(&seen, YELLOW));
    }
}

/// [2: SYS-085]
#[test]
fn a_calibration_is_asked_for_over_the_attitude() {
    let level = crate::seen::attitude(0.0, 0.0, 0.0).attitude;
    let seen = told(level, Some(AttitudeNotice::Calibrate));
    assert!(has(&seen, SKY) && has(&seen, GROUND));
    let [ground] = &boxes(&seen)[..] else {
        panic!("one box");
    };
    let [left, right] = [f32::min, f32::max].map(|most| {
        let all = ground.iter().map(|at| at[0]);
        all.reduce(most).unwrap()
    });
    assert!((left - (NOSE.x - 152.0)).abs() < 1.0 && (right - (NOSE.x + 152.0)).abs() < 1.0);
    // The figures of the scale have a dark edge.
    let mut words = texts(&seen, BLACK);
    words.retain(|(word, _)| word.parse::<u8>().is_err());
    let [(word, at)] = &words[..] else {
        panic!("{words:?}");
    };
    assert_eq!(word, "CALIBRATE AHRS/MAG");
    assert!((at[1] - (NOSE.y - 85.4)).abs() < 0.1);
    // It is not there without its cause, and the cross stands alone.
    assert!(boxes(&told(level, None)).is_empty());
    let lost = Attitude {
        bank: Reading::failed(Failure::Told),
        ..level
    };
    let lost = told(lost, Some(AttitudeNotice::Calibrate));
    assert!(!has(&lost, AMBER));
    let red = Rgba8::rgb(255, 0, 0);
    let ends = [
        [[266.0, 67.0], [654.0, 407.0]],
        [[654.0, 67.0], [266.0, 407.0]],
    ];
    assert_eq!(lines(&lost, red, 1.5), ends);
}

/// As wide as in the table of the guide, where the other words of the alignment do not stand.
#[test]
fn the_words_are_as_wide_as_in_the_figure() {
    let faces = Faces::load().unwrap();
    let wide = |words: &str| faces.width(WORDS.face, WORDS.size, words).unwrap();
    let [long, short] = ALIGNING.map(|(_, words)| wide(words));
    assert!((short - 343.0).abs() < 12.0, "{short}");
    assert!((short..=WIDEST).contains(&long), "{long}");
    let calibrate = wide("CALIBRATE AHRS/MAG");
    assert!(calibrate > WIDTH - 12.0, "{calibrate}");
}
