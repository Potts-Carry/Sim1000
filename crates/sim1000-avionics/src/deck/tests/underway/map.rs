// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The range, the direction at the top and the level of detail of the maps.

mod auto_zoom;
mod extensions;
mod lent;
mod marks;
mod on_flight;
mod orientation;
mod pointer;
pub(super) mod route;
mod settings;
mod vectors;

use super::altitude_without_pfd::{hand, step};
use super::*;
use crate::map::tests::all_ranges;
use crate::map::{Detail, Map, MapRange, MapSetup, NorthUpAbove, Orientation, RangeUnit};
use crate::softkeys::levels::Softkey;

/// Magnetic north lies ten degrees to the west.
const WEST: Option<f64> = Some(-10.0);
/// The softkeys that lead to the detail on the flight display, and its own.
const TO_DETAIL: [Act; 2] = [Act::Softkey(2), Act::Softkey(2)];
/// Those that open the inset map there, and lead back.
const TO_INSET: [Act; 5] = [
    Act::Softkey(2),
    Act::Softkey(1),
    Act::Softkey(2),
    Act::Softkey(11),
    Act::Softkey(11),
];

/// A flight with this plan and a map on both displays.
fn with_both(changes: &[Change<'_>]) -> Flight {
    let mut flight = Flight::new(changes);
    flight.work_on(Display::Flight, &TO_INSET);
    flight
}

/// The map of what the display shows now.
pub(super) fn map(flight: &Flight, on: Display) -> Option<Map> {
    match flight.deck.screen(on).unwrap() {
        Screen::Flight(running) => running.unit.shown().over_ground.map,
        Screen::Start(_) => panic!("the page of the start is open"),
        Screen::Pages(running) => running.unit.shown().map,
    }
}

fn range(flight: &Flight, on: Display) -> MapRange {
    map(flight, on).unwrap().range
}

fn detail(flight: &Flight, on: Display) -> Detail {
    map(flight, on).unwrap().detail
}

fn other(on: Display) -> Display {
    match on {
        Display::Flight => Display::MultiFunction,
        Display::MultiFunction => Display::Flight,
    }
}

/// The key for the detail, and which word stands beside it.
fn detail_key(flight: &Flight, on: Display) -> Option<Softkey> {
    let row = match flight.deck.screen(on).unwrap() {
        Screen::Flight(running) => running.unit.shown().softkeys,
        Screen::Start(_) => panic!("the page of the start is open"),
        Screen::Pages(running) => running.unit.shown().softkeys,
    };
    row.into_iter().flatten().find(|key| key.label == "Detail")
}

/// Clockwise goes farther out, one range with each click, and the knob stops at both ends.
///
/// [2: MAP-260] [2: SYS-025] [2: MAP-014]
#[test]
fn the_knob_goes_through_the_ranges_of_its_own_display() {
    use RangeUnit::{Feet, NauticalMiles};
    for on in Display::ALL {
        let mut flight = with_both(&[]);
        assert_eq!(range(&flight, on), MapRange::FIRST);
        flight.work_on(on, &[Act::Range(-128)]);
        let mut seen = std::vec![range(&flight, on)];
        for _ in 1..28 {
            flight.work_on(on, &[Act::Range(1)]);
            seen.push(range(&flight, on));
        }
        assert_eq!(seen, all_ranges());
        let written = seen.iter().map(|range| (range.figure(), range.unit()));
        let feet = [250.0, 400.0, 500.0, 750.0, 1_000.0, 1_500.0, 2_500.0];
        let near = [0.5, 0.75, 1.0, 1.5, 2.5, 4.0, 5.0, 7.5, 10.0, 15.0, 25.0];
        let far = [40.0, 50.0, 75.0, 100.0, 150.0, 250.0, 400.0, 500.0, 750.0];
        let miles = near.into_iter().chain(far).chain([1_000.0]);
        let miles = miles.map(|figure| (figure, NauticalMiles));
        let wanted = feet.map(|figure| (figure, Feet)).into_iter().chain(miles);
        assert!(written.eq(wanted));
        flight.work_on(on, &[Act::Range(1)]);
        assert_eq!(range(&flight, on), MapRange::LARGEST);
        flight.work_on(on, &[Act::Range(-1), Act::Range(-1)]);
        assert_eq!(range(&flight, on).figure(), 500.0);
        assert_eq!(range(&flight, other(on)), MapRange::FIRST);
    }
}

/// [2: MAP-263]
#[test]
fn the_knob_does_nothing_on_a_page_without_a_map() {
    let on = Display::MultiFunction;
    let mut flight = Flight::new(&[]);
    // The window of the pages opens with the first click.
    flight.work_on(on, &[Act::LargeFms(1), Act::LargeFms(2)]);
    assert_eq!(flight.right().page, "Trip Planning");
    flight.work_on(on, &[Act::SmallFms(1)]);
    assert_eq!((flight.right().page, map(&flight, on)), ("Utility", None));
    flight.work_on(on, &[Act::Range(3)]);
    flight.work_on(on, &[Act::LargeFms(-3)]);
    assert_eq!(range(&flight, on), MapRange::FIRST);
}

/// The page has these keys, and no other one.
///
/// [2: MAP-081]
#[test]
fn the_page_with_the_map_has_these_softkeys() {
    let mut flight = eastward();
    let keys = |flight: &Flight| {
        let row = flight.right().softkeys;
        let keys = (1..)
            .zip(row)
            .filter_map(|(place, key)| Some((place, key?)));
        let keys = keys.filter(|(_, key)| !key.label.is_empty());
        keys.map(|(place, key)| (place, key.label, key.choice))
            .collect::<Vec<_>>()
    };
    let wanted = |detail| {
        [
            (1, "Engine", None),
            (3, "Map Opt", None),
            (10, "Detail", Some(detail)),
            (11, "Charts", None),
            (12, "Checklist", None),
        ]
    };
    assert_eq!(keys(&flight), wanted("All"));
    flight.work_on(Display::MultiFunction, &[Act::Softkey(10)]);
    assert_eq!(keys(&flight), wanted("3"));
}

/// Each press takes away one more level, and after the last one everything is there again. The level stands
/// beside the label of the key.
///
/// [2: MAP-202]
#[test]
fn the_key_for_the_detail_steps_the_map_of_its_own_display() {
    use Detail::{All, One, Three, Two};
    for on in Display::ALL {
        let mut flight = with_both(&[]);
        let key = match on {
            Display::Flight => {
                flight.work_on(on, &TO_DETAIL[..1]);
                TO_DETAIL[1]
            }
            Display::MultiFunction => Act::Softkey(10),
        };
        flight.step();
        for (level, word) in [
            (All, "All"),
            (Three, "3"),
            (Two, "2"),
            (One, "1"),
            (All, "All"),
        ] {
            assert_eq!(detail(&flight, on), level);
            assert_eq!(detail_key(&flight, on).unwrap().choice, Some(word));
            assert_eq!(detail(&flight, other(on)), All);
            flight.work_on(on, &[key]);
        }
    }
}

/// The options of the menu, and which of them is highlighted.
fn menu(flight: &Flight) -> Option<&'static str> {
    flight.right().menu.unwrap().chosen()
}

