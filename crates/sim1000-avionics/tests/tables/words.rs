// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::collections::BTreeMap;
use std::path::Path;

use sim1000_avionics::table::entries;
use source_rules::text;

use crate::requirements::{read, rows};

/// What the originals call something, and what this deck calls it.
pub struct Words(Vec<(String, String)>);

impl Words {
    pub fn read() -> Self {
        let text = read("requirements/words.tsv");
        let entries = entries(&text, ["original", "ours", "about"]).unwrap();
        let pair = |[original, ours, _]: [&str; 3]| {
            let ours = if ours == "-" { "" } else { ours };
            (original.to_string(), ours.to_string())
        };
        Self(entries.map(|entry| pair(entry.unwrap().cells)).collect())
    }

    /// A text of the originals as this deck shows it.
    pub fn ours(&self, text: &str) -> String {
        self.0.iter().fold(text.into(), |text, (original, ours)| {
            replace(&text, original, ours)
        })
    }
}

/// Replaces `word` where no letter or digit touches it; digits may follow, as in the name of the
/// first of two units.
fn replace(text: &str, word: &str, by: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find(word) {
        let (before, found) = rest.split_at(at);
        let after = &found[word.len()..];
        let touches = before.ends_with(char::is_alphanumeric)
            || (before.is_empty() && out.ends_with(char::is_alphanumeric))
            || after.starts_with(char::is_alphabetic);
        out += before;
        out += if touches { word } else { by };
        rest = after;
    }
    out + rest
}

/// The requirement texts without the places they cite, which hold headings of the originals.
fn texts() -> Vec<String> {
    let cite = |word: &&str| !word.contains('#');
    let words = |text: &str| text.split(' ').filter(cite).collect::<Vec<_>>().join(" ");
    rows().values().map(|row| words(&row.text)).collect()
}

/// What stands in quotes: the texts that a screen shows. A quote inside a word is an apostrophe.
pub fn quoted(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find(['\'', '"', '`']) {
        let (before, marked) = rest.split_at(open);
        let (mark, inner) = marked.split_at(1);
        rest = inner;
        if before.ends_with(char::is_alphanumeric) {
            continue;
        }
        let close = inner
            .match_indices(mark)
            .map(|(at, _)| (&inner[..at], &inner[at..][1..]))
            .find(|(_, after)| !after.starts_with(char::is_alphabetic));
        if let Some((shown, after)) = close {
            out.push(shown);
            rest = after;
        }
    }
    out
}

#[test]
fn quotes_hold_a_text_and_apostrophes_do_not_end_it() {
    let text = "Page 'A - B' with \"C\", `D's` and 'service req'd.': the pilot's 'E'";
    assert_eq!(quoted(text), ["A - B", "C", "D's", "service req'd.", "E"]);
}

#[test]
fn a_word_is_replaced_only_where_it_stands_alone() {
    let ours = |text| replace(text, "AB", "X");
    assert_eq!(ours("AB, AB1 'AB 2' (AB)"), "X, X1 'X 2' (X)");
    assert_eq!(ours("CAB ABS 1AB ABAB"), "CAB ABS 1AB ABAB");
}

#[test]
fn every_word_is_one_that_a_requirement_shows() {
    let texts = texts();
    for (original, _) in Words::read().0 {
        let shown = texts
            .iter()
            .any(|text| replace(text, &original, "") != *text);
        assert!(shown, "no requirement shows {original}");
    }
}

#[test]
fn a_longer_word_comes_before_one_that_it_contains() {
    let words = Words::read().0;
    for (at, (first, _)) in words.iter().enumerate() {
        for (later, _) in &words[at + 1..] {
            assert!(!later.contains(first), "{first} stands before {later}");
        }
    }
}

#[test]
fn nothing_of_other_makers_is_left() {
    let foreign = text::words(&read("scripts/foreign-words.txt"));
    let words = Words::read();
    for text in texts() {
        let ours = words.ours(&text);
        let found = text::foreign(Path::new("ours"), &ours, &foreign);
        assert_eq!(found, [], "{ours}");
    }
}

#[test]
fn a_text_goes_as_a_whole_or_stays_whole() {
    let words = Words::read();
    for text in texts() {
        for shown in quoted(&text) {
            let ours = words.ours(shown);
            let whole = ours.trim() == ours && !ours.contains("  ");
            assert!(whole, "{shown:?} would become {ours:?}");
        }
    }
}

#[test]
fn texts_that_differ_still_differ() {
    let words = Words::read();
    let mut first = BTreeMap::new();
    let texts = texts();
    for shown in texts.iter().flat_map(|text| quoted(text)) {
        let ours = words.ours(shown);
        if ours.is_empty() {
            continue;
        }
        let before = *first.entry(ours.clone()).or_insert(shown);
        assert_eq!(before, shown, "both would become {ours:?}");
    }
}

/// Names of ours that the originals show as well, for the same thing or with a word beside them.
const THERE_AS_WELL: [&str; 11] = [
    "172S",
    "ADC",
    "AFCS",
    "AHRS",
    "AUD",
    "Clear Lightning",
    "ESP",
    "MAC Addr",
    "MAG",
    "TFC",
    "XPDR",
];

#[test]
fn a_name_of_ours_means_nothing_else_in_the_originals() {
    let texts = texts();
    let shown = |name: &str| {
        let mut quotes = texts.iter().flat_map(|text| quoted(text));
        !name.is_empty() && quotes.any(|text| replace(text, name, "") != *text)
    };
    let mut names: Vec<_> = Words::read().0.into_iter().map(|(_, ours)| ours).collect();
    names.sort_unstable();
    names.dedup();
    names.retain(|name| shown(name));
    assert_eq!(names, THERE_AS_WELL);
}
