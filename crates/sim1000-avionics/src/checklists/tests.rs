// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::fmt::Write as _;
use std::format;
use std::string::String;
use std::vec::Vec;

use super::*;

/// Three groups of which the second is for an emergency, five lists and eight items.
const TEXT: &str = "\u{feff}# A remark.
[Normal]
= One
  Alpha|On
Beta

= Two\r
Gamma | Off
[!Emergency]
= Fire
Delta | Pull
Epsilon | Push
= Smoke
Zeta | Out
# = No list
[Other]
= Three
Eta | Up
Theta | Down
";

pub(crate) fn some() -> Checklists {
    Checklists::read(TEXT).unwrap()
}

/// One group with lists of so many items each.
pub(crate) fn of(lists: &[usize]) -> Checklists {
    let mut text = String::from("[Only]\n");
    for items in lists {
        writeln!(text, "= {items}").unwrap();
        for item in 0..*items {
            writeln!(text, "{item} | Do").unwrap();
        }
    }
    Checklists::read(&text).unwrap()
}

fn names<'a>(all: impl IntoIterator<Item = &'a Title>) -> Vec<&'a str> {
    all.into_iter().map(Name::as_str).collect()
}

/// [2: ADD-309 normal]
#[test]
fn a_file_has_groups_of_lists_of_items() {
    let all = some();
    let groups = names(all.groups().iter().map(|group| &group.name));
    assert_eq!(groups, ["Normal", "Emergency", "Other"]);
    let lists = names(all.lists().iter().map(|list| &list.name));
    assert_eq!(lists, ["One", "Two", "Fire", "Smoke", "Three"]);
    let of_groups: Vec<_> = (0..4).map(|group| all.lists_of(group)).collect();
    assert_eq!(of_groups, [0..2, 2..4, 4..5, 5..5]);
    let of_lists: Vec<_> = (0..6).map(|list| all.items_of(list)).collect();
    assert_eq!(of_lists, [0..2, 2..3, 3..5, 5..6, 6..8, 8..8]);
    let groups: Vec<_> = (0..5).map(|list| all.group_of(list).unwrap()).collect();
    assert_eq!(groups, [0, 0, 1, 1, 2]);
    let items: Vec<_> = (0..9).map_while(|place| all.item(place)).collect();
    let items: Vec<_> = items
        .iter()
        .map(|item| (item.what.as_str(), item.response.as_str()))
        .collect();
    assert_eq!(items.len(), 8);
    assert_eq!(
        items[..3],
        [("Alpha", "On"), ("Beta", ""), ("Gamma", "Off")]
    );
}

/// [2: ADD-310]
#[test]
fn what_comes_next_is_never_in_the_group_for_an_emergency() {
    let all = some();
    let next: Vec<_> = (0..6).map(|list| all.next(list)).collect();
    assert_eq!(next, [Some(1), Some(4), Some(3), None, None, None]);
    assert_eq!(all.emergency(), Some(2));
    let are: Vec<_> = (0..5).map(|list| all.is_emergency(list)).collect();
    assert_eq!(are, [false, false, true, true, false]);

    let all = of(&[1, 1]);
    assert_eq!((all.next(0), all.next(1)), (Some(1), None));
    assert_eq!(all.emergency(), None);
}

/// A blank beside the mark is easily written, and without the mark nobody would find the lists for an emergency.
///
/// [2: ADD-309 normal]
#[test]
fn blanks_around_the_mark_of_an_emergency_change_nothing() {
    for head in ["[!E]", "[ !E]", "[! E]", " [ ! E ] "] {
        let all = Checklists::read(&format!("[A]\n= B\nC\n{head}\n= F\nG")).unwrap();
        assert_eq!(all.emergency(), Some(1), "{head:?}");
        assert_eq!(all.groups()[1].name, "E", "{head:?}");
    }
}

