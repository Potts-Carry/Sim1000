// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Maps that choose their ranges by themselves.

use super::settings::{go_to, written_at};
use super::*;
use crate::map::{AutoZoomSetup, ZoomedDisplays};

const ON: Display = Display::MultiFunction;

/// To a waypoint 60 nm to the north, and from there on.
fn far(plan: &mut Plan<LEGS>, numbers: &mut Numbers) -> Result<(), PlanRefusal> {
    plan.set_origin(airport("AAAA", 0.0), numbers)?;
    plan.add(fix("ONE", 1.0), numbers)?;
    plan.add(fix("TWO", 1.5), numbers)
}

/// So many nautical miles before the first waypoint, with maps on both displays that choose their ranges with no limits
/// of time.
pub(super) fn flight(nm: f64) -> Flight {
    let mut flight = with_both(&[&far]);
    flight.activate(1);
    flight.deck.counted.setup.map.auto_zoom = AutoZoomSetup {
        is_on: true,
        most_min: 0,
        least_min: 0,
        ..AutoZoomSetup::default()
    };
    before(&mut flight, nm);
    flight
}

/// Puts the aircraft so far before the first waypoint.
pub(super) fn before(flight: &mut Flight, nm: f64) {
    flight.at = Some(LatLon::new(1.0, 0.0).moved(180.0, nm));
    flight.step();
}

/// The ranges of both maps in nautical miles, the flight display first. In brackets: the crew has set it.
fn ranges(flight: &Flight) -> [(f64, bool); 2] {
    Display::ALL.map(|on| {
        let map = map(flight, on).unwrap();
        assert_eq!(map.range.unit(), RangeUnit::NauticalMiles);
        (map.range.figure(), map.is_auto)
    })
}

/// It is switched on, the displays are chosen, and the times are entered figure by figure, one field after the other.
///
/// [2: MAP-093, MAP-098] [2: MAP-095, MAP-096, MAP-097 limit]
#[test]
fn it_is_set_in_the_window() {
    let mut flight = with_both(&[]);
    let now = |flight: &Flight| flight.deck.setup().map.auto_zoom;
    let first = AutoZoomSetup {
        is_on: false,
        displays: ZoomedDisplays::All,
        most_min: 30,
        least_min: 5,
        time_out_min: 0,
    };
    assert_eq!(now(&flight), first);
    flight.work_on(ON, &[Act::Menu, Act::Enter]);
    go_to(&mut flight, "Auto Zoom");
    let at = |flight: &Flight| written_at(flight).unwrap();
    let is_at = |flight: &Flight, name: &'static str, what: &str| {
        assert_eq!(at(flight), (name, what.to_owned()));
    };
    is_at(&flight, "Auto Zoom", "Off");
    flight.work_on(ON, &[Act::SmallFms(1), Act::Enter]);
    is_at(&flight, "Auto Zoom", "All");
    flight.work_on(ON, &[Act::SmallFms(-1)]);
    is_at(&flight, "Auto Zoom", "PFD");
    flight.work_on(ON, &[Act::SmallFms(-1), Act::Enter]);
    is_at(&flight, "Max Look FWD", "30min");
    // The small knob chooses a figure and goes round, the large one goes to the next.
    flight.work_on(ON, &[Act::SmallFms(-1)]);
    is_at(&flight, "Max Look FWD", "[9]30min");
    flight.work_on(ON, &[Act::LargeFms(1), Act::SmallFms(6)]);
    is_at(&flight, "Max Look FWD", "9[9]0min");
    flight.work_on(ON, &[Act::LargeFms(1), Act::SmallFms(-1), Act::Enter]);
    is_at(&flight, "Min Look FWD", "5min");
    flight.work_on(ON, &[Act::SmallFms(-1), Act::LargeFms(3), Act::SmallFms(4)]);
    is_at(&flight, "Min Look FWD", "9[9]min");
    flight.work_on(ON, &[Act::Enter]);
    is_at(&flight, "Time Out", "0min");
    let nines = [Act::SmallFms(-1), Act::LargeFms(1), Act::SmallFms(-1)];
    flight.work_on(ON, &nines);
    let but_the_last = AutoZoomSetup {
        is_on: true,
        displays: ZoomedDisplays::MultiFunction,
        most_min: 999,
        least_min: 99,
        time_out_min: 0,
    };
    assert_eq!(now(&flight), but_the_last);
    flight.work_on(ON, &[Act::Enter]);
    is_at(&flight, "Track Vector", "Off");
    let all = AutoZoomSetup {
        time_out_min: 99,
        ..but_the_last
    };
    assert_eq!(now(&flight), all);
    // What is not confirmed is lost.
    flight.work_on(ON, &[Act::LargeFms(-1), Act::SmallFms(1)]);
    is_at(&flight, "Time Out", "[0]9min");
    flight.work_on(ON, &[Act::Clear]);
    is_at(&flight, "Time Out", "99min");
    assert_eq!(now(&flight), all);
}

