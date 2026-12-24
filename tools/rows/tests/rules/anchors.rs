// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use rows::Finding;

use crate::fixture::{Fixture, TABLE, row};

#[test]
fn a_row_may_not_cite_a_place_the_originals_lack() {
    let fixture = Fixture::new("unknown_anchor");
    fixture.write("table.md", TABLE.replace("1a#s1, ", "1a#s9, "));
    let findings = fixture.findings();
    assert!(
        matches!(findings.as_slice(), [Finding::UnknownAnchor { place, row: r, cited }]
            if *r == row(2) && place.line == 4 && cited == "1a#s9"),
        "{findings:?}"
    );
}

#[test]
fn a_row_may_not_lack_a_source() {
    let fixture = Fixture::new("no_source");
    fixture.write("table.md", TABLE.replace("| 1a#s1 |", "|  |"));
    let findings = fixture.findings();
    assert!(
        matches!(findings.as_slice(), [Finding::NoSource { row: r, .. }] if *r == row(1)),
        "{findings:?}"
    );
}

#[test]
fn a_table_without_the_column_has_no_sources() {
    let fixture = Fixture::new("no_source_column");
    let table = TABLE.replace("| source |", "| origin |");
    fixture.write("table.md", table);
    let findings = fixture.findings();
    assert!(
        matches!(
            findings.as_slice(),
            [Finding::NoSource { .. }, Finding::NoSource { .. }]
        ),
        "{findings:?}"
    );
}
