// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::format;
use std::vec::Vec;

use super::*;

const HEAD: &str = "row\tkind\ttext\tdetail\tneeds";

#[test]
fn a_line_becomes_an_alert() {
    let text = format!("{HEAD}\nANN-001\tmessage\tA\tB c.\t-\nANN-002\tsafe\tD\t-\tE\n");
    let read: Vec<_> = read(&text).unwrap().map(Result::unwrap).collect();
    let message = Alert {
        row: "ANN-001",
        kind: Kind::Message,
        text: "A",
        detail: Some("B c."),
        needs: None,
    };
    let safe = Alert {
        row: "ANN-002",
        kind: Kind::Safe,
        text: "D",
        detail: None,
        needs: Some("E"),
    };
    assert_eq!(read, [message, safe]);
}

#[test]
fn what_is_wrong_comes_with_its_line() {
    let text = format!("{HEAD}\nANN-001\talarm\tA\t-\t-\nANN-001\tsafe\tA\n");
    let read: Vec<_> = read(&text).unwrap().map(Result::unwrap_err).collect();
    let cells = AlertsError::Table(TableError::OtherCells { line: 3 });
    assert_eq!(read, [AlertsError::NoKind { line: 2 }, cells]);
}
