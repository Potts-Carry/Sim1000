// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::string::ToString;
use std::vec::Vec;

use super::range::Figure;
use super::*;
use crate::leg_name::LegName;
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

/// The longest ranges of the symbols are those of the tables.
///
/// [2: MAP-126, MAP-140, MAP-141, MAP-142, MAP-147, MAP-148, MAP-149, MAP-151, MAP-185, MAP-186]
#[test]
fn each_symbol_has_the_ranges_of_the_tables() {
    let symbols = Symbols::default();
    for (kind, first, most) in [
        (SymbolKind::LargeAirport, 100.0, 1_000.0),
        (SymbolKind::MediumAirport, 50.0, 400.0),
        (SymbolKind::SmallAirport, 25.0, 150.0),
        (SymbolKind::Intersection, 25.0, 40.0),
        (SymbolKind::Beacon, 25.0, 50.0),
        (SymbolKind::Station, 50.0, 250.0),
        (SymbolKind::VisualPoint, 25.0, 40.0),
        (SymbolKind::UserWaypoint, 25.0, 1_000.0),
        (SymbolKind::LowAirway, 50.0, 100.0),
        (SymbolKind::HighAirway, 50.0, 100.0),
    ] {
        let figures = [symbols.of(kind).longest, kind.most()].map(MapRange::figure);
        assert_eq!(figures, [first, most], "{kind:?}");
    }
}

/// A name that is too long is left out as a whole.
#[test]
fn a_name_has_seven_letters_at_most() {
    for (name, short) in [
        ("", ""),
        ("OTTER", "OTTER"),
        ("SEVENTH", "SEVENTH"),
        ("TOO LONG", ""),
    ] {
        assert_eq!(ShortName::of(name).as_str(), short);
    }
}

/// What the softkey says of the airways is what the table of the softkeys has for it.
#[test]
fn the_words_for_the_airways_are_those_of_the_softkey() {
    let mut symbols = Symbols::default();
    let words = [(); 4].map(|()| {
        let word = symbols.airways();
        symbols.turn_airways();
        word
    });
    let its = keys()
        .unwrap()
        .map(Result::unwrap)
        .find(|key| key.label == AIRWAYS_KEY);
    assert_eq!(its.unwrap().kind, Kind::Choice(&words.join("/")));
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

/// The middle of a way lies on it, also where that leads over the date line.
#[test]
fn the_middle_of_a_way_is_on_its_side_of_the_earth() {
    for (from, to, middle) in [
        ([10.0, 170.0], [20.0, -170.0], [15.0, 180.0]),
        ([10.0, -178.0], [20.0, 170.0], [15.0, 176.0]),
        ([10.0, 178.0], [20.0, -170.0], [15.0, -176.0]),
        ([-1.0, 1.0], [1.0, 5.0], [0.0, 3.0]),
    ] {
        let point = |[north, east]: [f64; 2]| RoutePoint {
            at: Spot::of(LatLon::new(north, east)),
            name: LegName::default(),
            sign: None,
            is_overflown: false,
            is_active: false,
            constraint: None,
        };
        let is = Route::of([], [from, to].map(point)).middle().unwrap();
        let [north, east] = middle;
        assert!((is.lat_deg - north).abs() < 1e-6, "{is:?}");
        assert!((is.lon_deg.abs() - f64::abs(east)).abs() < 1e-6, "{is:?}");
        assert!((-180.0..=180.0).contains(&is.lon_deg), "{is:?}");
        let is_same_side = is.lon_deg * east > 0.0 || east.abs() > 179.0;
        assert!(is_same_side, "{is:?}");
    }
    assert_eq!(Route::of([], []).middle(), None);
}
