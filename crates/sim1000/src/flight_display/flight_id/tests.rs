// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::Readings;
use avionics_base::time::Time;
use sim_glass::Faces;
use sim1000_avionics::engine_strip::Counted;
use sim1000_avionics::speed_references::Field;
use sim1000_avionics::unit::{Act, FlightUnit};

use super::*;
use crate::seen::{Seen, Shape, areas, instrument, texts};

/// The numbers of the window and of the box among the scenes of the display.
const WINDOW: usize = 12;
const BOX: usize = 16;

/// The softkey of the window, and the large ring to its last field.
const THERE: [Act; 2] = [Act::Softkey(10), Act::LargeFms(20)];
/// The letters W and 7, and blanks.
const LETTERS: [Act; 3] = [Act::SmallFms(23), Act::LargeFms(1), Act::SmallFms(34)];

fn after(acts: &[&[Act]]) -> FlightDisplay {
    let mut unit = FlightUnit::new(Time::START);
    let mut counted = Counted::default();
    for act in std::iter::once(None).chain(acts.concat().into_iter().map(Some)) {
        unit.step(Time::START, &Readings::NONE, &mut counted, act)
            .unwrap();
    }
    *unit.shown()
}

/// The words of a colour on the line of the window, from the left.
fn line(seen: &[Seen], colour: sim_glass::Rgba8) -> Vec<(String, f32)> {
    let all = texts(seen, colour).into_iter();
    let here = all.filter(|(_, [_, y])| *y == LINE);
    let mut words: Vec<_> = here.map(|(word, [x, _])| (word, x)).collect();
    words.sort_by(|one, other| one.1.total_cmp(&other.1));
    words
}

/// How many short lines of a colour there are on it.
fn missing(seen: &[Seen], colour: sim_glass::Rgba8) -> usize {
    let all = areas(seen, colour).into_iter();
    all.filter(|corners| corners[0][1] == LINE + 5.5).count()
}

/// [2: PFD-230] [2: PFD-263]
#[test]
fn the_box_always_has_the_one_that_counts() {
    let boxed = |display: &FlightDisplay| texts(&instrument(display, BOX), WHITE);
    let name = || ("ID".into(), [908.0, 67.5]);
    let with = |letters: &str| [name(), (letters.into(), [924.0, 67.5])];
    // Not yet while it is entered.
    for display in [after(&[]), after(&[&THERE, &LETTERS])] {
        assert_eq!(boxed(&display), [name()]);
        let lines = areas(&instrument(&display, BOX), WHITE);
        assert_eq!((lines.len(), lines[6][0]), (7, [924.0, 73.0]));
    }
    let mut done = after(&[&THERE, &LETTERS, &[Act::Enter]]);
    assert_eq!(boxed(&done), with("W7"));
    done.is_unusual = true;
    assert_eq!(boxed(&done), with("W7"));
    assert_eq!(areas(&instrument(&done, BOX), BLACK).len(), 1);
}

/// [2: CNS-140 normal]
#[test]
fn the_last_line_of_the_window_has_it_at_its_right_end() {
    let window = |acts: &[&[Act]]| instrument(&after(acts), WINDOW);
    let none = window(&[&THERE[..1]]);
    assert_eq!(line(&none, LABEL), [("Flight ID".into(), 725.5)]);
    assert_eq!((line(&none, WHITE), missing(&none, WHITE)), (vec![], 7));
    let left = corner::FIELD.x + EDGE_WIDTH;
    let is_rule = |corners: &Vec<[f32; 2]>| corners[0] == [left, RULE];
    assert_eq!(
        areas(&none, WHITE).iter().filter(|it| is_rule(it)).count(),
        1
    );
    let there = window(&[&THERE]);
    assert_eq!((line(&there, BLACK), missing(&there, BLACK)), (vec![], 7));
    let ground = areas(&there, CYAN);
    assert_eq!((ground.len(), ground[0][0]), (1, [933.0, 688.0]));
    let set: [&[Act]; 3] = [&THERE, &LETTERS, &[Act::Enter]];
    assert_eq!(line(&window(&set), BLACK), [("W7".into(), 1_009.0)]);
    let [first, second, third] = set;
    let left = window(&[first, second, third, &[Act::LargeFms(-1)]]);
    assert_eq!(line(&left, CYAN), [("W7".into(), 1_009.0)]);
}

/// [2: CNS-140 normal] [2: CNS-142]
#[test]
fn the_cursor_stands_on_one_letter_of_an_entry() {
    let shown = |acts: &[&[Act]]| {
        let display = after(acts);
        let window = display.references().unwrap();
        assert_eq!(window.field, Field::FlightId);
        let seen = instrument(&display, WINDOW);
        let [black, cyan] = [BLACK, CYAN].map(|colour| line(&seen, colour));
        // The ground is as wide as the room of a letter.
        assert_eq!(missing(&seen, CYAN), 5);
        let all = areas(&seen, CYAN).into_iter();
        let grounds = all.filter(|corners| corners[0][1] < LINE);
        let under: Vec<_> = grounds.map(|corners| corners[0][0]).collect();
        let whole =
            |words: &[(String, f32)]| words.iter().map(|(word, _)| &**word).collect::<String>();
        (whole(&black), whole(&cyan), under)
    };
    let (black, cyan, under) = shown(&[&THERE, &LETTERS]);
    assert_eq!((&*black, &*cyan, under), ("7", "W", vec![918.0]));
    let (black, cyan, under) = shown(&[&THERE, &LETTERS, &[Act::LargeFms(-1)]]);
    assert_eq!((&*black, &*cyan, under), ("W", "7", vec![903.0]));
}

/// [2: CNS-140 normal]
#[test]
fn every_letter_of_an_entry_stays_in_its_room() {
    let faces = Faces::load().unwrap();
    let mut smaller = String::new();
    for clicks in 1..=36 {
        let window = instrument(&after(&[&THERE, &[Act::SmallFms(clicks)]]), WINDOW);
        let entered = window.iter().find_map(|seen| match &seen.shape {
            Shape::Text(word, [_, y], size, _) if *y == LINE && seen.colour == BLACK => {
                Some((word.clone(), *size))
            }
            _ => None,
        });
        let (word, size) = entered.unwrap();
        let wide = faces.width(VALUE.face, size, &word).unwrap();
        assert!(wide <= CELL + 0.01, "{word}: {wide}");
        if size < VALUE.size {
            smaller.push_str(&word);
        }
    }
    // The others are as large as in the line that is entered already.
    assert_eq!(smaller, "MW");
}
