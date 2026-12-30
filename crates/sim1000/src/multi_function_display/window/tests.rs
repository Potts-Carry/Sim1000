// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;
use crate::seen::{Seen, Shape, lines, right, texts};

fn shown(group: Group, page: &'static str, listed: &[&'static str]) -> MultiFunctionDisplay {
    let mut names = PageNames::default();
    for (place, name) in names.iter_mut().zip(listed) {
        *place = Some(name);
    }
    MultiFunctionDisplay {
        group,
        page,
        window: Some(names),
        has_checklists: group == Group::Checklists,
        ..MultiFunctionDisplay::default()
    }
}

/// What the window shows. It is the uppermost.
fn told(shown: &MultiFunctionDisplay) -> Vec<Seen> {
    let scenes = right(shown);
    assert_eq!(scenes.len(), 7);
    scenes[6].clone()
}

const MAPS: [&str; 6] = ["Navigation Map", "B", "C", "D", "E", "F"];

/// [2: SYS-264, SYS-265]
#[test]
fn the_chosen_group_and_page_are_cyan_and_the_others_are_not() {
    let seen = told(&shown(Group::Auxiliary, "B", &MAPS));
    let words = |colour| {
        let all = texts(&seen, colour).into_iter();
        all.map(|(word, _)| word).collect::<Vec<_>>()
    };
    assert_eq!(words(CYAN), ["B", "Aux"]);
    let others = [
        "Navigation Map",
        "C",
        "D",
        "E",
        "F",
        "Map",
        "WPT",
        "FPL",
        "NRST",
    ];
    assert_eq!(words(IDLE), others);
}

/// Measured in the figure, which has six pages.
#[test]
fn the_window_stands_where_the_figure_has_it() {
    let seen = told(&shown(Group::Map, "Navigation Map", &MAPS));
    let [(_, page), (_, tab)] = &texts(&seen, CYAN)[..] else {
        panic!();
    };
    assert!((page[1] - 598.5).abs() < 0.1);
    assert!((tab[0] - 784.6).abs() < 0.1);
    let last = texts(&seen, IDLE).into_iter().find(|(name, _)| name == "F");
    assert!((last.unwrap().1[1] - 698.5).abs() < 0.1);
    let mut names = PageNames::default();
    for name in names.iter_mut().take(6) {
        *name = Some("A");
    }
    let whole = field(&names);
    assert!((whole.y - 580.0).abs() < 1.0 && (whole.y + whole.h - 737.5).abs() < 0.1);
}

#[test]
fn it_grows_upward_with_its_pages_and_has_room_for_all() {
    let heights = |count: usize| {
        let mut names = PageNames::default();
        for name in names.iter_mut().take(count) {
            *name = Some("A");
        }
        field(&names)
    };
    assert_eq!(heights(0), heights(1));
    let (few, all) = (heights(2), heights(PageNames::default().len()));
    assert!(all.y < few.y && all.y > 55.5);
    assert!((all.y + all.h - few.y - few.h).abs() < 0.1);
}

/// The sides of the open tab stand on both sides of its letters and of no others.
#[test]
fn the_open_tab_has_its_sides() {
    for group in Group::ALL {
        let seen = told(&shown(*group, "A", &["A"]));
        let sides = lines(&seen, EDGE, 1.0);
        let [left, right] = &sides[sides.len() - 2..] else {
            panic!("{sides:?}");
        };
        let mut all = seen.iter().filter_map(|one| match &one.shape {
            Shape::Text(word, at, ..) if (at[1] - TAB_Y).abs() < 0.1 => Some((word, at[0])),
            _ => None,
        });
        let inside = |x: &f32| left[1][0] <= *x && *x < right[0][0];
        let within: Vec<_> = all.by_ref().filter(|(_, x)| inside(x)).collect();
        let [(word, _)] = within[..] else {
            panic!("{within:?}");
        };
        assert_eq!(word, group.name());
    }
}

/// [2: ADD-257]
#[test]
fn the_tab_of_the_checklists_is_there_with_them_and_has_room() {
    let of_group = |group| told(&shown(group, "A", &["A"]));
    let name = Group::Checklists.name();
    let without = texts(&of_group(Group::Map), IDLE);
    assert!(without.iter().all(|(word, _)| word != name));

    let seen = of_group(Group::Checklists);
    assert!(texts(&seen, CYAN).iter().any(|(word, _)| word == name));
    assert_eq!(texts(&seen, IDLE).len(), 5);
    let sides = lines(&seen, EDGE, 1.0);
    let [foot, end] = sides[sides.len() - 1];
    assert!(foot[0] < end[0] - AT_LINE[1], "{foot:?} {end:?}");
}

#[test]
fn without_a_click_there_is_no_window() {
    assert_eq!(right(&MultiFunctionDisplay::default()).len(), 6);
}
