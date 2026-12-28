// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The menu of the window.

use super::*;

/// What is highlighted in the menu after the acts, if it is open.
fn chosen(acts: &[Act]) -> Option<&'static str> {
    after(acts).references()?.menu?.chosen()
}

/// The knobs of the speeds and their switches, with the first speed at 70 and the second one off.
const CHANGED: [Act; 5] = [
    PRESS,
    Act::SmallFms(2),
    Act::LargeFms(3),
    Act::SmallFms(-1),
    Act::Menu,
];

fn then(acts: &[Act]) -> Vec<(u16, bool)> {
    speeds(&[&CHANGED, acts].concat())
}

/// [2: PFD-030 normal]
#[test]
fn the_menu_switches_all_flags_or_restores_everything() {
    assert_eq!(then(&[]), [(70, true), (55, false), (62, true), (74, true)]);
    let on = [(70, true), (55, true), (62, true), (74, true)];
    let off = [(70, false), (55, false), (62, false), (74, false)];
    assert_eq!(then(&[Act::Enter]), on);
    // Either ring goes through the menu.
    for ring in [Act::SmallFms, Act::LargeFms] {
        assert_eq!(then(&[ring(1), Act::Enter]), off);
        assert_eq!(then(&[ring(2), Act::Enter]), FIRST);
        assert_eq!(then(&[ring(9), ring(-1), Act::Enter]), off);
    }
}

/// [2: PFD-030 normal] [2: PFD-258]
#[test]
fn it_closes_with_a_choice_or_without_and_the_window_stays() {
    assert_eq!(chosen(&CHANGED), Some("All References On"));
    let menu_again = [PRESS, Act::Menu, Act::SmallFms(1), Act::Menu];
    assert_eq!(chosen(&menu_again), Some("All References Off"));
    for back in [Act::Enter, Act::Clear, Act::PushFms] {
        let acts = [&CHANGED[..], &[back]].concat();
        assert_eq!(chosen(&acts), None);
        assert_eq!(field(&acts), Some(Field::Switch(1)), "{back:?}");
    }
    let changed = [(70, true), (55, false), (62, true), (74, true)];
    assert_eq!(then(&[Act::Clear]), changed);
    assert_eq!(then(&[Act::PushFms]), changed);
    // The softkey takes the window away with its menu, and it comes back without.
    let twice = [PRESS, Act::Menu, PRESS, PRESS];
    assert_eq!(
        (field(&twice), chosen(&twice)),
        (Some(Field::Knots(0)), None)
    );
}

/// [2: PFD-258]
#[test]
fn without_the_window_there_is_no_menu_and_an_entry_is_lost_with_it() {
    assert_eq!(field(&[Act::Menu]), None);
    assert_eq!(chosen(&[Act::Menu, PRESS]), None);
    // Nor does one that is not seen do anything.
    let unseen = [Act::Menu, Act::SmallFms(1), Act::Enter];
    assert_eq!(speeds(&unseen), FIRST);
    let entering = [PRESS, Act::LargeFms(-9), Act::SmallFms(1)];
    let window = |acts: &[Act]| {
        after(&[&entering, acts].concat())
            .references()
            .copied()
            .unwrap()
    };
    assert!(window(&[]).entry.is_some());
    let back = window(&[Act::Menu, Act::Clear]);
    assert_eq!((back.field, back.entry), (Field::Time, None));
}
