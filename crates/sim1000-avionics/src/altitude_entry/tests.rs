// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Tests of the entry of an altitude.

extern crate std;

use std::string::String;

use super::CountedFrom::{Field, Sea};
use super::CrossingAltitude::{Feet, Level};
use super::*;

/// What stands there, with the cursor before its letter.
fn written(entry: AltitudeEntry) -> String {
    let with_cursor = |figures: NumberEntry, is_here: bool| -> String {
        let letters = figures.letters().enumerate();
        letters
            .flat_map(|(place, letter)| {
                let cursor = (is_here && place == figures.place).then_some('|');
                cursor.into_iter().chain([letter])
            })
            .collect()
    };
    match entry {
        AltitudeEntry::Feet(figures) => with_cursor(figures, true),
        AltitudeEntry::Level {
            figures,
            is_on_letters,
        } => {
            let letters = if is_on_letters { "|FL" } else { "FL" };
            std::format!("{letters}{}", with_cursor(figures, !is_on_letters))
        }
        AltitudeEntry::From(ft, from) => std::format!("{ft} {from:?}"),
    }
}

/// Clicks of the large ring and of the small one.
enum Ring {
    Large(i8),
    Small(i8),
}
use Ring::{Large, Small};

fn turned(mut entry: AltitudeEntry, rings: &[Ring]) -> String {
    for ring in rings {
        match ring {
            Large(clicks) => entry.go(*clicks),
            Small(clicks) => entry.turn(*clicks),
        }
    }
    written(entry)
}

#[test]
fn it_begins_with_what_is_there() {
    for (altitude, want) in [
        (None, "|00000"),
        (Some(Feet(3_000.0)), "|03000"),
        (Some(Feet(12_499.6)), "|12500"),
        (Some(Feet(-40.0)), "|00000"),
        (Some(Feet(1e9)), "|99999"),
        (Some(Level(80)), "|FL080"),
    ] {
        assert_eq!(written(AltitudeEntry::of(altitude)), want);
    }
}

/// [2: VNV-025] [2: VNV-025 limit]
#[test]
fn before_nought_and_behind_nine_a_flight_level_begins() {
    let feet = AltitudeEntry::of(Some(Feet(3_456.0)));
    for (rings, want) in [
        (&[Small(1)][..], "|13456"),
        (&[Small(9)], "|93456"),
        (&[Small(-1)], "|FL000"),
        (&[Small(10)], "|FL000"),
        (&[Small(11)], "|03456"),
        (&[Small(-1), Small(1)], "|00000"),
        (&[Small(-1), Small(-1)], "|90000"),
        (&[Small(-1), Small(0)], "|FL000"),
        (&[Small(-1), Small(11)], "|FL000"),
        // Behind the first figure there are only figures.
        (&[Large(1), Small(-4)], "0|9456"),
        (&[Large(4), Small(4)], "0345|0"),
        (&[Large(9), Small(1)], "0345|7"),
        (&[Large(9), Large(-9), Small(1)], "|13456"),
        (&[Small(-1), Large(1), Small(1)], "FL|100"),
        (&[Small(-1), Large(2), Small(-2)], "FL0|80"),
        (&[Small(-1), Large(3), Small(5)], "FL00|5"),
        (&[Small(-1), Large(127), Small(5)], "FL00|5"),
        (&[Small(-1), Large(2), Large(-1), Small(3)], "FL|300"),
        (&[Small(-1), Large(2), Small(3), Large(-2)], "|FL030"),
        (&[Small(-1), Large(-1)], "|FL000"),
    ] {
        assert_eq!(turned(feet, rings), want);
    }
}

/// [2: VNV-013 normal]
/// [2: VNV-026 normal]
#[test]
fn it_is_taken_in_feet_above_the_sea_or_above_a_field_or_as_a_flight_level() {
    let feet = AltitudeEntry::of(Some(Feet(1_500.0)));
    let level = AltitudeEntry::of(Some(Level(180)));
    assert_eq!(feet.enter(None), Ok(Feet(1_500.0)));
    for field_ft in [None, Some(607)] {
        assert_eq!(level.enter(field_ft), Ok(Level(180)));
    }
    for (clicks, field_ft, want) in [(0, 607, 1_500.0), (1, 607, 2_107.0), (1, -210, 1_290.0)] {
        let mut asks = feet.enter(Some(field_ft)).unwrap_err();
        assert_eq!(asks, AltitudeEntry::From(1_500, Sea));
        asks.turn(clicks);
        assert_eq!(asks.enter(Some(field_ft)), Ok(Feet(want)));
    }
    let mut asks = AltitudeEntry::From(1_500, Sea);
    for (clicks, want) in [(1, Field), (0, Field), (3, Field), (-1, Sea), (0, Sea)] {
        asks.turn(clicks);
        asks.go(1);
        assert_eq!(asks, AltitudeEntry::From(1_500, want));
    }
}

/// [2: VNV-026 failure]
#[test]
fn feet_above_a_field_that_is_gone_do_not_become_feet_above_the_sea_unseen() {
    let asks = AltitudeEntry::From(1_500, Field);
    assert_eq!(asks.enter(None), Err(AltitudeEntry::From(1_500, Sea)));
    let above_the_sea = AltitudeEntry::From(1_500, Sea);
    assert_eq!(above_the_sea.enter(None), Ok(Feet(1_500.0)));
}
