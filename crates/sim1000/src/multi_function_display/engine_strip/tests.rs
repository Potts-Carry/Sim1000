// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use core::num::NonZeroU8;
use core::time::Duration;

use sim1000_avionics::engine_strip::{CylinderHeat, Hottest, Pointer};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;

use super::*;
use crate::seen::{Seen, Shape, areas, lines, near, right, texts};

const RED: sim_glass::Rgba8 = sim_glass::Rgba8::rgb(255, 0, 0);

pub(super) fn pointer(value: f32) -> Pointer {
    Pointer {
        at: Some(value),
        is_dark: false,
    }
}

/// The values of 02177-03b#fig-3-3.
pub(super) fn figure() -> EngineStrip {
    EngineStrip {
        page: StripPage::Engine,
        speed: pointer(2_200.0),
        fuel_flow: pointer(10.5),
        oil_pressure: pointer(73.0),
        oil_temperature: pointer(171.0),
        exhaust: NonZeroU8::new(1).map(|cylinder| Hottest {
            cylinder,
            fahrenheit: 1_350.0,
        }),
        fuel: [pointer(14.75); 2],
        totalizer: Some([11.0, 17.0]),
        cylinders: [CylinderHeat::default(); 4],
        selected: None,
        peaks: None,
        is_alarming: false,
        in_service: Duration::from_secs(3_600),
        volts: [Some(28.0); 2],
        amperes: [Some(11.0), Some(3.0)],
    }
}

pub(super) fn seen(engine: EngineStrip) -> Vec<Seen> {
    let shown = MultiFunctionDisplay {
        engine,
        ..MultiFunctionDisplay::default()
    };
    right(&shown).swap_remove(5)
}

pub(super) fn words(seen: &[Seen]) -> Vec<String> {
    texts(seen, WHITE)
        .into_iter()
        .map(|(word, _)| word)
        .collect()
}

/// The place of a word, across and down.
pub(super) fn place(seen: &[Seen], word: &str) -> [f32; 2] {
    let texts = texts(seen, WHITE);
    texts.iter().find(|(text, _)| text == word).unwrap().1
}

/// How many fields are crossed out. A cross has two lines.
pub(super) fn crosses(seen: &[Seen]) -> usize {
    lines(seen, RED, 1.5).len() / 2
}

/// [2: EIS-001] [2: EIS-006] [2: EIS-007] [2: EIS-040]
#[test]
fn the_gauges_stand_in_their_order_from_the_top() {
    let seen = seen(figure());
    let order = [
        "RPM",
        "FFLOW GPH",
        "Oil PRES",
        "Oil TEMP",
        "EGT",
        "Fuel QTY GAL",
        "ENG HRS",
        "Electrical",
        "Bus",
        "Volts",
        "Battery",
        "Amps",
    ];
    let places = order.map(|word| place(&seen, word)[1]);
    assert!(places.is_sorted(), "{places:?}");
    assert!(!words(&seen).iter().any(|word| word == "VAC"));
    assert_eq!(crosses(&seen), 0);
}

/// [2: EIS-014 normal] [2: EIS-023 normal] [2: EIS-024 normal] [2: EIS-025 normal] [2: EIS-062]
#[test]
fn figures_are_written_as_in_the_original() {
    let words = words(&seen(figure()));
    for word in [
        "2200", "0", "3000", "20", "0001.0", "28.0", "+11.0", "+3.0", "F",
    ] {
        assert!(words.iter().any(|text| text == word), "{word}: {words:?}");
    }
    assert_eq!(signed(-0.04), "+0.0");
    assert_eq!(signed(-3.06), "-3.1");
}

/// [2: EIS-008] [2: EIS-009] [2: EIS-010] [2: EIS-011] [2: EIS-015] [2: EIS-065]
#[test]
fn bands_reach_as_far_as_the_table_says() {
    let seen = seen(figure());
    let arcs = seen.iter().filter_map(|one| match one.shape {
        Shape::Arc(_, radius, [start, sweep]) if radius < 60.0 => Some((one.colour, start, sweep)),
        _ => None,
    });
    let arcs: Vec<_> = arcs.collect();
    let colours: Vec<_> = arcs.iter().map(|(colour, ..)| *colour).collect();
    assert_eq!(colours, [WHITE, GAUGE_GREEN, WHITE, GAUGE_RED]);
    // 2100 of 3000 lies as far to the right as 900 lies to the left of the end.
    let (_, start, sweep) = arcs[1];
    assert!((start - (-112.8 + 225.6 * 0.7)).abs() < 0.1, "{start}");
    assert!((sweep - 225.6 * 400.0 / 3_000.0).abs() < 0.1, "{sweep}");
    let across = |colour| -> Vec<[f32; 2]> {
        let areas = areas(&seen, colour);
        areas.iter().map(|area| [area[0][0], area[1][0]]).collect()
    };
    let x = |share: f32| 13.0 + 126.5 * share;
    let expected = [
        [x(0.0), x(12.0 / 20.0)],
        [x(50.0 / 120.0), x(90.0 / 120.0)],
        [x(25.0 / 175.0), x(170.0 / 175.0)],
        [x(5.0 / 29.5), x(24.0 / 29.5)],
    ];
    let green = across(GAUGE_GREEN);
    assert_eq!(green.len(), expected.len());
    assert!(green.into_iter().zip(expected).all(|(a, b)| near(a, b)));
    assert_eq!(across(GAUGE_RED).len(), 4);
    assert!(near(across(GAUGE_AMBER)[0], [x(1.0 / 29.5), x(5.0 / 29.5)]));
}

