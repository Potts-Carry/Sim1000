// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::map::SettingGroup;

use super::*;
use crate::seen::{Seen, areas, drawn, texts};

fn line(name: &'static str, word: &'static str, is_on: Option<bool>) -> SettingLine {
    SettingLine {
        name,
        word,
        is_on,
        range: None,
        cursor: None,
    }
}

fn window(lines: &[SettingLine]) -> MapSettings {
    let mut shown = MapSettings {
        group: SettingGroup::Aviation,
        ..MapSettings::default()
    };
    for (place, line) in shown.lines.iter_mut().zip(lines) {
        *place = Some(*line);
    }
    shown
}

fn seen(shown: &MapSettings) -> Vec<Seen> {
    drawn(|canvas| draw(canvas, shown))
}

/// The heading, the group in its box, and below them the lines, each with its value on the dark ground.
///
/// [2: MAP-077]
#[test]
fn the_window_has_its_group_and_its_lines() {
    let ranged = SettingLine {
        range: Some(MapRange::FIRST),
        ..line("Second", "Off", Some(false))
    };
    let seen = seen(&window(&[line("First", "Track up", None), ranged]));
    let white = texts(&seen, WHITE);
    let labels = white.iter().map(|(text, _)| text.as_str());
    let labels: Vec<_> = labels.collect();
    assert_eq!(
        labels,
        [
            "Map Settings",
            "Group",
            "First",
            "Second",
            "Press FMS Knob To Return"
        ]
    );
    let values = texts(&seen, CYAN);
    let words: Vec<_> = values.iter().map(|(text, _)| text.as_str()).collect();
    assert_eq!(words, ["Aviation", "Track up", "Off", "25", "NM"]);
    // The names stand at the left, and the values of a line are as high as its name.
    for (name, value) in [(2, 1), (3, 2), (3, 3)] {
        let [name, value] = [white[name].1, values[value].1];
        assert!(name[0] < VALUES.x && value[0] > VALUES.x);
        assert!((name[1] - value[1]).abs() < 0.1, "{name:?} {value:?}");
    }
    assert!((white[3].1[1] - white[2].1[1] - PITCH).abs() < 0.1);
}

/// A green arrow leads to where the switch can go, and a grey one to where it is already.
///
/// [2: MAP-084]
#[test]
fn the_arrows_say_where_a_switch_can_go() {
    for (is_on, way) in [(false, 1.0), (true, -1.0)] {
        let seen = seen(&window(&[line("One", "?", Some(is_on))]));
        for (colour, way) in [(GREEN, way), (NO_WAY, -way)] {
            let arrows = areas(&seen, colour);
            assert_eq!(arrows.len(), 1);
            let [foot, tip, _] = arrows[0][..] else {
                panic!("{arrows:?}")
            };
            assert_eq!((tip[0] - foot[0]).signum(), way, "{is_on} {colour:?}");
        }
    }
    let seen = seen(&window(&[line("One", "North up", None)]));
    assert!(areas(&seen, GREEN).is_empty() && areas(&seen, NO_WAY).is_empty());
}

/// The cursor stands on one value only, and that is black for as long as it is light.
#[test]
fn the_cursor_stands_on_one_value() {
    let two = |cursor| SettingLine {
        range: Some(MapRange::FIRST),
        cursor,
        ..line("One", "On", Some(true))
    };
    let on_group = MapSettings {
        is_on_group: true,
        ..window(&[two(None)])
    };
    let cases = [
        (on_group, vec!["Aviation"]),
        (window(&[two(Some(SettingPart::Word))]), vec!["On"]),
        (window(&[two(Some(SettingPart::Range))]), vec!["25", "NM"]),
        (window(&[two(None)]), vec![]),
    ];
    for (shown, lit) in cases {
        let light = seen(&shown);
        let words = texts(&light, BLACK);
        assert_eq!(words.iter().map(|(text, _)| text).collect::<Vec<_>>(), lit);
        assert_eq!(areas(&light, CYAN).len(), usize::from(!lit.is_empty()));
        let dark = seen(&MapSettings {
            is_dark: true,
            ..shown
        });
        assert!(texts(&dark, BLACK).is_empty() && areas(&dark, CYAN).is_empty());
    }
}
