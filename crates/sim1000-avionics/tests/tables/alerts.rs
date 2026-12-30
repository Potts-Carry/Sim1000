// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::collections::{BTreeMap, BTreeSet};

use rows::table::Row;
use sim1000_avionics::alerts::{Alert, Kind, alerts};
use sim1000_avionics::voices::{Saying, voices};

use crate::requirements::rows;
use crate::words::{Words, quoted};

/// How the originals write what is filled in, and the name we give it.
const FILLED_IN: [(&str, &str); 9] = [
    ("[1, 2]", "{unit}"),
    ("[1-2]", "{unit}"),
    ("[LOC ID]", "{station}"),
    ("[CRS]", "{course}"),
    ("[LRU name]", "{name}"),
    ("[key name]", "{key}"),
    ("[xxxx]", "{waypoint}"),
    ("[#]", "{number}"),
    ("<message>", "{text}"),
];

/// What the voice says when the autopilot engages by itself is no alert, and stands with the autopilot.
const ENGAGING: &str = "ESP-011";

/// The requirements about alerts and messages, by their number.
fn stated() -> BTreeMap<String, Row> {
    let named = |(id, row)| (format!("{id}"), row);
    let rows = rows().into_iter().map(named);
    let short = |(id, row): (String, Row)| Some((id.strip_prefix("2: ")?.to_string(), row));
    let rows = rows.filter_map(short);
    rows.filter(|(id, _)| id.starts_with("ANN-") || id == ENGAGING)
        .collect()
}

fn all() -> Vec<Alert<'static>> {
    alerts().unwrap().map(Result::unwrap).collect()
}

/// The kind that the words before the quoted text name.
fn kind(before: &str) -> Option<Kind> {
    match before {
        "Warning " => Some(Kind::Warning),
        "Caution " => Some(Kind::Caution),
        "Advisory " => Some(Kind::Advisory),
        "Safe annunciation " => Some(Kind::Safe),
        "System message " => Some(Kind::Message),
        "Standby instrument message " => Some(Kind::Standby),
        _ => None,
    }
}

/// The text that a requirement states first, and its kind.
fn first_text(row: &Row) -> Option<(Kind, &str)> {
    let shown = quoted(&row.text).first().copied()?;
    let (before, _) = row.text.split_once(shown)?;
    Some((kind(before.trim_end_matches('\''))?, shown))
}

/// The requirements about alerts that state no text of one, from the first to the last of a row.
const RULES: [(u16, u16); 6] = [
    (1, 27),
    (45, 46),
    (59, 62),
    (330, 330),
    (332, 345),
    (350, 357),
];

#[test]
fn a_requirement_that_states_no_text_is_a_rule_or_about_the_voice() {
    let stated = stated();
    let other = stated.iter().filter(|(_, row)| first_text(row).is_none());
    let rules: Vec<_> = other
        .filter(|(id, row)| *id != ENGAGING && !row.text.starts_with("Voice"))
        .map(|(id, _)| id.clone())
        .collect();
    let known = RULES.into_iter().flat_map(|(first, last)| first..=last);
    let known: Vec<_> = known.map(|number| format!("ANN-{number:03}")).collect();
    assert_eq!(rules, known);
}

#[test]
fn the_table_holds_each_text_that_a_requirement_states_and_no_other() {
    let words = Words::read();
    let mut expected = Vec::new();
    for (id, row) in stated() {
        let Some((kind, shown)) = first_text(&row) else {
            continue;
        };
        let ours = FILLED_IN
            .iter()
            .fold(words.ours(shown), |text, (printed, name)| {
                text.replace(printed, name)
            });
        let (text, detail) = match ours.split_once('–') {
            Some((head, detail)) if kind == Kind::Message => {
                (head.trim().to_string(), Some(detail.trim().to_string()))
            }
            _ => (ours, None),
        };
        let needs = row.gear.strip_prefix("opt: ").map(str::to_string);
        expected.push((id, kind, text, detail, needs));
    }
    let owned = |alert: Alert<'_>| {
        let detail = alert.detail.map(str::to_string);
        let needs = alert.needs.map(str::to_string);
        let text = alert.text.to_string();
        (alert.row.to_string(), alert.kind, text, detail, needs)
    };
    let mut held: Vec<_> = all().into_iter().map(owned).collect();
    held.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    for (held, expected) in held.iter().zip(&expected) {
        assert_eq!(held, expected);
    }
    assert_eq!(held.len(), expected.len());
}

