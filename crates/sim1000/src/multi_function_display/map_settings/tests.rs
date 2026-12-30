// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::Readings;
use avionics_base::step::{EventNumber, HandedOver};
use avionics_base::time::{STEP, Time};
use sim1000_avionics::deck::{Deck, Hand};
use sim1000_avionics::map::{Choice, MapRange, Orientation, SettingGroup, SettingList};
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;

use super::*;
use crate::seen::{Seen, areas, drawn, texts};

const FAR: SettingValue = SettingValue::Range(MapRange::FIRST);
const TRACK: SettingValue = SettingValue::Orientation(Orientation::Track);

fn line(name: &'static str, word: SettingValue) -> SettingLine {
    SettingLine {
        name,
        is_indented: false,
        is_available: true,
        word: Some(word),
        value: None,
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
        value: Some(FAR),
        ..line("Second", SettingValue::Switch(false))
    };
    let seen = seen(&window(&[line("First", TRACK), ranged]));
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
        let seen = seen(&window(&[line("One", SettingValue::Switch(is_on))]));
        for (colour, way) in [(GREEN, way), (NO_WAY, -way)] {
            let arrows = areas(&seen, colour);
            assert_eq!(arrows.len(), 1);
            let [foot, tip, _] = arrows[0][..] else {
                panic!("{arrows:?}")
            };
            assert_eq!((tip[0] - foot[0]).signum(), way, "{is_on} {colour:?}");
        }
    }
    let seen = seen(&window(&[line("One", TRACK)]));
    assert!(areas(&seen, GREEN).is_empty() && areas(&seen, NO_WAY).is_empty());
}

/// The cursor stands on one value only, and that is black for as long as it is light.
#[test]
fn the_cursor_stands_on_one_value() {
    let two = |cursor| SettingLine {
        value: Some(FAR),
        cursor,
        ..line("One", SettingValue::Switch(true))
    };
    let on_group = MapSettings {
        is_on_group: true,
        ..window(&[two(None)])
    };
    let cases = [
        (on_group, vec!["Aviation"]),
        (window(&[two(Some(SettingPart::Word))]), vec!["On"]),
        (window(&[two(Some(SettingPart::Value))]), vec!["25", "NM"]),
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

/// What the crew cannot set is grey, with grey arrows. What belongs to the line above it stands to the right of that.
#[test]
fn what_cannot_be_set_is_subdued() {
    let absent = SettingLine {
        is_available: false,
        is_indented: true,
        value: Some(SettingValue::Plain("60 sec")),
        ..line("Second", SettingValue::Switch(false))
    };
    let seen = seen(&window(&[line("First", TRACK), absent]));
    let grey = texts(&seen, IDLE);
    let words: Vec<_> = grey.iter().map(|(text, _)| text.as_str()).collect();
    assert_eq!(words, ["Second", "Off", "60 sec"]);
    let white = texts(&seen, WHITE);
    let first = white.iter().find(|(text, _)| text == "First").unwrap();
    assert_eq!(grey[0].1[0] - first.1[0], INDENT);
    assert!(areas(&seen, GREEN).is_empty());
    assert_eq!(areas(&seen, NO_WAY).len(), 2);
}

/// A list that is open below this field, with the second of its choices chosen and the last one subdued.
fn open(field: Option<(usize, SettingPart)>, all: usize) -> MapSettings {
    let mut choices = [None; 8];
    for (place, seen) in choices.iter_mut().enumerate().take(all) {
        *seen = Some(Choice {
            value: SettingValue::Range(MapRange::FIRST.turned(place.try_into().unwrap())),
            is_available: place + 1 != all,
        });
    }
    let line = SettingLine {
        value: Some(FAR),
        ..line("One", TRACK)
    };
    MapSettings {
        list: Some(SettingList {
            field,
            choices,
            lit: 1,
            above: 0,
            all,
        }),
        ..window(&[line; 15])
    }
}

/// It lies below its field, or above it where there is no room, and within the window. What is chosen is dark on cyan,
/// and what cannot be chosen grey.
///
/// [2: MAP-293]
#[test]
fn a_list_opens_at_its_field() {
    use SettingPart::{Value, Word};
    let fields = [None, Some((0, Value)), Some((1, Word)), Some((14, Value))];
    for field in fields {
        let seen = seen(&open(field, 4));
        let lit = texts(&seen, BLACK);
        let words: Vec<_> = lit.iter().map(|(text, _)| text.as_str()).collect();
        assert_eq!(words, ["40", "NM"], "{field:?}");
        assert_eq!(areas(&seen, CYAN).len(), 1);
        let grey = texts(&seen, IDLE);
        assert_eq!(grey[0].0, "75");
        let white = texts(&seen, WHITE);
        let first = white.iter().find(|(text, _)| text == "25").unwrap().1;
        let at = field.map_or(GROUP_AT[1], |(line, _)| line_at(line));
        let is_above = field == Some((14, Value));
        for [x, y] in [first, lit[0].1, grey[0].1] {
            assert_eq!(y < at, is_above, "{field:?}");
            assert!(FIELD.contains(pt(x, y)));
        }
        assert!(first[1] < lit[0].1[1] && lit[0].1[1] < grey[0].1[1]);
    }
}

/// A bar beside it says that there are more than are seen.
#[test]
fn a_longer_list_has_a_bar() {
    let bars = |all| {
        let seen = seen(&open(Some((3, SettingPart::Value)), all));
        areas(&seen, crate::scroll_bar::COLOUR).len()
    };
    assert_eq!(bars(8), 0);
    assert!(bars(9) > 0);
}

/// The window after these acts of a crew that has gone to the time of the longest look forward, with the cursor bright.
fn worked(acts: &[Act]) -> MapSettings {
    let open = [Act::Menu, Act::Enter, Act::Enter, Act::LargeFms(5)];
    let acts = open.iter().chain(acts).map(|act| Hand {
        on: Display::MultiFunction,
        act: *act,
    });
    let hands: Vec<_> = acts.collect();
    let (mut deck, mut now) = (Box::<Deck>::default(), Time::START.after(STEP));
    let mut step = |hands: &[Hand]| {
        now = now.after(STEP);
        let handed = HandedOver::new(EventNumber::default(), &Readings::NONE);
        deck.step(now, handed, hands, &EmptyNavDb).unwrap();
        let right = deck.multi_function_display().unwrap().unit.shown();
        right.map_settings.unwrap()
    };
    let mut window = step(&hands);
    while window.is_dark {
        window = step(&[]);
    }
    window
}

/// The figure at the cursor alone is dark on light, and the unit stays where it is.
#[test]
fn a_time_is_entered_figure_by_figure() {
    let unit = |seen: &[Seen]| {
        let words = texts(seen, CYAN);
        let its = words.iter().filter(|(word, _)| word == "min").cloned();
        its.collect::<Vec<_>>()
    };
    for (acts, figure) in [
        (&[Act::SmallFms(1)][..], "1"),
        (&[Act::SmallFms(1), Act::LargeFms(1)], "3"),
        (&[Act::SmallFms(1), Act::LargeFms(1), Act::SmallFms(4)], "7"),
    ] {
        let seen = seen(&worked(acts));
        let lit = texts(&seen, BLACK);
        assert_eq!(lit.len(), 1);
        assert_eq!(lit[0].0, figure);
        assert_eq!(areas(&seen, CYAN).len(), 1);
        assert_eq!(unit(&seen).len(), 1);
    }
    let before = seen(&worked(&[]));
    assert_eq!(texts(&before, BLACK)[0].0, "30min");
}
