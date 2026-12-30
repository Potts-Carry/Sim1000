// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::string::{String, ToString};

use super::numbers::{Numbers, VerticalNumbersError};
use avionics_scales::table::TableError;

const TABLE: &str = include_str!("../../data/vertical-navigation.tsv");

/// [2: VNV-048] [2: VNV-096] [2: PFD-297] [2: PFD-298]
#[test]
fn the_numbers_are_those_of_the_table() {
    let numbers = Numbers::load().unwrap();
    let rules = numbers.rules;
    assert_eq!((rules.usual_deg, rules.steepest_deg), (2.5, 6.0));
    assert_eq!(
        (rules.fastest_fpm, rules.above_steepest_ft),
        (4_000.0, 250.0)
    );
    assert_eq!((numbers.before_s, numbers.again_s), (60.0, 10.0));
    // As long as the crew is told of it the core has not taken the descent back.
    assert_eq!(rules.begins_again_s, 70.0);
    assert_eq!((numbers.two_dots_ft, numbers.least_ft), (1_000.0, 100.0));
    assert_eq!(
        (numbers.beside_nm, numbers.off_deg, numbers.below_ft),
        (10.0, 90.0, 250.0)
    );
}

#[test]
fn a_table_with_other_numbers_is_refused() {
    let without = |name: &str| {
        let lines = TABLE.lines().filter(|line| !line.contains(name));
        lines
            .map(|line| line.to_string() + "\n")
            .collect::<String>()
    };
    let refused = |text: &str| Numbers::read(text).unwrap_err();
    let line_of = |name: &str| {
        let place = TABLE.lines().position(|line| line.contains(name));
        place.unwrap().wrapping_add(1)
    };
    let usual = line_of("\tusual angle\t");
    assert_eq!(
        refused(&without("\tstep of the rate\t")),
        VerticalNumbersError::OtherCount
    );
    let twice = TABLE.to_string() + "VNV-104\tstep of the rate\t100\tft/min\n";
    assert_eq!(refused(&twice), VerticalNumbersError::OtherCount);
    let line = usual;
    assert_eq!(
        refused(&without("\tusual angle\t")),
        VerticalNumbersError::OtherNumber { line }
    );
    assert_eq!(
        refused(&TABLE.replace("2.5\tdeg", "2.5\tft")),
        VerticalNumbersError::OtherNumber { line }
    );
    for value in ["0", "-2.5", "inf", "NaN", "steep"] {
        let text = TABLE.replace("2.5\tdeg", &(value.to_string() + "\tdeg"));
        assert_eq!(
            refused(&text),
            VerticalNumbersError::NoNumber { line },
            "{value}"
        );
    }
    assert_eq!(
        refused(""),
        VerticalNumbersError::Table(TableError::NoColumns)
    );
}
