// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

/// What a unit has sent after these lines, with a line feed behind each.
fn after(lines: &[&str]) -> Checklist {
    let mut list = Checklist::new();
    for line in lines {
        list.note(&What::Bytes(format!("{line}\n").into_bytes()));
        list.note(&What::Line((*line).to_string()));
    }
    list
}

/// The lines of the report below this heading.
fn below(list: &Checklist, heading: &str) -> Vec<String> {
    let report = list.to_string();
    let mut lines = report.lines().skip_while(|line| !line.contains(heading));
    assert!(lines.next().is_some(), "{heading:?} is not in {report}");
    let names = lines.take_while(|line| line.starts_with("    "));
    names.map(|name| name.trim().to_string()).collect()
}

#[test]
fn each_name_stands_where_its_form_belongs() {
    let list = after(&[
        "BTN_ENT=1",
        "BTN_ENT=0",
        "BTN_CLR=1",
        "BTN_FMS",
        "ENC_HDG_UP",
        "ENC_HDG_UP",
        "ENC_BARO_DN=1",
        "#1.2.3",
    ]);
    assert_eq!(list.heard(), 5);
    assert_eq!(below(&list, "as often as released"), ["BTN_ENT"]);
    assert_eq!(below(&list, "too many"), ["BTN_CLR"]);
    assert_eq!(below(&list, "neither pressed nor released"), ["BTN_FMS"]);
    assert_eq!(below(&list, "rings that turned"), ["ENC_HDG_UP"]);
    assert_eq!(below(&list, "rings that say"), ["ENC_BARO_DN"]);
    assert_eq!(below(&list, "of itself"), ["#1.2.3"]);
    let [display, audio] = list.missing();
    assert_eq!(display.len() + audio.len(), NAMES.len() - 5);
    assert!(display.contains(&"BTN_SOFT_1") && !display.contains(&"BTN_ENT"));
    assert_eq!(audio.len(), 10);
}

#[test]
fn it_says_how_the_lines_end() {
    let mut list = Checklist::new();
    // The end of a line can come in two pieces.
    for bytes in ["A\n", "B\r", "\nC\r\nD\rE\r", "F\n"] {
        list.note(&What::Bytes(bytes.as_bytes().to_vec()));
    }
    let ends = Ends {
        line_feed: 2,
        carriage_return: 2,
        both: 2,
    };
    assert_eq!(list.ends, ends);
}

#[test]
fn what_is_not_known_is_kept_once() {
    let mut list = Checklist::new();
    for _ in 0..2 {
        list.note(&What::Unknown("BTN_NEW=1".to_string()));
        list.note(&What::Garbled);
    }
    assert_eq!(below(&list, "not known"), ["BTN_NEW=1"]);
    assert!(list.to_string().contains("could not be read: 2"));
}
