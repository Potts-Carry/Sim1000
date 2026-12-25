// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::super::tests::{at, ground_at};
use super::*;
use crate::colours::{GROUND, SKY, SKY_LOW, WHITE};
use crate::seen::{At, areas, lines};

/// The chevrons, each as its two arms, the highest first.
fn chevrons_at(pitch: f64) -> Vec<Vec<At>> {
    let mut all = areas(&at(pitch, 0.0, 0.0), CHEVRON);
    all.sort_by(|a, b| a[0][1].total_cmp(&b[0][1]));
    all
}

/// The places in 02177-03b#fig-2-53: from the nose up to the tip and to the fork of each.
#[test]
fn the_chevrons_stand_where_the_figure_has_them() {
    for (pitch, wanted) in [
        (46.0, [[30.5, 53.0], [100.0, 125.0]]),
        (-37.8, [[48.5, 25.0], [-19.0, -41.0]]),
    ] {
        let all = chevrons_at(pitch);
        for [tip, fork] in wanted {
            let there = |arm: &&Vec<At>| {
                (285.0 - arm[1][1] - tip).abs() < 1.5 && (285.0 - arm[4][1] - fork).abs() < 2.5
            };
            assert_eq!(all.iter().filter(there).count(), 2, "{pitch} {tip}");
        }
    }
}

/// The pitch at the tip of each chevron and at its end, from the lowest.
fn reached(pitch: f64) -> Vec<[i32; 2]> {
    let value = |y: f32| {
        let up = (285.0 - y) / 384.0;
        (pitch as f32 + up.atan().to_degrees()).round() as i32
    };
    let mut out: Vec<_> = chevrons_at(pitch)
        .iter()
        .map(|arm| [value(arm[1][1]), value(arm[2][1])])
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// [2: PFD-208 limit]
#[test]
fn red_chevrons_begin_at_fifty_degrees_above_and_at_thirty_below() {
    let mut all: Vec<_> = (-18_i32..=18)
        .flat_map(|step| reached(f64::from(step) * 5.0))
        .collect();
    all.sort_unstable();
    all.dedup();
    let below = [
        [-81, -89],
        [-71, -79],
        [-61, -69],
        [-51, -59],
        [-41, -49],
        [-31, -39],
    ];
    let above = [[51, 59], [61, 69], [71, 79], [81, 89]];
    assert_eq!(all, [&below[..], &above[..]].concat());
}

/// [2: PFD-208 normal]
#[test]
fn the_chevrons_point_to_the_horizon() {
    for pitch in [60.0, -60.0] {
        for arm in chevrons_at(pitch) {
            let [tip, tail, gap] = [arm[1], arm[2], arm[3]];
            // The horizon is below a nose that points up.
            assert_eq!(tip[1] > tail[1], pitch > 0.0);
            assert!((tip[0] - 460.0).abs() < (gap[0] - 460.0).abs());
            assert!((gap[0] - 460.0).abs() < (tail[0] - 460.0).abs());
        }
    }
    assert!(chevrons_at(0.0).is_empty());
}

#[test]
fn no_chevron_reaches_a_tape_in_a_steep_bank() {
    for pitch in -90_i32..=90 {
        for arm in areas(&at(f64::from(pitch), 90.0, 0.0), CHEVRON) {
            assert!(
                arm.iter().all(|[x, _]| (238.0..703.0).contains(x)),
                "{pitch}"
            );
        }
    }
}

/// Two places at the edge of the screen towards the horizon, one in the band and one before it. They
/// stand beside the middle, where nothing else is drawn.
fn beside_the_band(pitch: f64, bank: f64) -> [At; 2] {
    let (sin, cos) = (-bank as f32).to_radians().sin_cos();
    let side = if pitch > 0.0 { 1.0 } else { -1.0 };
    let toward = [-side * sin, side * cos];
    let on_it = |far: f32| [460.0 + toward[0] * far, 285.0 + toward[1] * far];
    let inside = |[x, y]: At| (0.0..1_024.0).contains(&x) && (0.0..768.0).contains(&y);
    let far = (0..800)
        .map(|far| far as f32)
        .take_while(|far| inside(on_it(*far)));
    let far = far.last().unwrap();
    [far - 90.0, far - 110.0].map(|far| {
        let [x, y] = on_it(far);
        [x + 110.0 * toward[1], y - 110.0 * toward[0]]
    })
}

/// [2: PFD-232 normal]
#[test]
fn a_band_of_the_sky_stays_at_the_top_when_the_nose_is_low() {
    let seen = at(-37.8, 0.0, 0.0);
    assert_eq!(ground_at(&seen, [300.0, 97.0]), SKY_LOW);
    assert_eq!(ground_at(&seen, [300.0, 102.0]), GROUND);
}

/// [2: PFD-232, PFD-233 limit]
#[test]
fn a_band_of_the_other_side_stays_in_view_at_every_steep_pitch_and_bank() {
    for pitch in [90.0, 70.0, 65.0, -65.0, -70.0, -90.0] {
        for step in 0_i32..24 {
            let bank = f64::from(step) * 15.0 - 180.0;
            let seen = at(pitch, bank, 0.0);
            let wanted = if pitch > 0.0 {
                [GROUND, SKY]
            } else {
                [SKY_LOW, GROUND]
            };
            let places = beside_the_band(pitch, bank);
            assert_eq!(
                places.map(|place| ground_at(&seen, place)),
                wanted,
                "{pitch} {bank}"
            );
            // It is not the horizon, so no line says that it is.
            let long = |[a, b]: &[At; 2]| (b[0] - a[0]).hypot(b[1] - a[1]) > 1_300.0;
            assert!(!lines(&seen, WHITE, 2.0).iter().any(long), "{pitch} {bank}");
        }
    }
}
