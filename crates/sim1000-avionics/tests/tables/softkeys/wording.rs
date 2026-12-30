// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the requirements that a key cites say of it.
use std::collections::{BTreeMap, BTreeSet};

use sim1000_avionics::softkeys::{Display, Key, Kind, REVERSION, TOP};

use super::{
    AIRPORT, AIRSPACES, CATALOGUE, CHECKLISTS, FLIGHT_PLAN, INTERSECTION, NAVIGATION_MAP, NDB,
    NEAREST_AIRPORTS, NEAREST_FREQUENCIES, NEAREST_VOR, RECEIVERS, SETUP, STATUS, STORED,
    TERRAIN_SVS, TRAFFIC_MAP, TRIP, USER_POINTS, VERSIONS, VOR, VRP, all, cited, place,
};
use crate::requirements::rows;
use crate::words::Words;

/// Labels that a key shows for a time, or that another part of the originals writes otherwise.
const OTHER_NAMES: [(&str, &str); 12] = [
    ("OBS", "SUSP"),
    ("Alerts", "WARNING"),
    ("Alerts", "CAUTION"),
    ("Alerts", "Message"),
    ("Bearing 1", "Bearing"),
    ("Bearing 2", "Bearing"),
    ("CAS Down", "CAS Dn"),
    ("Fit WDTH", "Fit WIDTH"),
    ("ADF/DME", "ADF, DME"),
    ("Info 1", "Info"),
    ("Check", "Uncheck"),
    ("Check", "Open"),
];

fn plain(text: &str) -> String {
    text.replace(['\'', '"', '`'], "")
}

/// Where `text` says `words` by themselves: no letter or digit touches them.
fn found<'a>(text: &'a str, words: &str) -> Vec<(&'a str, &'a str)> {
    let part = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    let around = text
        .match_indices(words)
        .map(|(at, _)| (&text[..at], &text[at..][words.len()..]));
    around
        .filter(|(before, after)| !part(before.chars().next_back()) && !part(after.chars().next()))
        .collect()
}

fn says(text: &str, words: &str) -> bool {
    !found(text, words).is_empty()
}

/// The parts of a text between semicolons and full stops. One that names no level belongs to the
/// level named before it, which comes with it.
fn clauses(text: &str) -> Vec<(String, String)> {
    let mut of = String::new();
    let mut out = Vec::new();
    for clause in plain(text).replace(". ", "; ").split("; ") {
        if clause.contains(" level") || clause.contains("sublevel") {
            of = clause.to_string();
        }
        out.push((of.clone(), clause.to_string()));
    }
    out
}

/// The number that starts `text`.
fn number(text: &str) -> Option<u8> {
    let end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    text[..end].parse().ok()
}

/// Whether `text` begins with a number and the bracket that closes.
fn alone(text: &str) -> bool {
    let rest = text.trim_start_matches(|c: char| c.is_ascii_digit());
    rest.starts_with(')')
}

/// The slots that a text gives to a label.
fn slots(text: &str, label: &str) -> Vec<u8> {
    let marked = format!("`{label}` ");
    let marked = text.match_indices(&marked);
    let mut slots: Vec<_> = marked
        .filter_map(|(at, marked)| number(&text[at..][marked.len()..]))
        .collect();
    let text = plain(text);
    for (before, after) in found(&text, label) {
        let ahead = before.trim_end().rsplit_once("slot ").map(|(_, n)| n);
        slots.extend(ahead.filter(|n| n.len() <= 2).and_then(number));
        let after = after.strip_prefix(" softkey").unwrap_or(after);
        let behind = ["", " in", " and", ","].iter().find_map(|word| {
            let rest = after.strip_prefix(word)?.trim_start();
            let inner = rest.strip_prefix('(');
            let rest = inner.unwrap_or(rest);
            let named = ["slot ", "key "]
                .iter()
                .find_map(|name| rest.strip_prefix(name));
            named.or(inner.filter(|rest| alone(rest))).and_then(number)
        });
        slots.extend(behind);
    }
    slots
}

fn says_slot(text: &str, key: &Key<'_>) -> bool {
    if let Ok(digit) = key.label.parse::<u8>() {
        return digit <= 7
            && key.slot.checked_sub(1) == Some(digit)
            && says(&plain(text), "0 to 7 (slots 1 to 8)");
    }
    names_of(key).any(|name| slots(text, name).contains(&key.slot))
}

