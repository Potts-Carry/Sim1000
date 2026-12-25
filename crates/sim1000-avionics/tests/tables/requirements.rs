// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use rows::table::{Table, parse};

/// The top of the repository.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn read(file: &str) -> String {
    let path = root().join(file);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Every row of the requirements.
pub fn rows() -> Table {
    let file = "requirements/requirements.md";
    let (mut table, mut findings) = (Table::new(), Vec::new());
    parse("2", Path::new(file), &read(file), &mut table, &mut findings).unwrap();
    assert_eq!(findings, []);
    table
}

/// Each row with the option under whose heading it stands, in the words of the heading.
fn placed(text: &str) -> BTreeMap<String, Option<String>> {
    let (mut options, mut heading) = (false, None);
    let mut out = BTreeMap::new();
    for line in text.lines() {
        if let Some(part) = line.strip_prefix("## ") {
            (options, heading) = (part == "Options", None);
        } else if let Some(option) = line.strip_prefix("### ").filter(|_| options) {
            heading = Some(option.to_lowercase());
        } else if let Some((id, _)) = line.strip_prefix("| ").and_then(|row| row.split_once(' ')) {
            out.insert(format!("2: {id}"), heading.clone());
        }
    }
    out
}

#[test]
fn a_row_needs_the_option_under_which_it_stands() {
    let placed = placed(&read("requirements/requirements.md"));
    let mut found = BTreeSet::new();
    for (id, row) in rows() {
        let id = format!("{id}");
        let option = row.gear.strip_prefix("opt: ").map(str::to_lowercase);
        assert_eq!(option, placed[&id], "{id}");
        found.extend(option);
    }
    assert!(found.len() > 20, "{found:?}");
}

#[test]
fn no_row_sends_the_reader_to_papers_that_are_not_here() {
    for (id, row) in rows() {
        for elsewhere in ["open point", "first deck"] {
            assert!(!row.text.contains(elsewhere), "{id}");
        }
    }
}