/// The option tells the level, whether the menu was opened after the key or before it.
///
/// [2: MAP-195, MAP-201]
#[test]
fn the_menu_goes_on_to_the_next_level_and_closes() {
    let on = Display::MultiFunction;
    let mut flight = Flight::new(&[]);
    for (now, then) in [
        ("Declutter (Current Detail All)", "3"),
        ("Declutter (Current Detail 3)", "2"),
        ("Declutter (Current Detail 2)", "1"),
        ("Declutter (Current Detail 1)", "All"),
    ] {
        flight.work_on(on, &[Act::Menu, Act::SmallFms(1)]);
        assert_eq!(menu(&flight), Some(now));
        flight.work_on(on, &[Act::Enter]);
        assert_eq!(flight.right().menu, None);
        assert_eq!(detail_key(&flight, on).unwrap().choice, Some(then));
        assert_eq!(flight.right().page, "Navigation Map");
    }
    flight.work_on(on, &[Act::Menu, Act::SmallFms(1), Act::Softkey(10)]);
    assert_eq!(menu(&flight), Some("Declutter (Current Detail 3)"));
    flight.work_on(on, &[Act::Enter]);
    assert_eq!(detail(&flight, on), Detail::Two);
}

/// Flies to the north-east with the nose further to the right.
fn eastward() -> Flight {
    let mut flight = with_both(&[&two_points]);
    flight.says = Says {
        track_deg: Some(45.0),
        nose_deg: Some(70.0),
        east_deg: WEST,
        ..FLIES
    };
    flight.step();
    flight
}

fn turned_to(flight: &mut Flight, orientation: Orientation) {
    let mut setup = *flight.deck.setup();
    setup.map.orientation = orientation;
    flight.deck.take_setup(setup);
    flight.step();
}

/// What is said of the direction at the top, and it, on both displays.
fn up(flight: &Flight) -> (&'static str, f64) {
    let maps = Display::ALL.map(|on| map(flight, on).unwrap());
    let [left, right] = maps.map(|map| (map.orientation.label(), map.up_deg.round()));
    assert_eq!(left, right);
    left
}

/// Everything on the map goes by true north, and the nose is told from the magnetic one.
///
/// [2: MAP-009]
#[test]
fn the_crew_sets_which_way_is_up_for_both_displays() {
    let mut flight = eastward();
    assert_eq!(up(&flight), ("NORTH UP", 0.0));
    turned_to(&mut flight, Orientation::Track);
    assert_eq!(up(&flight), ("TRK UP", 45.0));
    turned_to(&mut flight, Orientation::Heading);
    assert_eq!(up(&flight), ("HDG UP", 60.0));
    flight.says.nose_deg = Some(5.0);
    flight.step();
    assert_eq!(up(&flight), ("HDG UP", 355.0));
}