/// The label of a key, and what else it is called.
fn names_of<'a>(key: &Key<'a>) -> impl Iterator<Item = &'a str> + use<'a> {
    let label = key.label;
    let others = OTHER_NAMES.iter().filter(move |(its, _)| *its == label);
    others.map(|(_, name)| *name).chain([label])
}

fn says_level(text: &str, key: &Key<'_>) -> bool {
    let Some(level) = key.level else {
        return says(text, "in all levels");
    };
    let reversion = text.contains(" in reversion");
    match (level, key.display) {
        (TOP, Some(Display::MultiFunction)) => {
            let level = match key.page {
                None => "Top level of every page of the multi-function display",
                Some(NAVIGATION_MAP) => "Top level of the navigation map page",
                Some(NEAREST_AIRPORTS) => "Top level of the nearest airports page",
                Some(NEAREST_VOR) => "Top level of the nearest VOR page",
                Some(NEAREST_FREQUENCIES) => "Top level of the nearest frequencies page",
                Some(AIRSPACES) => "Top level of the nearest airspaces page",
                Some(FLIGHT_PLAN) => "Top level of the active flight plan page",
                // Their requirements name no level, for each has this one alone.
                Some(
                    SETUP | RECEIVERS | STATUS | AIRPORT | INTERSECTION | NDB | VOR | VRP | TRIP
                    | CATALOGUE | STORED | USER_POINTS | CHECKLISTS | TRAFFIC_MAP | TERRAIN_SVS
                    | VERSIONS,
                ) => {
                    return text.is_empty();
                }
                Some(_) => return false,
            };
            says(text, level)
        }
        (TOP, _) => {
            let top = says(text, "Top level") || says(text, "top level");
            top && !text.contains("map page") && reversion == (key.page == Some(REVERSION))
        }
        (level, on) => {
            says(text, &format!("{level} level"))
                || on == Some(Display::Flight) && says(text, "Every sublevel of the flight display")
        }
    }
}

/// Whether `text` lists these words, and no others, after "cycles".
fn cycles(text: &str, words: &str) -> bool {
    let plain = plain(text);
    let Some((_, list)) = plain.split_once("cycles ") else {
        return false;
    };
    let mut parts = list.split('(');
    let first = parts.next().unwrap().to_string();
    let list = parts.fold(first, |list, part| list + part.split_once(')').unwrap().1);
    let listed: Vec<_> = list.split([';', '.']).next().unwrap().split(", ").collect();
    let words: Vec<_> = words.split('/').collect();
    let same = |(part, word): (&&str, &&str)| {
        let before = part.trim_end().strip_suffix(word);
        before.is_some_and(|before| !before.ends_with(char::is_alphanumeric))
    };
    listed.len() == words.len() && listed.iter().zip(&words).all(same)
}

/// Asks of every key that one of its requirements, in our wording, does what `says` wants.
fn one_requirement(says: impl Fn(&str, &Key<'_>) -> bool, what: &str) {
    let (table, words) = (rows(), Words::read());
    for key in all() {
        let rows = cited(&key, &table);
        let texts: Vec<_> = rows.iter().map(|row| words.ours(&row.text)).collect();
        let said = texts.iter().any(|text| says(text, &key));
        assert!(said, "{}: no {what} in {texts:#?}", place(&key));
    }
}

#[test]
fn a_cited_requirement_puts_the_label_in_this_slot_of_this_level() {
    let puts = |text: &str, key: &Key<'_>| {
        // A list of labels in quotes, each with its slot behind it, is not to be read without the quotes.
        let is_list = !text.contains(" level") && says_level("", key) && says_slot(text, key);
        let mut clauses = clauses(text).into_iter();
        is_list || clauses.any(|(of, clause)| says_level(&of, key) && says_slot(&clause, key))
    };
    one_requirement(puts, "label with this slot and level");
}

#[test]
fn a_cited_requirement_lists_the_choices_in_their_order() {
    let lists = |text: &str, key: &Key<'_>| match key.kind {
        Kind::Choice(words) => cycles(text, words),
        _ => true,
    };
    one_requirement(lists, "list of these choices");
}

/// The other way round: a key that steps through choices is no other kind of key.
#[test]
fn a_key_whose_requirement_cycles_has_choices() {
    let (table, words) = (rows(), Words::read());
    for key in all() {
        for row in cited(&key, &table) {
            let mut clauses = clauses(&words.ours(&row.text)).into_iter();
            let steps = clauses.any(|(_, clause)| {
                let slots = slots(&clause, key.label);
                clause.contains("cycles ") && (slots.is_empty() || slots.contains(&key.slot))
            });
            let choice = matches!(key.kind, Kind::Choice(_));
            assert!(choice || !steps, "{}: {}", place(&key), row.text);
        }
    }
}

