// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use avionics_base::readings::Readings;
use avionics_base::time::Time;
use std::string::String;
use std::vec::Vec;

use super::*;
use crate::engine_strip::Counted;
use crate::flight_display::FlightDisplay;
use crate::softkeys::levels::Look;
use crate::unit::{Act, FlightUnit};

mod flight_id;
mod menu;
mod minimum;
mod timer;

const PRESS: Act = Act::Softkey(10);

/// What the display shows after the acts, one step after the other.
fn after(acts: &[Act]) -> FlightDisplay {
    let mut unit = FlightUnit::new(Time::START);
    // Before its first step a display shows nothing.
    for act in std::iter::once(None).chain(acts.iter().copied().map(Some)) {
        let mut counted = Counted::default();
        unit.step(Time::START, &Readings::NONE, &mut counted, act)
            .unwrap();
    }
    *unit.shown()
}

fn field(acts: &[Act]) -> Option<Field> {
    after(acts).references().map(|window| window.field)
}

/// The speeds in knots and whether each has its flag.
fn speeds(acts: &[Act]) -> Vec<(u16, bool)> {
    let shown = after(acts).settings.speeds;
    shown.iter().map(|one| (one.knots, one.is_on)).collect()
}

const FIRST: [(u16, bool); SPEEDS] = [(68, true), (55, true), (62, true), (74, true)];

/// [2: PFD-029] [2: SYS-210]
#[test]
fn the_softkey_opens_the_window_and_takes_it_away_as_the_clear_key_does() {
    assert_eq!(field(&[]), None);
    assert_eq!(field(&[PRESS]), Some(Field::Knots(0)));
    assert_eq!(field(&[PRESS, PRESS]), None);
    assert_eq!(field(&[PRESS, Act::Clear]), None);
    assert_eq!(field(&[Act::Clear]), None);
    // It begins anew each time, and what was set stays.
    let set = [PRESS, Act::SmallFms(1), Act::LargeFms(3), PRESS, PRESS];
    assert_eq!(field(&set), Some(Field::Knots(0)));
    assert_eq!(speeds(&set).first(), Some(&(69, true)));
}

/// [2: PFD-027 normal] [2: PFD-028 normal] [2: PFD-253]
#[test]
fn the_large_ring_and_the_enter_key_go_from_field_to_field() {
    let way = [
        Field::Knots(0),
        Field::Switch(0),
        Field::Knots(1),
        Field::Switch(1),
        Field::Knots(2),
        Field::Switch(2),
        Field::Knots(3),
        Field::Switch(3),
        Field::Minimum,
        Field::FlightId,
        Field::FlightId,
    ];
    for step in [Act::LargeFms(1), Act::Enter] {
        let mut acts = std::vec![PRESS];
        for to in way {
            assert_eq!(field(&acts), Some(to), "{step:?}");
            acts.push(step);
        }
    }
    assert_eq!(field(&[PRESS, Act::LargeFms(3)]), Some(Field::Switch(1)));
    let back = [PRESS, Act::LargeFms(3), Act::LargeFms(-2)];
    assert_eq!(field(&back), Some(Field::Switch(0)));
    // Before the speeds come the three fields of the timer.
    for (clicks, to) in [
        (-1, Field::Button),
        (-2, Field::Counts),
        (-3, Field::Time),
        (-9, Field::Time),
    ] {
        assert_eq!(field(&[PRESS, Act::LargeFms(clicks)]), Some(to));
    }
}

/// [2: PFD-027 normal] [2: PFD-027 limit] [2: PFD-253] [2: PFD-254]
#[test]
fn the_small_ring_changes_the_speed_by_one_knot() {
    assert_eq!(speeds(&[]), FIRST);
    // Without its window it changes nothing.
    assert_eq!(speeds(&[Act::SmallFms(5)]), FIRST);
    let second = |clicks: &[Act]| {
        let acts = [&[PRESS, Act::LargeFms(2)], clicks].concat();
        let set = speeds(&acts);
        assert_eq!([set[0], set[2], set[3]], [FIRST[0], FIRST[2], FIRST[3]]);
        set[1]
    };
    assert_eq!(second(&[Act::SmallFms(1)]), (56, true));
    assert_eq!(second(&[Act::SmallFms(-3)]), (52, true));
    assert_eq!(second(&[Act::SmallFms(-36)]), (20, true));
    assert_eq!(second(&[Act::SmallFms(107)]), (162, true));
    assert_eq!(second(&[Act::SmallFms(109)]), (163, true));
}

/// [2: PFD-028 normal]
#[test]
fn to_the_right_is_on_and_to_the_left_is_off() {
    let third = |clicks: &[i8]| {
        let mut acts = std::vec![PRESS, Act::LargeFms(5)];
        acts.extend(clicks.iter().map(|clicks| Act::SmallFms(*clicks)));
        let set = speeds(&acts);
        assert!(set[0].1 && set[1].1 && set[3].1);
        set[2]
    };
    assert_eq!(third(&[-1]), (62, false));
    assert_eq!(third(&[-3]), (62, false));
    assert_eq!(third(&[-1, 1]), (62, true));
    assert_eq!(third(&[1]), (62, true));
    assert_eq!(third(&[-1, 0]), (62, false));
    assert_eq!(third(&[0]), (62, true));
}

/// [2: PFD-253]
#[test]
fn of_the_two_windows_in_the_corner_one_is_open() {
    const ALERTS: Act = Act::Softkey(12);
    let open = |acts: &[Act]| {
        let shown = after(acts);
        (shown.references().is_some(), shown.alerts().is_some())
    };
    assert_eq!(open(&[ALERTS]), (false, true));
    assert_eq!(open(&[ALERTS, PRESS]), (true, false));
    assert_eq!(open(&[PRESS, ALERTS]), (false, true));
}

/// [2: SYS-210]
#[test]
fn the_softkey_can_be_pressed() {
    let key = after(&[]).softkeys[9].unwrap();
    assert_eq!((key.label, key.look), (KEY, Look::Plain));
}
