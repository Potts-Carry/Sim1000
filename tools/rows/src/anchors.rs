// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Whether every row says where an original has it, at a place that exists there.
use std::collections::BTreeSet;

use crate::finding::Finding;
use crate::table::Table;

/// Compares column `source` with the list in `text`, one `document#anchor` on a line.
pub fn check(text: &str, table: &Table) -> Vec<Finding> {
    let known: BTreeSet<&str> = text.lines().map(str::trim).collect();
    let mut findings = Vec::new();
    for (row, entry) in table {
        let (place, row) = (&entry.place, row);
        if entry.source.is_empty() {
            findings.push(Finding::NoSource {
                place: place.clone(),
                row: row.clone(),
            });
            continue;
        }
        let cited = entry.source.split(',').map(str::trim);
        findings.extend(
            cited
                .filter(|cited| cited.is_empty() || !known.contains(cited))
                .map(|cited| Finding::UnknownAnchor {
                    place: place.clone(),
                    row: row.clone(),
                    cited: cited.into(),
                }),
        );
    }
    findings
}