/// The waypoint is on the ring or within it, on the smallest range for which that is so.
///
/// [2: MAP-087] [2: MAP-300]
#[test]
fn the_active_waypoint_is_within_the_ring() {
    for (nm, range) in [(59.0, 75.0), (39.9, 40.0), (15.1, 25.0), (14.9, 15.0)] {
        assert_eq!(ranges(&flight(nm)), [(range, true); 2], "{nm}");
    }
    // It never goes below 1.5 nm.
    for nm in [1.6, 1.4, 0.3] {
        let range = if nm > 1.5 { 2.5 } else { 1.5 };
        assert_eq!(ranges(&flight(nm)), [(range, true); 2], "{nm}");
    }
}

/// On the way to it the range becomes shorter when there is a little room to spare, and does not go to and fro.
///
/// [2: MAP-300]
#[test]
fn the_range_does_not_waver() {
    let mut flight = flight(15.1);
    for (nm, range) in [
        (14.9, 25.0),
        (14.5, 25.0),
        (14.2, 15.0),
        (14.9, 15.0),
        (15.1, 25.0),
    ] {
        before(&mut flight, nm);
        assert_eq!(ranges(&flight), [(range, true); 2], "{nm}");
    }
}

/// The map reaches at least and at most as far as the aircraft comes in the times that are set. Where nothing is set the
/// ends are 1.5 and 1000 nm.
///
/// [2: MAP-094] [2: MAP-095, MAP-096]
#[test]
fn the_speed_limits_the_ranges() {
    // At 120 knots.
    for (nm, most_min, least_min, range) in [
        (59.0, 30, 0, 50.0),
        (59.0, 10, 0, 15.0),
        (59.0, 999, 0, 75.0),
        (10.1, 0, 30, 75.0),
        (10.1, 0, 5, 15.0),
        (0.3, 0, 5, 10.0),
        (0.3, 0, 0, 1.5),
        // Both cannot be.
        (59.0, 5, 30, 75.0),
    ] {
        let mut flight = flight(nm);
        let setup = &mut flight.deck.counted.setup.map.auto_zoom;
        (setup.most_min, setup.least_min) = (most_min, least_min);
        // It begins anew.
        (setup.is_on, flight.says.ground_kt) = (false, Some(120.0));
        flight.step();
        flight.deck.counted.setup.map.auto_zoom.is_on = true;
        flight.step();
        let wanted = [(range, true); 2];
        assert_eq!(ranges(&flight), wanted, "{nm} {most_min} {least_min}");
    }
    let mut flight = flight(0.0);
    flight.at = Some(LatLon::new(-20.0, 0.0));
    flight.step();
    assert_eq!(ranges(&flight), [(1_000.0, true); 2]);
}

/// Only the maps of the displays that are chosen do it.
///
/// [2: MAP-093]
#[test]
fn it_is_there_for_each_display_apart() {
    for (displays, [on_flight, on_pages]) in [
        (ZoomedDisplays::All, [true, true]),
        (ZoomedDisplays::Flight, [true, false]),
        (ZoomedDisplays::MultiFunction, [false, true]),
    ] {
        let mut flight = with_both(&[&far]);
        flight.activate(1);
        flight.deck.counted.setup.map.auto_zoom = AutoZoomSetup {
            is_on: true,
            displays,
            ..AutoZoomSetup::default()
        };
        before(&mut flight, 9.0);
        // Five minutes at 120 knots are 10 nm.
        let of = |is_auto| if is_auto { (10.0, true) } else { (25.0, false) };
        assert_eq!(ranges(&flight), [of(on_flight), of(on_pages)]);
        // When it is switched off the range stays as it is.
        flight.deck.counted.setup.map.auto_zoom.is_on = false;
        before(&mut flight, 50.0);
        let of = |is_auto| {
            if is_auto {
                (10.0, false)
            } else {
                (25.0, false)
            }
        };
        assert_eq!(ranges(&flight), [of(on_flight), of(on_pages)]);
    }
}