/// The table takes the first text of a requirement, so another one would be left out unseen.
#[test]
fn a_requirement_that_states_a_text_quotes_no_other() {
    let stated = stated();
    let others = stated
        .iter()
        .filter(|(_, row)| first_text(row).is_some() && quoted(&row.text).len() > 1);
    let others: Vec<_> = others.map(|(id, _)| id.as_str()).collect();
    // It quotes a misprint inside its own text.
    assert_eq!(others, ["ANN-288"]);
}

#[test]
fn only_system_messages_have_a_sentence_after_the_head() {
    for alert in all() {
        let message = alert.kind == Kind::Message;
        assert_eq!(alert.detail.is_some(), message, "{}", alert.row);
    }
}

#[test]
fn the_sound_of_a_crew_alert_follows_from_its_level() {
    let stated = stated();
    for alert in all() {
        let sound = match alert.kind {
            Kind::Warning => "repeating chime",
            Kind::Caution => "single chime",
            Kind::Advisory | Kind::Safe => "no sound",
            Kind::Message | Kind::Standby => continue,
        };
        let text = &stated[alert.row].text;
        assert!(text.contains(sound), "{}: {text}", alert.row);
    }
}

#[test]
fn what_is_filled_in_has_a_name_we_know() {
    let known: BTreeSet<_> = FILLED_IN.iter().map(|(_, name)| *name).collect();
    for alert in all() {
        let text = format!("{} {}", alert.text, alert.detail.unwrap_or_default());
        let left = known.iter().fold(text, |text, name| text.replace(name, ""));
        assert!(!left.contains(['{', '}', '[', ']', '<', '>']), "{left}");
    }
}

#[test]
fn the_voice_says_what_a_requirement_states() {
    let stated = stated();
    let voices: Vec<_> = voices().unwrap().map(Result::unwrap).collect();
    for voice in &voices {
        let needs = stated[voice.row].gear.strip_prefix("opt: ");
        assert_eq!(voice.needs, needs, "{}", voice.words);
    }
    let said: BTreeSet<_> = voices
        .iter()
        .map(|voice| (voice.row, voice.words))
        .collect();
    assert_eq!(said.len(), voices.len(), "a saying stands twice");
    let minimums = ("ANN-048", Saying::Minimums.words());
    assert!(said.contains(&minimums), "{minimums:?}");
    // The one that belongs to the stability protection stands with that.
    let engages = ("ESP-011", Saying::EngagingAutopilot.words());
    assert!(quoted(&stated[engages.0].text).contains(&engages.1));
    assert!(said.contains(&engages) && said.contains(&("ANN-047", Saying::Airspeed.words())));
    let mut from_quotes = BTreeSet::new();
    for (id, row) in &stated {
        if row.text.starts_with("Voice") {
            assert!(!quoted(&row.text).is_empty(), "{id}: {}", row.text);
            from_quotes.extend(
                quoted(&row.text)
                    .into_iter()
                    .map(|words| (id.as_str(), words)),
            );
        }
    }
    assert!(from_quotes.is_subset(&said), "{from_quotes:?}");
    // Two requirements state a row of numbers by its first and last.
    let between: BTreeSet<_> = said.difference(&from_quotes).copied().collect();
    let hours = [
        "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten", "Eleven",
    ];
    let hours = hours.map(|number| ("ANN-056", format!("{number} o'clock")));
    let miles = [
        "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine",
    ];
    let miles = miles.map(|number| ("ANN-058", format!("{number} Miles")));
    let numbers: BTreeSet<_> = hours
        .iter()
        .chain(&miles)
        .map(|(id, words)| (*id, words.as_str()))
        .chain([engages])
        .collect();
    assert_eq!(between, numbers);
}
