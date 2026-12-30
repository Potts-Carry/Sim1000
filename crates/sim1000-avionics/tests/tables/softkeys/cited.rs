// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! That each requirement which names a key is cited.
use std::collections::BTreeSet;

use rows::ids::row_id;
use sim1000_avionics::pages::titles;
use sim1000_avionics::softkeys::{Key, Kind};

use super::{all, names};
use crate::requirements::rows;
use crate::words::Words;

/// Whether `text` says `words` by themselves: no letter or digit touches them, and a quote stands
/// on both sides or on none.
fn says(text: &str, words: &str) -> bool {
    text.match_indices(words).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at..][words.len()..].chars().next();
        let part = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
        let quote = |c: Option<char>| c.filter(|c| ['\'', '"', '`'].contains(c));
        !part(before) && !part(after) && quote(before) == quote(after)
    })
}

/// A name in each way the requirements write one.
fn written(name: &str) -> [String; 4] {
    ["", "'", "\"", "`"].map(|quote| format!("{quote}{name}{quote}"))
}

/// Whether a requirement says that its keys are those of another page.
fn on_another_page(text: &str) -> bool {
    let mut titles = titles().unwrap().map(Result::unwrap);
    let title = titles.any(|title| {
        let shown = format!("{} - {}", title.group.name(), title.title);
        text.contains(&shown) && !text.contains("Map - Navigation Map")
    });
    // The keys of the weather page come with the source of the weather in brackets.
    let weather = ["(satellite radio", "(satellite telephone", "(broadcast"];
    let page = [" on the ", " of the "].iter().any(|the| {
        text.split(the).skip(1).any(|after| {
            let phrase = after.split([',', ':', ';', '.', ')']).next().unwrap();
            let mut near = phrase.split(' ').take(4);
            let own = ["map page", "navigation map page"]
                .iter()
                .any(|own| after.starts_with(own));
            !own && near.any(|word| word.starts_with("page"))
        })
    });
    title || page || weather.iter().any(|source| text.contains(source))
}

/// Whether a requirement names a key of the table: by the name of a level, by a label beside the
/// word softkey, or by the way that leads to the key.
fn names_a_key(text: &str, all: &[Key<'_>], levels: &BTreeSet<&str>) -> bool {
    let text = text.replace("Softkey", "softkey");
    let way = text.replace(" softkey", "").replace(", then ", ", ");
    let level = |level: &str| {
        let mut names = written(level).into_iter();
        text.contains(" level") && names.any(|name| says(&text, &format!("{name} level")))
    };
    let key = |key: &Key<'_>| {
        let mut labels = written(key.label).into_iter();
        let near = text.contains("softkey") && text.contains(key.label);
        near && labels.any(|label| {
            says(&text, &format!("{label} softkey"))
                || says(&text, &format!("softkey {label}"))
                || says(&text, &format!("softkeys {label}"))
        })
    };
    let leads = |from: &Key<'_>| {
        let opened = all
            .iter()
            .filter(|key| from.kind == Kind::Level(from.label) && key.level == Some(from.label));
        way.contains(from.label)
            && opened.into_iter().any(|key| {
                let mut pairs = written(from.label).into_iter().zip(written(key.label));
                pairs.any(|(from, to)| says(&way, &format!("{from}, {to}")))
            })
    };
    levels.iter().any(|name| level(name)) || all.iter().any(|one| key(one) || leads(one))
}

#[test]
fn a_requirement_names_a_key_in_one_of_three_ways() {
    let (all, levels) = (all(), names());
    let names = |text| !on_another_page(text) && names_a_key(text, &all, &levels);
    assert!(names("`Map Opt` level: anything"));
    assert!(names("The Nearest softkey, or 'TMR/REF'"));
    assert!(names("Softkeys `DP` and `STAR`"));
    assert!(names("Traffic: \"Map Opt\", then \"Traffic\""));
    assert!(names("Traffic: Map/HSI softkey, Layout softkey"));
    assert!(!names(
        "The traffic map has a wind arrow, and Back is a word"
    ));
    assert!(!names("Softkey `Go Back`, or `Info 2` softkey"));
    assert!(!names("Softkey `DP` on `FPL - Active Flight Plan`"));
    assert!(!names("Softkey `Charts` on the page"));
    assert!(!names("Softkey \"Wind\" (broadcast, level 2)"));
}

/// Requirements that name a key of another page without a word that says so, and the list of the keys
/// with a bar, which is for all of them.
const NOT_CITED: [&str; 15] = [
    "ADD-140", // IFR/VFR Charts
    "ADD-153", // Contacts
    "ADD-154", // Contacts
    "ADD-195", // Text Messaging
    "ASP-014", // Nearest Airspaces
    "ASP-021", // Nearest Airspaces
    "FPL-177", // the preview of a pending flight plan
    "FPL-178", // the preview of a pending flight plan
    "SYS-274", // Airport Information
    "SYS-433", // the list
    "TFC-023", // optional Mode S traffic service Operate softkey
    "TFC-101", // optional active traffic unit / Terrain-SVS Test softkey
    "WPT-026", // Airport Information
    "WXR-154", // Weather Data Link
    "WXR-156", // Weather Data Link
];

#[test]
fn every_requirement_that_names_a_key_is_cited() {
    let (table, words, all, levels) = (rows(), Words::read(), all(), names());
    let cited: BTreeSet<_> = all.iter().flat_map(|key| key.rows.split(' ')).collect();
    let cited: BTreeSet<_> = cited.iter().map(|id| row_id("2", id).unwrap()).collect();
    let named = table.iter().filter(|(_, row)| {
        let text = words.ours(&row.text);
        names_a_key(&text, &all, &levels) && !on_another_page(&text)
    });
    let missing: BTreeSet<_> = named.map(|(id, _)| id.clone()).collect();
    let missing: Vec<_> = missing.difference(&cited).cloned().collect();
    let other = NOT_CITED.map(|id| row_id("2", id).unwrap());
    assert_eq!(missing, other);
}
