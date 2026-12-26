// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::collections::BTreeSet;

use rows::ids::row_id;
use sim1000_avionics::gauges::{Gauge, OF_172S, Part, Span, read};

use crate::requirements::rows;

/// The option without which the aircraft has no vacuum gauge.
const GYRO: &str = "opt: vacuum-driven standby gyro";

fn spans() -> Vec<Span<'static>> {
    read(OF_172S).unwrap().map(Result::unwrap).collect()
}

const GAUGES: [Gauge; 7] = [
    Gauge::Rpm,
    Gauge::FuelFlow,
    Gauge::OilPressure,
    Gauge::OilTemperature,
    Gauge::Exhaust,
    Gauge::FuelQuantity,
    Gauge::Vacuum,
];

/// How the requirement of a scale writes its unit.
fn unit(gauge: Gauge) -> &'static str {
    match gauge {
        Gauge::Rpm => "revolutions per minute",
        Gauge::FuelFlow => "gallons per hour",
        Gauge::OilPressure => "pounds per square inch",
        Gauge::OilTemperature | Gauge::Exhaust => "degrees fahrenheit",
        Gauge::FuelQuantity => "gallons",
        Gauge::Vacuum => "inches of mercury",
    }
}

/// How the requirements call a gauge at their beginning.
fn title(gauge: Gauge) -> &'static str {
    match gauge {
        Gauge::Rpm => "tachometer",
        Gauge::FuelFlow => "fuel flow",
        Gauge::OilPressure => "oil pressure",
        Gauge::OilTemperature => "oil temperature",
        Gauge::Exhaust => "exhaust temperature",
        Gauge::FuelQuantity => "fuel quantity",
        Gauge::Vacuum => "vacuum",
    }
}

/// The numbers in a clause.
fn numbers(clause: &str) -> Vec<f32> {
    clause
        .split(|c: char| !c.is_ascii_digit() && c != '.')
        .filter_map(|part| part.trim_end_matches('.').parse().ok())
        .collect()
}

/// A part of a gauge, its low end and its high end, as far as a requirement states them.
type Stated = (Part, Option<f32>, Option<f32>);

/// What a requirement says of the parts of a gauge. A band of which it states one end has the other
/// at the end of the scale or where the next one begins.
fn stated(text: &str) -> Vec<Stated> {
    let clause = |clause: &str| {
        let has = |word: &str| {
            clause
                .split(|c: char| !c.is_alphabetic())
                .any(|w| w == word)
        };
        let part = [
            ("white", Part::White),
            ("green", Part::Green),
            ("amber", Part::Amber),
            ("red", Part::Red),
            ("scale", Part::Scale),
            ("bar", Part::Scale),
            ("runs", Part::Scale),
        ];
        let (_, part) = part.into_iter().find(|(word, _)| has(word))?;
        match numbers(clause)[..] {
            [from, to] => Some((part, Some(from), Some(to))),
            [from] if ["from", "above", "begins"].into_iter().any(has) => {
                Some((part, Some(from), None))
            }
            [to] => Some((part, None, Some(to))),
            [] => (part != Part::Scale).then_some((part, None, None)),
            _ => panic!("more than two numbers: {clause}"),
        }
    };
    text.replace("figure 3-3", "")
        .replace(". ", "; ")
        .split([',', ';'])
        .filter_map(clause)
        .collect()
}

#[test]
fn each_part_of_a_gauge_is_what_the_requirements_say() {
    let rows = rows();
    let spans = spans();
    let cited: BTreeSet<_> = spans.iter().map(|span| span.row).collect();
    let mut said = Vec::new();
    for id in cited {
        let row = &rows[&row_id("2", id).unwrap()];
        let text = row.text.to_lowercase();
        let text = text.strip_prefix("the ").unwrap_or(&text);
        let of = spans.iter().find(|span| span.row == id).unwrap().gauge;
        assert!(text.starts_with(title(of)), "{id}: {text}");
        assert_eq!(row.gear == GYRO, of == Gauge::Vacuum, "{id}");
        said.extend(stated(text).into_iter().map(|part| (id, of, part)));
    }
    let same = |span: &Span<'_>, (_, of, (part, from, to)): &(&str, Gauge, Stated)| {
        span.gauge == *of
            && span.part == *part
            && from.is_none_or(|from| from == span.from)
            && to.is_none_or(|to| to == span.to)
    };
    for span in &spans {
        let own = said.iter().any(|words| {
            let (id, _, (_, from, to)) = words;
            *id == span.row && from.or(*to).is_some() && same(span, words)
        });
        assert!(own, "{span:?}");
    }
    for words in &said {
        assert!(spans.iter().any(|span| same(span, words)), "{words:?}");
    }
}

#[test]
fn each_gauge_is_there_with_the_unit_that_the_requirement_says() {
    let rows = rows();
    let spans = spans();
    let scales: Vec<_> = spans
        .iter()
        .filter(|span| span.part == Part::Scale)
        .collect();
    let gauges: Vec<_> = scales.iter().map(|scale| scale.gauge).collect();
    assert_eq!(gauges, GAUGES);
    for scale in scales {
        let text = &rows[&row_id("2", scale.row).unwrap()].text;
        let unit = unit(scale.gauge);
        assert!(text.to_lowercase().contains(unit), "no {unit}: {text}");
    }
}

#[test]
fn what_no_requirement_colours_is_left_without_a_band() {
    let mut open = Vec::new();
    let spans = spans();
    for scale in spans.iter().filter(|span| span.part == Part::Scale) {
        let mut end = scale.from;
        let bands = spans.iter().filter(|span| span.gauge == scale.gauge);
        for band in bands.filter(|span| span.part != Part::Scale) {
            open.extend((band.from > end).then_some((scale.gauge, end, band.from)));
            end = band.to;
        }
        open.extend((scale.to > end).then_some((scale.gauge, end, scale.to)));
    }
    let expected = [
        (Gauge::FuelFlow, 12.0, 20.0),
        (Gauge::OilPressure, 20.0, 50.0),
        (Gauge::OilPressure, 90.0, 115.0),
        (Gauge::OilTemperature, 75.0, 100.0),
        (Gauge::Exhaust, 1250.0, 1650.0),
        (Gauge::FuelQuantity, 24.0, 29.5),
        (Gauge::Vacuum, 3.0, 4.5),
        (Gauge::Vacuum, 5.5, 7.0),
    ];
    assert_eq!(open, expected);
}