/// The places as the requirement with the list of the bars calls them.
fn list_place(key: &Key<'_>) -> &'static str {
    match (key.display, key.page) {
        (None, _) => "Both displays",
        (Some(Display::Flight), _) => "Flight display",
        (Some(Display::MultiFunction), Some(NAVIGATION_MAP)) => "Navigation map page",
        (Some(Display::MultiFunction), Some(TRIP)) => "Trip planning page",
        (Some(Display::MultiFunction), Some(SETUP)) => "Setup pages",
        (Some(Display::MultiFunction), Some(RECEIVERS)) => "GPS status page",
        (Some(Display::MultiFunction), Some(STATUS)) => "System status page",
        (Some(Display::MultiFunction), Some(FLIGHT_PLAN)) => "Active flight plan page",
        (Some(Display::MultiFunction), Some(TRAFFIC_MAP)) => "Traffic map page",
        (Some(Display::MultiFunction), Some(TERRAIN_SVS)) => "Terrain-SVS page",
        _ => panic!("no name for {}", place(key)),
    }
}

/// The whole list stands in one requirement, so a key that wrongly has a bar is seen there too.
///
/// [2: SYS-433]
#[test]
fn the_keys_with_a_bar_are_those_of_the_requirement() {
    let (table, words) = (rows(), Words::read());
    let row = &table[&rows::ids::row_id("2", "SYS-433").unwrap()];
    let text = words.ours(&row.text);
    let mut listed = Vec::new();
    for sentence in text.trim_end_matches('.').split(". ").skip(1) {
        let (place, levels) = sentence.split_once(": ").unwrap();
        for part in levels.split("; ") {
            let (level, labels) = part.split_once(" level ").unwrap();
            listed.extend(labels.split(", ").map(|label| (place, level, label)));
        }
    }
    let all = all();
    let bars = all.iter().filter(|key| key.bar);
    let mut held: Vec<_> = bars
        .map(|key| (list_place(key), key.level.unwrap(), key.label))
        .collect();
    held.sort_unstable();
    listed.sort_unstable();
    assert_eq!(held, listed);
}

#[test]
fn no_cited_requirement_gives_the_key_another_slot() {
    let (table, words) = (rows(), Words::read());
    for key in all() {
        for row in cited(&key, &table) {
            let slots = slots(&words.ours(&row.text), key.label);
            let same = slots.is_empty() || slots.contains(&key.slot);
            assert!(same, "{}: {slots:?} in {}", place(&key), row.text);
        }
    }
}

/// A requirement that is cited names the key, by its label or by one it has for a time.
#[test]
fn each_cited_requirement_names_the_key() {
    let (table, words) = (rows(), Words::read());
    for key in all() {
        for row in cited(&key, &table) {
            let text = plain(&words.ours(&row.text));
            let digit = key.label.parse::<u8>().is_ok();
            let named =
                names_of(&key).any(|name| says(&text, name)) || digit && text.contains("ode");
            assert!(named, "{}: {}", place(&key), row.text);
        }
    }
}

/// Every number of a slot in a cited requirement: behind its word, in brackets by itself, or behind
/// a label in quotes.
fn all_slots(text: &str) -> BTreeSet<u8> {
    let mut slots = BTreeSet::new();
    for word in ["slot ", " key ", "(", "` "] {
        let after = text
            .match_indices(word)
            .map(|(at, _)| &text[at..][word.len()..]);
        let slot = after.filter(|after| word != "(" || alone(after));
        slots.extend(slot.filter_map(number));
    }
    if text.contains("(slots 1 to 8)") {
        slots.extend(1..=8);
    }
    slots
}

#[test]
fn every_slot_of_a_cited_requirement_has_its_key() {
    let (table, words) = (rows(), Words::read());
    let mut held = BTreeMap::<&str, BTreeSet<u8>>::new();
    let all = all();
    for key in &all {
        for id in key.rows.split(' ') {
            held.entry(id).or_default().insert(key.slot);
        }
    }
    for (id, slots) in held {
        let row = &table[&rows::ids::row_id("2", id).unwrap()];
        let named = all_slots(&words.ours(&row.text));
        let open: Vec<_> = named.difference(&slots).collect();
        assert!(open.is_empty(), "{id}: no key in {open:?}: {}", row.text);
    }
}