/// The knob goes on from the range that is there, and that of the other display stays. It holds until another waypoint is
/// active.
///
/// [2: MAP-300]
#[test]
fn the_range_of_the_crew_holds_until_the_next_waypoint() {
    for (place, on) in Display::ALL.into_iter().enumerate() {
        let mut flight = flight(9.0);
        flight.work_on(on, &[Act::Range(2)]);
        let mut wanted = [(10.0, true); 2];
        wanted[place] = (25.0, false);
        assert_eq!(ranges(&flight), wanted);
        // Longer than any time that can be set.
        flight.now = flight.now.after(Duration::from_secs(7_200));
        before(&mut flight, 8.0);
        assert_eq!(ranges(&flight), wanted);
        flight.activate(2);
        flight.step();
        assert_eq!(ranges(&flight), [(40.0, true); 2]);
    }
}

/// [2: MAP-097] [2: MAP-300]
#[test]
fn the_range_of_the_crew_holds_for_the_time_that_is_set() {
    let mut flight = flight(9.0);
    flight.deck.counted.setup.map.auto_zoom.time_out_min = 2;
    flight.work_on(ON, &[Act::Range(-3)]);
    let by_hand = |flight: &Flight| !map(flight, ON).unwrap().is_auto;
    let wait = |flight: &mut Flight, seconds| {
        flight.now = flight.now.after(Duration::from_secs(seconds));
        flight.step();
    };
    wait(&mut flight, 115);
    assert!(by_hand(&flight));
    // Another click begins the time anew.
    flight.work_on(ON, &[Act::Range(1)]);
    wait(&mut flight, 115);
    assert!(by_hand(&flight));
    wait(&mut flight, 6);
    assert_eq!(ranges(&flight), [(10.0, true); 2]);
}

/// The take-off ends it, and the landing does not.
///
/// [2: MAP-300]
#[test]
fn the_range_of_the_crew_holds_until_the_take_off() {
    let mut flight = flight(9.0);
    let by_hand = |flight: &Flight| !map(flight, ON).unwrap().is_auto;
    let go = |flight: &mut Flight, knots, on_ground| {
        (flight.says.ground_kt, flight.says.on_ground) = (Some(knots), Some(on_ground));
        let steps = if on_ground { 1_200 } else { 250 };
        (0..steps).for_each(|_| flight.step());
    };
    go(&mut flight, 5.0, true);
    flight.work_on(ON, &[Act::Range(1)]);
    go(&mut flight, 60.0, true);
    assert!(by_hand(&flight));
    go(&mut flight, 80.0, false);
    assert!(!by_hand(&flight));
    flight.work_on(ON, &[Act::Range(1)]);
    go(&mut flight, 5.0, true);
    assert!(by_hand(&flight));
    go(&mut flight, 80.0, false);
    assert!(!by_hand(&flight));
}

/// Without a place, a waypoint or the speed by which it goes the range stays as it was, and nothing says that the map has
/// chosen it.
///
/// [2: MAP-300 invalid]
#[test]
fn the_range_stays_while_nobody_knows_a_better_one() {
    type Lose = fn(&mut Flight);
    let lose: [(Lose, bool); 4] = [
        // While enroute dead reckoning holds a reckoned place and ground speed, auto zoom stays active.
        (|flight| flight.at = None, true),
        (|flight| flight.says.ground_kt = None, false),
        (
            |flight| {
                flight.says.ground_kt = None;
                let setup = &mut flight.deck.counted.setup.map.auto_zoom;
                (setup.most_min, setup.least_min) = (0, 0);
            },
            true,
        ),
        (|flight| flight.deck.counted.plan.clear(), false),
    ];
    for (place, (lose, is_auto)) in lose.into_iter().enumerate() {
        let mut flight = flight(9.0);
        let setup = &mut flight.deck.counted.setup.map.auto_zoom;
        (setup.most_min, setup.least_min) = (30, 5);
        flight.step();
        assert_eq!(ranges(&flight), [(10.0, true); 2]);
        lose(&mut flight);
        (0..50).for_each(|_| flight.step());
        assert_eq!(ranges(&flight), [(10.0, is_auto); 2], "{place}");
    }
}
