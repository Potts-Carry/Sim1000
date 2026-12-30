// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::checklists::{Response, Title, What};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;

use super::*;
use crate::seen::{Seen, areas, lines, near, right, texts};

fn line(what: &str, response: &str, is_checked: bool) -> Option<Line> {
    Some(Line {
        what: What::new(what).unwrap(),
        response: Response::new(response).unwrap(),
        is_checked,
    })
}

/// Two items of which the first is done, with the cursor at the second.
fn page() -> ChecklistPage {
    let mut lines = [None; LINES];
    lines[0] = line("Doors", "Closed", true);
    lines[1] = line("Fuel", "Both", false);
    lines[2] = line("Radios", "", false);
    ChecklistPage {
        group: Title::new("Normal").unwrap(),
        list: Title::new("Before Start").unwrap(),
        lines,
        reach: [0, 3],
        selected: Some(Selected::Line(1)),
        ending: None,
        has_next: true,
        choice: None,
    }
}

/// What the page shows, and the window over it if there is one. Both lie over the edges of the display.
fn told(page: ChecklistPage) -> Vec<Vec<Seen>> {
    let scenes = right(&MultiFunctionDisplay {
        has_checklists: true,
        checklist: Some(page),
        ..MultiFunctionDisplay::default()
    });
    scenes[6..].to_vec()
}

fn only(page: ChecklistPage) -> Vec<Seen> {
    let [seen] = told(page).try_into().unwrap();
    seen
}

fn words(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    texts(seen, colour)
        .into_iter()
        .map(|(word, _)| word)
        .collect()
}

/// [2: ADD-268]
#[test]
fn the_names_stand_above_and_each_item_has_dots_to_its_response() {
    let seen = only(page());
    let names = texts(&seen, CYAN);
    assert_eq!(names[0].0, "Normal");
    assert_eq!(names[1].0, "Before Start");
    assert!(near(names[0].1, [GROUP.x, GROUP.y]) && near(names[1].1, [LIST.x, LIST.y]));
    assert_eq!(words(&seen, WHITE), ["Fuel", "Both", "Radios"]);
    // A dot after the other between both parts, on their line, and none where there is no response.
    let dots = areas(&seen, WHITE);
    assert!(dots.len() > 40, "{}", dots.len());
    for dot in &dots {
        let [x, y] = dot[0];
        assert!(x > WORDS && x + DOT < END && (y - FIRST - PITCH).abs() < SIZE);
    }
}

/// [2: ADD-259, ADD-260]
#[test]
fn an_item_that_is_done_is_green_with_a_mark_and_a_frame_is_around_the_next() {
    let seen = only(page());
    assert_eq!(words(&seen, GREEN), ["Doors", "Closed"]);
    assert!(areas(&seen, GREEN).len() > 40);
    assert_eq!(lines(&seen, GREEN, 3.0).len(), 1);
    let mark = &lines(&seen, GREEN, 3.0)[0];
    assert!(mark.iter().all(|at| (at[1] - FIRST).abs() < BOX / 2.0));

    let up = |page: ChecklistPage| {
        let frames = lines(&only(page), CYAN, 1.0);
        frames.first().map(|[corner, _]| *corner)
    };
    let at_second = up(page()).unwrap();
    assert!(
        (at_second[1] - (FRAME.y + PITCH)).abs() < 0.1,
        "{at_second:?}"
    );
    let first = ChecklistPage {
        selected: Some(Selected::Line(0)),
        ..page()
    };
    assert!((up(first).unwrap()[1] - FRAME.y).abs() < 0.1);
    let without = ChecklistPage {
        selected: None,
        ..page()
    };
    assert_eq!(up(without), None);
}

/// [2: ADD-263, ADD-264, ADD-265, ADD-310]
#[test]
fn the_foot_says_whether_all_is_done_and_asks_for_the_next_list() {
    let with = |ending, selected, has_next| {
        only(ChecklistPage {
            ending,
            selected,
            has_next,
            ..page()
        })
    };
    let seen = with(None, None, true);
    assert_eq!(words(&seen, CYAN)[2..], [QUESTION]);
    let seen = with(Some(Ending::Finished), Some(Selected::Next), true);
    assert!(words(&seen, GREEN).contains(&"* Checklist Finished *".into()));
    assert_eq!(words(&seen, BLACK), [QUESTION]);
    assert_eq!(areas(&seen, CYAN).len(), 1);
    let seen = with(Some(Ending::NotFinished), Some(Selected::Next), false);
    assert_eq!(words(&seen, AMBER), ["* Checklist Not Finished *"]);
    assert_eq!(words(&seen, BLACK), [QUESTION]);
    assert_eq!(areas(&seen, NO_NEXT).len(), 1);
    assert_eq!(words(&with(None, None, false), NO_NEXT), [QUESTION]);
}

/// [2: ADD-258, ADD-312]
#[test]
fn a_window_under_the_field_has_the_names_with_the_chosen_one_on_a_light_ground() {
    for (of, under, lit) in [
        (Choosing::Group, GROUP, "Normal"),
        (Choosing::List, LIST, "Before Start"),
    ] {
        let mut names = [None; NAMES];
        for (name, word) in names.iter_mut().zip(["One", "Two", "Three"]) {
            *name = Some(Title::new(word).unwrap());
        }
        let choice = Choice {
            of,
            names,
            chosen: 1,
            reach: [0, 3],
        };
        let field = choice_field(&choice);
        assert!(field.x >= under.x && field.y > under.y && field.y < under.y + 20.0);
        let scenes = told(ChecklistPage {
            selected: None,
            choice: Some(choice),
            ..page()
        });
        let [beneath, window] = &scenes[..] else {
            panic!("{}", scenes.len());
        };
        assert_eq!(words(beneath, BLACK), [lit]);
        assert_eq!(words(window, WHITE), ["One", "Three"]);
        assert_eq!(words(window, BLACK), ["Two"]);
    }
}

/// [2: ADD-309 limit] [2: ADD-312]
#[test]
fn the_longest_words_stay_inside_and_a_long_list_has_its_bar() {
    let mut long = page();
    long.lines = [line(&"W".repeat(40), &"W".repeat(26), false); LINES];
    long.group = Title::new(&"W".repeat(32)).unwrap();
    long.reach = [3, LINES + 9];
    let seen = only(long);
    for (word, at) in texts(&seen, WHITE) {
        assert!(at[0] >= WORDS - 0.1 && at[0] < END, "{word} {at:?}");
    }
    // The letters are all of one width, and the response ends at the edge: so the item ends before it.
    let [from, _] = texts(&seen, WHITE)
        .into_iter()
        .find_map(|(word, at)| (word.len() == 26).then_some(at))
        .unwrap();
    let letter = (END - from) / 26.0;
    assert!(40.0_f32.mul_add(letter, WORDS) < from, "{from} {letter}");
    let bar = areas(&seen, scroll_bar::COLOUR).len();
    assert!(bar > areas(&only(page()), scroll_bar::COLOUR).len());
    let last = PITCH.mul_add(LINES as f32 - 1.0, FIRST) + BOX;
    assert!(last < FOOT - QUESTION_HIGH / 2.0, "{last}");
}
