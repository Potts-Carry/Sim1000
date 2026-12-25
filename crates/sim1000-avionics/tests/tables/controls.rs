// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::collections::BTreeSet;

use rows::ids::row_id;
use sim1000_avionics::controls::{Control, Move, NUMBERS, Needs, controls};
use sim1000_avionics::softkeys::Display;

use crate::requirements::rows;
use crate::words::quoted;

/// The place of the originals that lists the controls.
const LIST: &str = "02177-03b#s1-2-pfd-mfd-controls";

/// Rows of the list that tell no movement: which COM is green, and where the cursor lands.
const NO_MOVEMENT: [&str; 2] = ["2: SYS-032", "2: SYS-046"];

fn all() -> Vec<Control<'static>> {
    controls().unwrap().map(Result::unwrap).collect()
}

/// Whether a requirement, in small letters, tells this movement of a control.
fn tells(text: &str, key: bool, how: Move) -> bool {
    let has = |words: &[&str]| words.iter().any(|word| text.contains(word));
    match how {
        Move::Press => key || has(&["push"]),
        Move::Hold(Some(2)) => has(&["held two seconds"]),
        Move::Hold(Some(_)) => false,
        Move::Hold(None) => has(&["held"]) && !has(&["second"]),
        Move::Turn => has(&["turn", "clockwise"]) && !has(&["large knob", "small knob"]),
        Move::Large => has(&["large knob"]),
        Move::Small => has(&["small knob"]),
        Move::Tilt => has(&["moving the joystick", "joystick left or right"]),
    }
}

#[test]
fn each_cited_requirement_names_the_control_and_tells_the_movement() {
    let table = rows();
    for control in all() {
        let name = control.name.trim_end_matches(" key").to_lowercase();
        for id in control.rows.split(' ') {
            let row = &table[&row_id("2", id).unwrap()];
            let text = row.text.to_lowercase();
            assert!(text.contains(&name), "{id}: {control:?}");
            let key = control.name.ends_with(" key");
            assert!(tells(&text, key, control.how), "{id}: {control:?}");
            if row.text.starts_with("Bezel key ") {
                let label = control.name.trim_end_matches(" key");
                assert_eq!(quoted(&row.text)[0], label, "{id}");
            }
        }
    }
}

#[test]
fn each_movement_that_a_cited_requirement_tells_has_a_line() {
    let table = rows();
    let all = all();
    for id in all.iter().flat_map(|control| control.rows.split(' ')) {
        let text = table[&row_id("2", id).unwrap()].text.to_lowercase();
        for (word, how) in [
            ("large knob", Move::Large),
            ("small knob", Move::Small),
            ("held two seconds", Move::Hold(Some(2))),
        ] {
            let mut cites = all
                .iter()
                .filter(|c| c.rows.split(' ').any(|row| row == id));
            let there = cites.any(|control| control.how == how);
            assert_eq!(text.contains(word), there, "{id}: {word}");
        }
    }
}

#[test]
fn each_requirement_of_the_list_of_controls_is_cited() {
    let all = all();
    let cited: BTreeSet<_> = all
        .iter()
        .flat_map(|control| control.rows.split(' '))
        .map(|id| format!("2: {id}"))
        .collect();
    let left: Vec<_> = rows()
        .into_iter()
        .filter(|(_, row)| row.text.starts_with("Bezel key ") || row.source.contains(LIST))
        .map(|(id, _)| id.to_string())
        .filter(|id| !cited.contains(id))
        .collect();
    assert_eq!(left, NO_MOVEMENT);
}

#[test]
fn the_bezel_has_as_many_controls_as_the_figure_with_and_without_the_autopilot() {
    let count = |always: bool| {
        let numbers = all()
            .into_iter()
            .filter(|c| (c.needs == Needs::Nothing) == always);
        numbers.map(|c| c.number).collect::<BTreeSet<_>>()
    };
    let (always, autopilot) = (count(true), count(false));
    assert!(always.iter().chain(&autopilot).copied().eq(NUMBERS));
    let text = &rows()[&row_id("2", "SYS-017").unwrap()].text;
    let said = format!(
        "{} always present, {} ({} to {}) only with the autopilot",
        always.len(),
        autopilot.len(),
        autopilot.first().unwrap(),
        autopilot.last().unwrap()
    );
    assert!(text.contains(&said), "{said}: {text}");
}

#[test]
fn a_knob_turns_by_one_ring_or_by_two() {
    let all = all();
    for number in NUMBERS {
        let moves = all.iter().filter(|c| c.number == number).map(|c| c.how);
        let moves: Vec<_> = moves.collect();
        let has = |how| moves.contains(&how);
        assert_eq!(has(Move::Large), has(Move::Small), "{number}");
        assert!(!(has(Move::Turn) && has(Move::Large)), "{number}");
    }
}

#[test]
fn a_key_that_the_guide_marks_needs_more_than_the_autopilot() {
    let table = rows();
    for control in all() {
        let mut texts = control
            .rows
            .split(' ')
            .map(|id| &table[&row_id("2", id).unwrap()].text);
        let marked = texts.any(|text| text.contains("'(if equipped)'"));
        let more = control.needs == Needs::AutopilotWithVnvKey;
        assert_eq!(more, marked, "{control:?}");
    }
}

#[test]
fn a_movement_for_one_display_is_one_that_the_requirement_denies_the_other() {
    let table = rows();
    let all = all();
    let denies = [
        "On the flight display holding has no such effect",
        "which only the multi-function display has",
    ];
    for control in &all {
        let mut texts = control
            .rows
            .split(' ')
            .map(|id| &table[&row_id("2", id).unwrap()].text);
        let denied = texts.any(|text| denies.iter().any(|words| text.contains(words)));
        let only = denied.then_some(Display::MultiFunction);
        assert_eq!(control.display, only, "{control:?}");
    }
    assert_eq!(
        all.iter()
            .filter(|control| control.display.is_some())
            .count(),
        2
    );
}
