// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use core::num::NonZeroU8;

use sim1000_avionics::engine_strip::{CylinderHeat, StripPage};

use super::super::tests::{crosses, figure, place, seen, tips, words};
use super::*;
use crate::seen::{Seen, areas, lines, texts};

/// The values of 02177-03b#fig-3-11, #fig-3-12 and #fig-3-13, with the last two cylinders colder.
fn lean() -> EngineStrip {
    let cylinder = |exhaust, head| CylinderHeat {
        exhaust: Some(exhaust),
        head: Some(head),
    };
    EngineStrip {
        page: StripPage::Lean,
        cylinders: [
            cylinder(1_350.0, 350.0),
            cylinder(1_350.0, 350.0),
            cylinder(1_274.0, 349.0),
            cylinder(1_100.0, 700.0),
        ],
        selected: NonZeroU8::new(1),
        ..figure()
    }
}

/// How many parts the columns of a graph have.
fn parts(seen: &[Seen], graph: &Graph) -> [usize; 4] {
    let areas = areas(seen, WHITE);
    COLUMNS.map(|x| {
        let is_part = |corners: &&Vec<[f32; 2]>| {
            corners.iter().all(|[across, down]| {
                let high = graph.foot - graph.height_of(graph.ends[1]);
                ((across - x).abs() - WIDTH / 2.0).abs() < 0.1
                    && (graph.foot - high - 0.1..graph.foot + 0.1).contains(down)
            })
        };
        areas.iter().filter(is_part).count()
    })
}

/// [2: EIS-028 normal] [2: EIS-041, EIS-073, EIS-074]
#[test]
fn both_graphs_stand_between_the_fuel_flow_and_the_tanks() {
    let seen = seen(lean());
    let order = [
        "RPM",
        "FFLOW GPH",
        "EGT °F",
        "CHT °F",
        "Fuel QTY GAL",
        "Electrical",
    ];
    let places = order.map(|word| place(&seen, word)[1]);
    assert!(places.is_sorted(), "{places:?}");
    for (label, figures) in [("FFLOW GPH", "10.5"), ("EGT °F", "1350"), ("CHT °F", "350")] {
        let [left, right] = [label, figures].map(|word| place(&seen, word));
        assert!((left[1] - right[1]).abs() < 0.1 && left[0] < right[0]);
    }
    assert!(!words(&seen).iter().any(|word| word == "Peak"));
    // The head of the round gauge and a pointer for each tank.
    assert_eq!(tips(&seen).len(), 3);
    assert_eq!(crosses(&seen), 0);
}

/// [2: EIS-041 limit] [2: EIS-075]
#[test]
fn a_column_has_a_part_for_every_25_degrees_that_are_reached() {
    let seen = seen(lean());
    assert_eq!(parts(&seen, &EXHAUSTS), [4, 4, 0, 0]);
    assert_eq!(parts(&seen, &HEADS), [6, 6, 5, 12]);
    // The hot one has no part beyond the end of its scale.
    let [_, _, _, x] = COLUMNS;
    let is_part = |corners: &&Vec<[f32; 2]>| {
        let mut across = corners.iter().map(|[across, _]| (across - x).abs());
        across.all(|from| (from - WIDTH / 2.0).abs() < 0.1)
    };
    let all = areas(&seen, WHITE);
    assert_eq!(all.iter().filter(is_part).count(), 12);
}

/// [2: EIS-042] [2: EIS-043]
#[test]
fn the_selected_number_is_black_on_cyan() {
    for selected in 1..=4 {
        let seen = seen(EngineStrip {
            selected: NonZeroU8::new(selected),
            ..lean()
        });
        let grounds = areas(&seen, CYAN);
        let numbers = texts(&seen, BLACK);
        let numbers: Vec<_> = numbers
            .iter()
            .filter(|(word, _)| *word == selected.to_string())
            .collect();
        assert_eq!((grounds.len(), numbers.len()), (2, 2), "{selected}");
        let x = COLUMNS[usize::from(selected) - 1];
        assert!(numbers.iter().all(|(_, at)| (at[0] - x).abs() < 0.1));
        let others = words(&seen);
        let others = others.iter().filter(|word| word.len() == 1 && *word != "E");
        let digits = others.filter(|word| ["1", "2", "3", "4"].contains(&word.as_str()));
        assert_eq!(digits.count(), 6);
    }
}

/// [2: EIS-046] [2: EIS-047]
#[test]
fn a_cyan_line_marks_each_peak_and_the_figures_say_how_far_it_is() {
    let with = |peaks| {
        seen(EngineStrip {
            peaks: Some(peaks),
            ..lean()
        })
    };
    let seen = with([Some(1_385.0), None, None, Some(1_300.0)]);
    let marks = lines(&seen, CYAN, 1.5);
    assert_eq!(marks.len(), 2);
    let heights = [1_385.0, 1_300.0].map(|peak| EXHAUSTS.height_of(peak));
    for ([from, to], (y, x)) in marks
        .iter()
        .zip(heights.iter().zip([COLUMNS[0], COLUMNS[3]]))
    {
        assert!((from[1] - y).abs() < 0.1 && (to[1] - y).abs() < 0.1);
        assert!((from[0].midpoint(to[0]) - x).abs() < 0.1);
    }
    let [label, figures, unit] = ["Peak", "-35", "°F"].map(|word| place(&seen, word));
    assert!(label[0] < figures[0] && figures[0] < unit[0]);
    assert!(place(&seen, "1350")[1] < figures[1] && figures[1] < place(&seen, "350")[1]);
    // At the peak itself, and with a peak of another cylinder alone.
    let seen = with([Some(1_350.2), None, None, None]);
    assert!(words(&seen).iter().any(|word| word == "0"));
    assert!(!words(&seen).iter().any(|word| word == "-0"));
    let seen = with([None, Some(1_400.0), None, None]);
    assert!(!words(&seen).iter().any(|word| word == "Peak"));
}

/// [2: EIS-005 invalid]
#[test]
fn a_cylinder_that_is_not_known_is_crossed_out() {
    let nothing = EngineStrip {
        cylinders: [CylinderHeat::default(); 4],
        selected: None,
        peaks: Some([None; 4]),
        ..lean()
    };
    // Four columns and the figures, for exhausts and heads.
    assert_eq!(crosses(&seen(nothing)), 10);
    let mut one = lean();
    one.cylinders[1].exhaust = None;
    assert_eq!(crosses(&seen(one)), 1);
    one.selected = NonZeroU8::new(2);
    assert_eq!(crosses(&seen(one)), 2);
}