/// Takes something from what the units say.
type Lose = fn(&mut Says);

/// The direction of before is not kept, and the label says what is there.
///
/// [2: MAP-261 invalid]
#[test]
fn north_is_up_while_the_direction_that_is_set_is_not_known() {
    let north = ("NORTH UP", 0.0);
    let lost: [(Orientation, Lose); 3] = [
        (Orientation::Track, |says| says.track_deg = None),
        (Orientation::Heading, |says| says.nose_deg = None),
        (Orientation::Heading, |says| says.east_deg = None),
    ];
    for (orientation, lose) in lost {
        let mut flight = eastward();
        turned_to(&mut flight, orientation);
        assert_ne!(up(&flight), north);
        let before = flight.says;
        lose(&mut flight.says);
        flight.step();
        assert_eq!(up(&flight), north);
        flight.says = before;
        flight.step();
        assert_ne!(up(&flight), north);
    }
}

/// [2: MAP-072 normal] [2: MAP-072 limit]
#[test]
fn north_is_up_from_the_range_on_that_is_set() {
    let mut flight = eastward();
    turned_to(&mut flight, Orientation::Track);
    let above = |flight: &mut Flight, is_on, range| {
        let mut setup = *flight.deck.setup();
        setup.map.north_up_above = NorthUpAbove { is_on, range };
        flight.deck.take_setup(setup);
        flight.step();
    };
    let on = Display::MultiFunction;
    let says = |flight: &Flight, on| map(flight, on).unwrap().orientation.label();
    above(&mut flight, true, MapRange::FIRST);
    // The range itself is among them. Each display goes by its own range.
    assert_eq!(says(&flight, on), "NORTH UP");
    flight.work_on(on, &[Act::Range(-1)]);
    assert_eq!(says(&flight, on), "TRK UP");
    assert_eq!(says(&flight, Display::Flight), "NORTH UP");
    flight.work_on(on, &[Act::Range(2)]);
    assert_eq!(says(&flight, on), "NORTH UP");
    above(&mut flight, false, MapRange::FIRST);
    assert_eq!(says(&flight, on), "TRK UP");
}

/// In reversion both screens have the map of the flight display, and the page has its own again after it.
///
/// [2: MAP-263]
#[test]
fn in_reversion_either_knob_turns_the_map_of_the_flight_display() {
    let (left, right) = (Display::Flight, Display::MultiFunction);
    let mut flight = with_both(&[]);
    flight.work_on(right, &[Act::Range(1)]);
    let page = range(&flight, right);
    flight.work_on(left, &[Act::Range(-2)]);
    flight.work_on(left, &[Act::DisplayBackup]);
    let before = range(&flight, left);
    assert_eq!(range(&flight, right), before);
    flight.work_on(right, &[Act::Range(-1)]);
    assert!(range(&flight, right) < before);
    assert_eq!(range(&flight, left), range(&flight, right));
    flight.work_on(left, &[Act::DisplayBackup]);
    // The mode goes on for some seconds after the button.
    let is_on = |flight: &Flight| matches!(flight.deck.screen(right), Some(Screen::Flight(_)));
    for _ in 0..1_000 {
        if !is_on(&flight) {
            break;
        }
        flight.step();
    }
    assert!(!is_on(&flight));
    assert_eq!(range(&flight, right), page);
}

/// [2: MAP-262]
#[test]
fn the_choice_for_the_maps_lasts_as_long_as_one_display_has_power() {
    let (left, right) = (Display::Flight, Display::MultiFunction);
    let mut flight = eastward();
    turned_to(&mut flight, Orientation::Track);
    let both = [24.0, 24.0];
    let hands = [
        hand(left, Act::Range(-1)),
        hand(right, Act::Range(1)),
        hand(right, Act::Softkey(10)),
        hand(left, TO_DETAIL[0]),
        hand(left, TO_DETAIL[1]),
    ];
    step(&mut flight, None, both, &hands);
    let chosen = Display::ALL.map(|on| map(&flight, on).unwrap());
    for on in chosen {
        assert_eq!(on.detail, Detail::Three);
    }
    for power in [[24.0, 0.0], [0.0, 24.0], both] {
        step(&mut flight, None, power, &[]);
    }
    flight.goes_on();
    assert_eq!(Display::ALL.map(|on| map(&flight, on).unwrap()), chosen);
    step(&mut flight, None, [0.0, 0.0], &[]);
    step(&mut flight, None, both, &[]);
    flight.goes_on();
    flight.work_on(left, &TO_INSET);
    for on in Display::ALL {
        let map = map(&flight, on).unwrap();
        assert_eq!((map.range, map.detail), (MapRange::FIRST, Detail::All));
        assert_eq!(map.orientation, Orientation::Track);
    }
}
