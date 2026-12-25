// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::format;
use std::vec::Vec;

use super::*;

const HEAD: &str = "rows\tdisplay\tpage\tlevel\tslot\tlabel\tkind\tto\tchoices\tbar\tneeds";

#[test]
fn a_line_becomes_a_key() {
    let lines = "SYS-001 SYS-002\tMFD\tP\tA\t12\tB\tchoice\t-\tOff/On\tbar\tDME\n\
                 SYS-003\t-\t-\t-\t1\tC\tdo\t-\t-\t-\t-\n";
    let text = format!("{HEAD}\n{lines}");
    let read: Vec<_> = read(&text).unwrap().map(Result::unwrap).collect();
    let key = Key {
        rows: "SYS-001 SYS-002",
        display: Some(Display::MultiFunction),
        page: Some("P"),
        level: Some("A"),
        slot: 12,
        label: "B",
        kind: Kind::Choice("Off/On"),
        bar: true,
        needs: Some("DME"),
    };
    let anywhere = Key {
        rows: "SYS-003",
        display: None,
        page: None,
        level: None,
        slot: 1,
        label: "C",
        kind: Kind::Do,
        bar: false,
        needs: None,
    };
    assert_eq!(read, [key, anywhere]);
}

#[test]
fn a_key_is_where_nothing_it_names_is_different() {
    let text = format!("{HEAD}\nSYS-001\tMFD\tP\tA\t1\tB\tdo\t-\t-\t-\t-\n");
    let key = read(&text).unwrap().next().unwrap().unwrap();
    assert!(key.is_on(Display::MultiFunction, "P", "A"));
    assert!(!key.is_on(Display::Flight, "P", "A"));
    assert!(!key.is_on(Display::MultiFunction, "Q", "A"));
    assert!(!key.is_on(Display::MultiFunction, "P", "B"));
    let anywhere = Key {
        display: None,
        page: None,
        level: None,
        ..key
    };
    assert!(anywhere.is_on(Display::Flight, "Q", "B"));
}

#[test]
fn a_slot_is_a_plain_number() {
    assert_eq!(slot("1"), Some(1));
    assert_eq!(slot("12"), Some(12));
    for other in ["0", "13", "+9", "01", "-1", "", " 1", "256"] {
        assert_eq!(slot(other), None, "{other}");
    }
}

#[test]
fn a_kind_goes_only_with_its_own_columns() {
    let some = [
        (["switch", "-", "-"], Kind::Switch),
        (["choice", "-", "A/B"], Kind::Choice("A/B")),
        (["level", "A", "-"], Kind::Level("A")),
        (["do", "-", "-"], Kind::Do),
    ];
    for ([name, to, choices], expected) in some {
        assert_eq!(kind(name, to, choices), Some(expected));
    }
    let none = [
        ["Switch", "-", "-"],
        ["switch", "A", "-"],
        ["choice", "-", "-"],
        ["choice", "-", "A"],
        ["choice", "-", "A//B"],
        ["choice", "-", "A/B/"],
        ["choice", "A", "A/B"],
        ["level", "-", "-"],
        ["level", "A", "A/B"],
        ["do", "Back", "-"],
    ];
    for [name, to, choices] in none {
        assert_eq!(kind(name, to, choices), None, "{name} {to} {choices}");
    }
}

#[test]
fn a_switch_has_a_bar_and_a_choice_or_a_level_may() {
    assert_eq!(bar("bar", Kind::Switch), Some(true));
    assert_eq!(bar("-", Kind::Switch), None);
    assert_eq!(bar("bar", Kind::Do), None);
    assert_eq!(bar("-", Kind::Do), Some(false));
    for kind in [Kind::Choice("A/B"), Kind::Level("A")] {
        assert_eq!(bar("bar", kind), Some(true));
        assert_eq!(bar("-", kind), Some(false));
        assert_eq!(bar("Bar", kind), None);
    }
}

#[test]
fn what_is_wrong_comes_with_its_line() {
    let lines = [
        "SYS-001\tpfd\t-\tTop\t1\tA\tdo\t-\t-\t-\t-",
        "SYS-001\tPFD\t-\tTop\t0\tA\tdo\t-\t-\t-\t-",
        "SYS-001\tPFD\t-\tTop\t13\tA\tdo\t-\t-\t-\t-",
        "SYS-001\tPFD\t-\tTop\t1\tA\tpress\t-\t-\t-\t-",
        "SYS-001\tPFD\t-\tTop\t1\tA\tswitch\t-\t-\t-\t-",
        "SYS-001\tPFD\tTop",
    ];
    let text = format!("{HEAD}\n{}\n", lines.join("\n"));
    let read: Vec<_> = read(&text).unwrap().map(Result::unwrap_err).collect();
    let expected = [
        SoftkeysError::NoDisplay { line: 2 },
        SoftkeysError::NoSlot { line: 3 },
        SoftkeysError::NoSlot { line: 4 },
        SoftkeysError::NoKind { line: 5 },
        SoftkeysError::NoBar { line: 6 },
        TableError::OtherCells { line: 7 }.into(),
    ];
    assert_eq!(read, expected);
    let columns = super::read("rows\tdisplay\n").map(|_| ()).unwrap_err();
    assert_eq!(columns, TableError::OtherColumns { line: 1 }.into());
}
