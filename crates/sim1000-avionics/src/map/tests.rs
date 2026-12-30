// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::string::ToString;
use std::vec::Vec;

use super::range::Figure;
use super::*;
use crate::softkeys::{Display, Kind, keys};

/// Every range, from the smallest one outwards.
pub(crate) fn all_ranges() -> Vec<MapRange> {
    let farther = |range: &MapRange| Some(range.turned(1)).filter(|next| next != range);
    std::iter::successors(Some(MapRange::SMALLEST), farther).collect()
}

/// [2: MAP-012]
#[test]
fn there_are_twenty_eight_ranges_from_250_feet_to_1000_miles() {
    let all = all_ranges();
    assert_eq!(all.len(), 28);
    let [first, .., last] = all[..] else { panic!() };
    assert_eq!((first.figure(), first.unit()), (250.0, RangeUnit::Feet));
    assert!((first.metres() - 76.2).abs() < 1e-9);
    assert_eq!(last, MapRange::LARGEST);
    let miles = (1_000.0, RangeUnit::NauticalMiles);
    assert_eq!((last.figure(), last.unit()), miles);
    assert!((last.metres() - 1_852_000.0).abs() < 1e-6);
    let grows = |two: &[MapRange]| two[0].metres() < two[1].metres() && two[0] < two[1];
    assert!(all.windows(2).all(grows));
}

/// What a host has written down is read again by its figure, and what is no range is refused.
#[test]
fn a_range_is_kept_by_its_figure() {
    for range in all_ranges() {
        let figure = Figure::from(range);
        assert_eq!(MapRange::try_from(figure).unwrap(), range);
    }
    assert!(MapRange::try_from(range::miles(300)).is_err());
}

/// The levels stand in the order of the softkeys.
#[test]
fn the_words_for_the_detail_are_those_of_the_softkeys() {
    let mut detail = Detail::All;
    let mut words = Vec::new();
    for _ in 0..4 {
        words.push(detail.label().to_string());
        assert!(detail.option().contains(detail.label()));
        detail = detail.next();
    }
    assert_eq!(detail, Detail::All);
    let words = words.join("/");
    let named = keys().unwrap().map(Result::unwrap);
    let named: Vec<_> = named.filter(|key| key.label == DETAIL_KEY).collect();
    for display in Display::ALL {
        assert!(named.iter().any(|key| key.display == Some(display)));
    }
    for key in named {
        assert_eq!(key.kind, Kind::Choice(&words));
    }
}
