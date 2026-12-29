// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim_glass::Rgba8;
use sim1000_avionics::flight_display::{FlightDisplay, Window};
use sim1000_avionics::menu::MenuOption;
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::plan_list::PlanList;
use sim1000_avionics::stored_plans::PlanName;

use super::*;
use crate::scroll_bar::COLOUR;
use crate::seen::{Seen, areas, instrument, right, texts};

/// The number of the window among the scenes of the flight display.
const SCENE: usize = 12;

const LABELS: [&str; 18] = [
    "A", "B", "C", "D1", "E", "F", "G", "VNV", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R",
];

/// So many options, of which those in `available` can be chosen.
fn menu(count: usize, available: &[usize], highlighted: usize) -> Menu {
    let options = LABELS.iter().take(count).enumerate();
    let options = options.map(|(line, label)| MenuOption {
        label,
        is_available: available.contains(&line),
    });
    Menu::new(options, Some(highlighted))
}

/// The menu on the flight display, over an empty plan, and on the other one.
fn both(menu: Menu) -> [Vec<Seen>; 2] {
    let plan = PlanList {
        name: PlanName {
            ends: [None, None],
            ..PlanName::default()
        },
        lines: [None; sim1000_avionics::flight_display::PLAN_LINES],
        procedures: [None; 3],
        above: 0,
        all: 0,
        active: None,
        on_name: None,
        cursor: None,
        window: None,
        menu: Some(menu),
    };
    let flight = FlightDisplay {
        window: Some(Window::Plan(plan)),
        ..FlightDisplay::default()
    };
    let multi_function = MultiFunctionDisplay {
        menu: Some(menu),
        ..MultiFunctionDisplay::default()
    };
    let mut scenes = right(&multi_function);
    [instrument(&flight, SCENE), scenes.pop().unwrap()]
}

/// The options that are to be seen, from the top.
fn shown(seen: &[Seen]) -> Vec<String> {
    let colours = [IDLE, BLACK, WHITE];
    let mut all: Vec<_> = colours.iter().flat_map(|one| texts(seen, *one)).collect();
    all.retain(|(word, _)| LABELS.contains(&word.as_str()));
    all.sort_by(|(_, a), (_, b)| a[1].total_cmp(&b[1]));
    all.into_iter().map(|(word, _)| word).collect()
}

/// The left, upper, right and lower end of the only area of this colour that has four corners.
fn only(seen: &[Seen], colour: Rgba8, wide: f32) -> Option<[f32; 4]> {
    let ends = |corners: &Vec<[f32; 2]>| {
        let of = |axis: usize| {
            let all = corners.iter().map(move |corner| corner[axis]);
            [
                all.clone().fold(f32::MAX, f32::min),
                all.fold(f32::MIN, f32::max),
            ]
        };
        let ([left, right], [top, foot]) = (of(0), of(1));
        [left, top, right, foot]
    };
    let all = areas(seen, colour);
    let mut all = all.iter().filter(|corners| corners.len() == 4).map(ends);
    let found = all.find(|[left, _, right, _]| right - left >= wide);
    assert!(!all.any(|[left, _, right, _]| right - left >= wide));
    found
}

/// [2: SYS-261] [2: FPL-154 normal]
#[test]
fn a_long_menu_shows_the_highlighted_option_and_a_scroll_bar() {
    let available = [0, 10, 12];
    for (highlighted, first) in [(0, [0, 0]), (10, [8, 0]), (12, [12, 3])] {
        let seen = both(menu(18, &available, highlighted));
        for ((seen, first), lines) in seen.iter().zip(first).zip([3, 15]) {
            assert_eq!(shown(seen), LABELS[first..first + lines]);
            let [(chosen, at)] = &texts(seen, BLACK)[..] else {
                panic!();
            };
            assert_eq!(chosen, LABELS[highlighted]);
            let [_, top, right, foot] = only(seen, CYAN, 100.0).unwrap();
            assert!(((top + foot) / 2.0 - at[1]).abs() < 0.1);
            // The bar is beside it.
            let thumb = only(seen, COLOUR, 2.0).unwrap();
            assert!(thumb[0] > right, "{thumb:?} {right}");
        }
    }
}

/// As far down as the list has gone, the thumb has too.
#[test]
fn the_thumb_of_the_menu_goes_down_with_the_list() {
    let tops = [0, 10, 12].map(|highlighted| {
        let seen = both(menu(18, &[0, 10, 12], highlighted));
        seen.map(|seen| only(&seen, COLOUR, 2.0).unwrap()[1])
    });
    let [first, middle, last] = tops;
    assert!(first[0] < middle[0] && middle[0] < last[0]);
    assert!(first[1] == middle[1] && middle[1] < last[1]);
}

#[test]
fn a_menu_that_fits_has_no_scroll_bar() {
    for (count, which) in [(3, 0), (15, 1)] {
        let seen = &both(menu(count, &[0], 0))[which];
        assert_eq!(shown(seen), LABELS[..count]);
        assert_eq!(only(seen, COLOUR, 2.0), None);
    }
}

/// The one option has the sign of the direct-to behind its letters, in their colour.
///
/// [2: FPL-153]
#[test]
fn the_sign_of_the_direct_to_stands_behind_its_letters() {
    let menus = [
        (menu(18, &[6], 6), IDLE),
        (menu(18, &[7], 7), BLACK),
        (menu(18, &[7, 8, 9], 8), WHITE),
    ];
    for (menu, colour) in menus {
        let seen = both(menu);
        for seen in seen {
            let of = |word: &str| {
                let mut all = texts(&seen, colour).into_iter();
                all.find(|(one, _)| one == word).map(|(_, at)| at)
            };
            let (Some(name), Some(sign)) = (of("VNV"), of("D")) else {
                panic!("{:?}", texts(&seen, colour));
            };
            assert!(sign[0] > name[0] + 20.0 && sign[1] == name[1]);
            let areas = areas(&seen, colour);
            let arrow = areas.iter().find(|corners| corners.len() == 7).unwrap();
            assert!(arrow.iter().any(|corner| corner[0] > sign[0] + 12.0));
        }
    }
}