/// [2: ADD-309 failure]
#[test]
fn a_file_that_is_wrong_in_one_line_has_nothing_and_says_which() {
    use Wrong::{
        EmptyGroup, EmptyList, NoGroup, NoList, NoName, Open, SecondEmergency, ThirdPart, TooLong,
        TooWide, Unseen,
    };
    for (text, line, wrong) in [
        ("[A]\n= B\nC | D\n[E\n= F\nG", 4, Open),
        ("[A]\n= B\nC | D\n[]\n= F\nG", 4, NoName),
        ("[A]\n= B\nC | D\n[!]\n= F\nG", 4, NoName),
        ("[A]\n=\nC | D", 2, NoName),
        ("[A]\n= B\n | D", 3, NoName),
        ("[A]\n= B\nC | D | E", 3, ThirdPart),
        ("[A]\n= B\nC\u{7} | D", 3, Unseen),
        ("= B\nC | D", 1, NoGroup),
        ("C | D", 1, NoList),
        ("[A]\nC | D", 2, NoList),
        ("[A]\n= B\nC | D\n[E]\nF | G", 5, NoList),
        ("[A]\n[B]\n= C\nD", 1, EmptyGroup),
        ("[A]\n= B\nC\n[D]\n", 4, EmptyGroup),
        ("[A]\n= B\n= C\nD", 2, EmptyList),
        ("[A]\n= B\n[C]\n= D\nE", 2, EmptyList),
        ("[A]\n= B\nC\n= D", 4, EmptyList),
        ("[!A]\n= B\nC\n[!D]\n= E\nF", 4, SecondEmergency),
        (
            "[123456789 123456789 123456789 123]\n= B\nC",
            1,
            TooLong { most: 32 },
        ),
        (
            "[A]\n= 123456789 123456789 123456789 123\nC",
            2,
            TooLong { most: 32 },
        ),
        (
            "[A]\n= B\n123456789 123456789 123456789 123456789 1",
            3,
            TooLong { most: 40 },
        ),
        (
            "[A]\n= B\nC | 123456789 123456789 1234567",
            3,
            TooLong { most: 26 },
        ),
        // The letters are few enough for the last of these, and the reason is another one.
        (
            "[üüüüüüüü üüüüüüüü üüüüüüüü üüüüüü]\n= B\nC",
            1,
            TooLong { most: 32 },
        ),
        (
            "[あああああああ あああああああ あああああああ]\n= B\nC",
            1,
            TooWide { most: 64 },
        ),
    ] {
        let expected = Err(ChecklistsError::Line { line, wrong });
        assert_eq!(Checklists::read(text), expected, "{text:?}");
    }
    for text in ["", "\n \n", "# [A]\n"] {
        assert_eq!(Checklists::read(text), Err(ChecklistsError::Nothing));
    }
}

/// [2: ADD-309 limit]
#[test]
fn as_much_fits_as_is_said_and_no_more() {
    let with = |groups: usize, lists: usize, items: usize| {
        let mut text = String::new();
        for group in 0..groups {
            writeln!(text, "[{group}]").unwrap();
            for list in 0..lists {
                writeln!(text, "= {list}").unwrap();
                for item in 0..items {
                    writeln!(text, "{item}").unwrap();
                }
            }
        }
        Checklists::read(&text)
    };
    assert_eq!(with(GROUPS, 8, 8).unwrap().items.len(), ITEMS);
    let refused = |read| match read {
        Err(ChecklistsError::Line {
            line,
            wrong: Wrong::TooMany { most },
        }) => (line, most),
        other => panic!("{other:?}"),
    };
    assert_eq!(refused(with(GROUPS + 1, 1, 1)), (GROUPS * 3 + 1, GROUPS));
    assert_eq!(refused(with(1, LISTS + 1, 1)), (LISTS * 2 + 2, LISTS));
    assert_eq!(refused(with(1, 1, ITEMS + 1)), (ITEMS + 3, ITEMS));

    let long = "[123456789 123456789 123456789 12]\n= 123456789 123456789 123456789 12
123456789 123456789 123456789 123456789 | 123456789 123456789 123456";
    let all = Checklists::read(long).unwrap();
    assert_eq!(all.item(0).unwrap().response.len(), 26);
    // As many of a script in which each needs two bytes.
    let [name, what, response] = [TITLE, WHAT, RESPONSE].map(|most| "ü".repeat(most));
    let text = format!("[{name}]\n= {name}\n{what} | {response}");
    let all = Checklists::read(&text).unwrap();
    assert_eq!(all.groups()[0].name, name.as_str());
    assert_eq!(all.lists()[0].name, name.as_str());
    let item = all.item(0).unwrap();
    assert_eq!(item.what, what.as_str());
    assert_eq!(item.response, response.as_str());
}
