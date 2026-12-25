// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::format;
use std::vec::Vec;

use super::*;

const HEAD: &str = "rows\tgroup\tpage\ttitle\tsoftkey\tsource\tneeds";

#[test]
fn a_line_becomes_a_title() {
    let text = format!("{HEAD}\nSYS-001 SYS-002\tAux\tA\tB\tInfo\t-\t-\n");
    let read: Vec<_> = read(&text).unwrap().map(Result::unwrap).collect();
    let title = Title {
        rows: "SYS-001 SYS-002",
        group: Group::Auxiliary,
        page: "A",
        title: "B",
        softkey: Some("Info"),
        source: None,
        needs: None,
    };
    assert_eq!(read, [title]);
}

#[test]
fn what_is_wrong_comes_with_its_line() {
    let text = format!("{HEAD}\nSYS-001\taux\tA\tA\t-\t-\t-\nSYS-001\tAux\tA\n");
    let read: Vec<_> = read(&text).unwrap().map(Result::unwrap_err).collect();
    let cells = PagesError::Table(TableError::OtherCells { line: 3 });
    assert_eq!(read, [PagesError::NoGroup { line: 2 }, cells]);
    let columns = super::read("rows\tgroup\n").map(|_| ()).unwrap_err();
    assert_eq!(columns, TableError::OtherColumns { line: 1 }.into());
}
