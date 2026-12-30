// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::error::Error as _;

use super::*;

/// A file with this text, which is there for as long as the test needs it.
struct Own(PathBuf);

impl Own {
    fn new(name: &str, text: &[u8]) -> Self {
        let name = format!("sim1000-checklists-{}-{name}", std::process::id());
        let file = std::env::temp_dir().join(name);
        fs::write(&file, text).unwrap();
        Self(file)
    }
}

impl Drop for Own {
    fn drop(&mut self) {
        fs::remove_file(&self.0).ok();
    }
}

fn names(lists: &Checklists) -> Vec<&str> {
    lists
        .lists()
        .iter()
        .map(|list| list.name.as_str())
        .collect()
}

/// [2: ADD-309 normal]
#[test]
fn the_example_can_be_read_and_says_what_it_is() {
    let lists = checklists_blocking(None).unwrap();
    assert!(names(&lists).len() > 5);
    let [normal, emergency] = lists.groups() else {
        panic!("{:?}", lists.groups());
    };
    assert!(normal.name.contains("Not for Flight"));
    assert!(emergency.is_emergency && emergency.name.contains("Example"));
    assert!(EXAMPLE.contains("NOT FOR FLIGHT"));
}

/// [2: ADD-316]
#[test]
fn the_file_of_the_user_takes_the_place_of_the_example() {
    let own = Own::new("own", b"[Mine]\n= One\nThis | That\n");
    let lists = checklists_blocking(Some(&own.0)).unwrap();
    assert_eq!(names(&lists), ["One"]);
}

/// [2: ADD-316 failure]
#[test]
fn a_file_that_cannot_be_used_leaves_nothing_and_says_why() {
    let own = Own::new("wrong", b"[Mine]\n= One\nThis | That | More\n");
    assert_eq!(checklists_blocking(Some(&own.0)), None);
    let why = read_blocking(Some(&own.0)).unwrap_err();
    assert!(why.to_string().contains("wrong"), "{why}");
    let because = why.source().unwrap().to_string();
    assert!(because.starts_with("line 3: "), "{because}");

    // Letters that are none.
    let own = Own::new("letters", b"[Mine]\n= One\n\xff | That\n");
    assert_eq!(checklists_blocking(Some(&own.0)), None);

    let gone = own.0.with_extension("gone");
    assert_eq!(checklists_blocking(Some(&gone)), None);
    assert!(matches!(
        read_blocking(Some(&gone)),
        Err(NoChecklists::File { .. })
    ));
}
