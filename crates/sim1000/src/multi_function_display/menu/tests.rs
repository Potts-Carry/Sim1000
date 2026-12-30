// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::menu::{MOST_OPTIONS, MenuOption};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;

use super::*;
use crate::colours::{BLACK, CYAN, IDLE};
use crate::seen::{Seen, Shape, right, texts};

fn menu(options: &[(&'static str, bool)], highlighted: Option<usize>) -> Menu {
    let options = options.iter().map(|(label, is_available)| MenuOption {
        label,
        is_available: *is_available,
    });
    Menu::new(options, highlighted)
}

/// What the menu shows. It is the uppermost.
fn told(menu: Menu) -> Vec<Seen> {
    let scenes = right(&MultiFunctionDisplay {
        menu: Some(menu),
        ..MultiFunctionDisplay::default()
    });
    assert_eq!(scenes.len(), 7);
    scenes[6].clone()
}

fn words(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let all = texts(seen, colour).into_iter();
    all.map(|(word, _)| word).collect()
}

/// In the dark half of its flashing the cursor is not there, and its option is as readable as the others.
///
/// [2: MAP-296]
#[test]
fn the_cursor_flashes() {
    for is_dark in [false, true] {
        let mut menu = menu(&[("A", true), ("B", true)], Some(1));
        menu.is_dark = is_dark;
        let seen = told(menu);
        let lit = words(&seen, BLACK).len();
        assert_eq!(lit, usize::from(!is_dark));
        assert_eq!(seen.iter().any(|one| one.colour == CYAN), !is_dark);
        assert_eq!(words(&seen, WHITE).contains(&"B".into()), is_dark);
    }
}

/// [2: SYS-258, SYS-262, SYS-435]
#[test]
fn the_highlighted_option_is_dark_on_cyan_and_what_is_not_available_is_subdued() {
    let seen = told(menu(&[("A", false), ("B", true), ("C", true)], Some(1)));
    assert_eq!(words(&seen, IDLE), ["A"]);
    let [(chosen, at)] = &texts(&seen, BLACK)[..] else {
        panic!();
    };
    assert_eq!(chosen, "B");
    let hint = ["Press the FMS CRSR knob to return", "to base page"];
    let white = words(&seen, WHITE);
    assert_eq!(white, ["Page Menu", "Options", "C", hint[0], hint[1]]);
    let grounds: Vec<_> = seen
        .iter()
        .filter(|one| one.colour == CYAN)
        .filter_map(|one| match &one.shape {
            Shape::Area(corners) => Some(corners.clone()),
            _ => None,
        })
        .collect();
    let [ground] = &grounds[..] else {
        panic!("{grounds:?}");
    };
    let ys = ground.iter().map(|corner| corner[1]);
    let (top, foot) = (
        ys.clone().fold(f32::MAX, f32::min),
        ys.fold(f32::MIN, f32::max),
    );
    assert!(((top + foot) / 2.0 - at[1]).abs() < 0.1);
}

/// [2: SYS-259]
#[test]
fn a_menu_without_options_says_so() {
    let seen = told(Menu::default());
    assert_eq!(words(&seen, WHITE), ["Page Menu", "Options", "No Options"]);
}

/// The foot of the list, in the figure with six options.
#[test]
fn the_window_grows_with_its_options_and_has_room_for_all() {
    let heights = |count| field(&menu(&vec![("A", true); count], None));
    let six = list_foot(&menu(&[("A", true); 6], None)) - TOP;
    assert!((six - 209.5).abs() < 1.5, "{six}");
    assert!((heights(7).h - heights(6).h - PITCH).abs() < 0.1);
    let all = heights(MOST_OPTIONS);
    assert!(all.y + all.h < crate::softkeys::FIELD.y);
    assert!((all.x + all.w - SCREEN.w).abs() < 0.1);
}
