// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_scales::table::entries;
use rows::ids::row_id;
use sim1000_avionics::autopilot::installation::{COLUMNS, OF_172S};

use crate::requirements::rows;

/// The ways in which a requirement may write a number with its unit.
fn written(number: f64, unit: &str) -> Vec<String> {
    let whole = number.fract() == 0.0;
    let thousands = |number: f64| {
        let (sign, size) = (if number < 0.0 { "-" } else { "" }, number.abs());
        let (over, rest) = ((size / 1_000.0).floor(), size % 1_000.0);
        match (whole, over) {
            (true, 1.0..) => format!("{sign}{over:.0},{rest:03.0}"),
            _ => format!("{number}"),
        }
    };
    let figures = thousands(number);
    let units: &[&str] = match unit {
        "deg" => &["°"],
        "ft/min" => &[" fpm", " to +1,500 fpm"],
        "kt" => &[" kias", " KIAS", " kts", " kt", " to 150 kts", " and at"],
        "s" => &[" s", " seconds", " second", " and 20 seconds"],
        "ft" => &[" feet", " ft"],
        _ => &[""],
    };
    let mut out: Vec<_> = units
        .iter()
        .map(|unit| format!("{figures}{unit}"))
        .collect();
    let words = [(3.0, "three"), (5.0, "five"), (10.0, "ten")];
    for (_, word) in words.into_iter().filter(|(is, _)| *is == number) {
        out.push(format!("{word} seconds"));
    }
    if (number, unit) == (60.0, "s") {
        out.push("one minute".into());
    }
    out
}

/// Whether a number stands in a text by itself: not as the end of a longer one, nor without its sign.
fn stands_in(text: &str, number: &str) -> bool {
    let goes_on =
        |before: &str| before.ends_with(|last: char| "-.,".contains(last) || last.is_ascii_digit());
    let mut places = text.match_indices(number);
    places.any(|(at, _)| !goes_on(&text[..at]))
}

/// Each number stands in the text of the requirement that it cites, with its unit.
#[test]
fn each_value_of_the_autopilot_is_that_of_its_requirement() {
    let table = rows();
    for entry in entries(OF_172S, COLUMNS).unwrap() {
        let [row, value, unit, is] = entry.unwrap().cells;
        let text = &table[&row_id("2", row).unwrap()].text;
        let ways = written(is.parse().unwrap(), unit);
        assert!(
            ways.iter().any(|way| stands_in(text, way)),
            "{row} has no {value} of {is} {unit}: {text:?}"
        );
    }
}