/// [2: EIS-067]
#[test]
fn the_scales_have_so_many_parts() {
    let seen = seen(figure());
    let upright = lines(&seen, WHITE, 1.0)
        .into_iter()
        .filter(|[from, to]| from[0] == to[0]);
    let feet: Vec<_> = upright.map(|[from, _]| from[1]).collect();
    let parts = [229.7_f32, 289.7, 349.7, 409.7].map(|line| {
        let on_it = feet.iter().filter(|foot| (**foot - line).abs() < 0.1);
        on_it.count().saturating_sub(1)
    });
    assert_eq!(parts, [10, 1, 1, 8]);
}

/// The lowest or highest corner of every pointer, from the top.
pub(super) fn tips(seen: &[Seen]) -> Vec<[f32; 2]> {
    let pointers = areas(seen, WHITE);
    let tip = |corners: &Vec<[f32; 2]>| match corners[..] {
        [_, _, _, tip, _] | [tip, _, _] => Some(tip),
        _ => None,
    };
    pointers.iter().filter_map(tip).collect()
}

/// [2: EIS-015 limit] [2: EIS-018 normal] [2: EIS-022 normal] [2: EIS-067]
#[test]
fn pointers_stand_where_the_value_is_and_not_beyond_the_scale() {
    let shown = seen(figure());
    let all = tips(&shown);
    // The first is a corner of the round gauge's pointer, whose head has five corners too.
    let x: Vec<_> = all[1..].iter().map(|tip| tip[0]).collect();
    let at = |share: f32| 13.0 + 126.5 * share;
    let expected = [10.5 / 20.0, 73.0 / 120.0, 96.0 / 175.0, 0.25, 0.5, 0.5].map(at);
    assert_eq!(x.len(), expected.len());
    assert!(
        x.iter().zip(expected).all(|(a, b)| (a - b).abs() < 0.1),
        "{x:?}"
    );
    let inside = texts(&shown, BLACK);
    let letters: Vec<_> = inside.iter().map(|(word, _)| word.as_str()).collect();
    assert_eq!(letters, ["1", "L", "R"]);
    // Left stands above the line and right below it.
    assert!(inside[1].1[1] < all[5][1] && all[6][1] < inside[2].1[1]);
    let beyond = EngineStrip {
        fuel_flow: pointer(35.0),
        oil_pressure: pointer(-5.0),
        ..figure()
    };
    let beyond = tips(&seen(beyond));
    assert!((beyond[1][0] - at(1.0)).abs() < 0.1 && (beyond[2][0] - at(0.0)).abs() < 0.1);
}

/// [2: EIS-004 limit]
#[test]
fn a_dark_pointer_is_not_drawn_and_nothing_is_crossed_out() {
    let mut strip = figure();
    strip.speed.is_dark = true;
    strip.oil_pressure.is_dark = true;
    strip.fuel[1].is_dark = true;
    let seen = seen(strip);
    assert_eq!(tips(&seen).len(), 4);
    assert!(!words(&seen).iter().any(|word| word == "2200"));
    assert_eq!(crosses(&seen), 0);
}

/// [2: EIS-005 invalid]
#[test]
fn what_is_not_known_is_crossed_out_alone() {
    let nothing = seen(EngineStrip::default());
    // Five gauges, two tanks, two buses and two batteries.
    assert_eq!(crosses(&nothing), 11);
    assert!(tips(&nothing).is_empty());
    let mut strip = figure();
    strip.fuel[0].at = None;
    let seen = seen(strip);
    assert_eq!(crosses(&seen), 1);
    let [[from, to], _] = lines(&seen, RED, 1.5)[..] else {
        panic!();
    };
    // Above the line of the gauge, where the left tank has its pointer.
    assert!(from[1].max(to[1]) < 532.7);
}

/// Where the pointers of the oil pressure and the oil temperature stand, across, with these values.
fn oil_tips(pressure: f32, temperature: f32) -> [f32; 2] {
    let strip = EngineStrip {
        oil_pressure: pointer(pressure),
        oil_temperature: pointer(temperature),
        ..figure()
    };
    let all = tips(&seen(strip));
    // Behind the round gauge and the fuel flow.
    [all[2][0], all[3][0]]
}

/// The place across the strip at this share of a scale.
fn across(share: f32) -> f32 {
    13.0 + 126.5 * share
}

/// [2: EIS-063]
#[test]
fn the_scale_of_the_oil_pressure_and_its_red_bands_end_where_they_are_said_to() {
    for (value, share) in [
        (0.0, 0.0),
        (60.0, 0.5),
        (120.0, 1.0),
        (-5.0, 0.0),
        (150.0, 1.0),
    ] {
        let [x, _] = oil_tips(value, 171.0);
        assert!((x - across(share)).abs() < 0.1, "{value}: {x}");
    }
    // The bands of this gauge stand just above its line, the second one of the straight gauges.
    let red = areas(&seen(figure()), GAUGE_RED);
    let of_pressure = red
        .iter()
        .filter(|area| area.iter().all(|[_, y]| (281.0..289.0).contains(y)));
    let ends: Vec<_> = of_pressure.map(|area| [area[0][0], area[1][0]]).collect();
    let [low, high] = ends[..] else {
        panic!("{ends:?}");
    };
    assert!(near(low, [across(0.0), across(20.0 / 120.0)]), "{low:?}");
    assert!(near(high, [across(115.0 / 120.0), across(1.0)]), "{high:?}");
}

/// [2: EIS-064]
#[test]
fn the_scale_of_the_oil_temperature_runs_between_its_two_ends() {
    for (value, share) in [
        (75.0, 0.0),
        (162.5, 0.5),
        (250.0, 1.0),
        (60.0, 0.0),
        (300.0, 1.0),
    ] {
        let [_, x] = oil_tips(73.0, value);
        assert!((x - across(share)).abs() < 0.1, "{value}: {x}");
    }
}
