// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::collections::BTreeSet;

use rows::ids::row_id;
use rows::table::Basis;
use sim1000_avionics::unusual_attitude::{Fate, Part, parts};

use crate::requirements::rows;

fn all() -> Vec<Part<'static>> {
    parts().unwrap().map(Result::unwrap).collect()
}

/// `a, b and c`.
fn joined(names: &[&str]) -> String {
    match names {
        [before @ .., last] if !before.is_empty() => format!("{} and {last}", before.join(", ")),
        _ => names.concat(),
    }
}

#[test]
fn each_requirement_lists_the_parts_that_the_table_gives_it() {
    let all = all();
    let table = rows();
    let named = |id: &str, fate| -> Vec<_> {
        let parts = all
            .iter()
            .filter(|part| part.row == id && part.fate == fate);
        parts.map(|part| part.name).collect()
    };
    let ids: BTreeSet<_> = all.iter().map(|part| part.row).collect();
    for id in ids {
        let [stays, may, goes, closes] =
            [Fate::Stays, Fate::May, Fate::Goes, Fate::Closes].map(|fate| named(id, fate));
        let text = &table[&row_id("2", id).unwrap()].text;
        let sentence = match (stays.len(), may.len(), goes.len(), closes.len()) {
            (1.., 1.., 0, 0) => {
                let (stays, may) = (joined(&stays), joined(&may));
                format!("Decluttered view keeps {stays}; {may} may be shown.")
            }
            (0, 0, 1.., 0) => format!(": {}.", joined(&goes)),
            (0, 0, 0, 1..) => format!("lower right corner: {}.", closes.join(", ")),
            other => panic!("{id}: {other:?}"),
        };
        assert!(
            text.contains(&sentence),
            "{id}: no {sentence:?} in {text:?}"
        );
        assert_eq!(text.contains(" removes"), !goes.is_empty(), "{id}");
        assert_eq!(
            text.contains(" closes the windows"),
            !closes.is_empty(),
            "{id}"
        );
    }
}

#[test]
fn each_requirement_of_the_decluttered_view_has_its_parts() {
    let cited: BTreeSet<_> = all()
        .iter()
        .map(|part| format!("2: {}", part.row))
        .collect();
    let view: Vec<_> = rows()
        .into_iter()
        .filter(|(_, row)| row.text.starts_with("Decluttered view"))
        .map(|(id, _)| id.to_string())
        .filter(|id| !cited.contains(id))
        .collect();
    // The one says from which attitude on, the other what the guide leaves open.
    assert_eq!(view, ["2: PFD-209", "2: PFD-249"]);
}

#[test]
fn only_the_window_of_the_alerts_has_two_fates() {
    let mut seen = BTreeSet::new();
    let twice: Vec<_> = all()
        .into_iter()
        .filter(|part| !seen.insert(part.name))
        .map(|part| (part.name, part.fate))
        .collect();
    assert_eq!(twice, [("alerts", Fate::Closes)]);
}

/// The text of the guide and its figure differ, so what the table follows was chosen.
#[test]
fn what_was_chosen_about_the_windows_is_marked_as_chosen() {
    let table = rows();
    for (id, words) in [
        ("PFD-210", "may be opened again (our reading"),
        (
            "PFD-227",
            "Their softkeys are disabled, as the text says, except that of the alerts (our choice; Figure 2-54 shows TMR/REF, Nearest and Message lit)",
        ),
    ] {
        let row = &table[&row_id("2", id).unwrap()];
        assert!(row.text.contains(words), "{id}: {:?}", row.text);
        assert_eq!(row.basis, Some(Basis::Assumed), "{id}");
    }
}
