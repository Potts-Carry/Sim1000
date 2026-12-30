// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::memory::Name;

use super::*;
use crate::MultiFunctionFace;
use crate::seen::{Seen, of_scene, texts};

/// What the picture of this page is made of.
fn shown(page: &StartPage) -> Vec<Seen> {
    let frame = MultiFunctionFace::new().unwrap().start(page).unwrap();
    assert_eq!(frame.sheets[0].scenes.len(), 1);
    of_scene(&frame, 0)
}

fn words(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    texts(seen, colour)
        .into_iter()
        .map(|(word, _)| word)
        .collect()
}

/// [2: DBM-007] [2: DBM-008] [2: DBM-010]
#[test]
fn each_line_has_its_title_above_what_is_said_and_both_are_amber_when_it_is_out() {
    let mut page = StartPage::default();
    let last = page.lines.len() - 1;
    page.lines[6].is_out = true;
    for (place, line) in page.lines.iter_mut().enumerate() {
        line.says = Name::written(format_args!("number {place}")).unwrap();
    }
    let seen = shown(&page);
    let (white, amber) = (texts(&seen, WHITE), texts(&seen, AMBER));
    for (place, line) in page.lines.iter().enumerate() {
        let of_line = if place == 6 { &amber } else { &white };
        let at = |word: &str, x: f32| {
            let mut all = of_line.iter();
            all.find(|(text, at)| text == word && (at[0] - x).abs() < 1.0)
                .unwrap_or_else(|| panic!("{word} is not there"))
                .1
        };
        let title = at(line.about.title(), TITLE_X);
        let says = at(&line.says, SAYS_X);
        assert!((says[1] - title[1] - BELOW).abs() < 0.1);
        assert!((title[1] - TITLE_Y - PITCH * place as f32).abs() < 0.1);
    }
    assert_eq!(amber.len(), 2);
    let foot = TITLE_Y + PITCH * last as f32 + BELOW + SAYS_HIGH;
    assert!(foot < GO_ON_AT[1] - GO_ON_HIGH);
}

/// [2: DBM-009] [2: DBM-084]
#[test]
fn the_foot_says_what_the_page_is_for_and_how_it_goes_on() {
    let seen = shown(&StartPage::default());
    let all = words(&seen, WHITE);
    for words in REMARK
        .into_iter()
        .map(|(words, _)| words)
        .chain([GO_ON, NAME])
    {
        assert!(all.iter().any(|seen| seen == words), "{words}");
    }
}

/// [2: ESP-006]
#[test]
fn only_an_aircraft_with_the_protection_has_the_blue_lines_and_they_fit_into_the_picture() {
    let mut page = StartPage::default();
    assert_eq!(words(&shown(&page), BLUE), Vec::<String>::new());
    page.is_protected = true;
    let lines = PROTECTED.map(|(words, _)| words.to_string());
    assert_eq!(words(&shown(&page), BLUE), lines);
    let mut widest = 0.0_f32;
    crate::seen::drawn(|canvas| {
        for (words, _) in PROTECTED {
            widest = widest.max(canvas.width(letters(PROTECTED_HIGH, BLUE), words));
        }
    });
    assert!(widest < PICTURE.w - 8.0, "{widest}");
}

/// The name of a file can be long. Nothing of it lies beyond the edge.
///
/// [2: DBM-084]
#[test]
fn a_page_with_the_longest_words_can_be_drawn() {
    let mut page = StartPage::default();
    for line in &mut page.lines {
        line.says = Name::new(&"W".repeat(32)).unwrap();
    }
    assert!(!shown(&page).is_empty());
}
