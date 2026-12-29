// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use rows::ids::row_id;
use sim1000_avionics::menu::{MOST_OPTIONS, Offered, options};
use sim1000_avionics::pages::{Title, titles};

use crate::requirements::rows;
use crate::words::{Words, quoted};

fn all() -> Vec<Offered<'static>> {
    options().unwrap().map(Result::unwrap).collect()
}

#[test]
fn every_menu_belongs_to_a_page_and_fits_its_window() {
    let all = all();
    assert!(!all.is_empty());
    let menus: Vec<_> = all
        .chunk_by(|a, b| (a.group, a.page) == (b.group, b.page))
        .collect();
    for menu in &menus {
        let (group, page) = (menu[0].group, menu[0].page);
        let mut titles = titles().unwrap().map(Result::unwrap);
        // One of the titles of a page can have a menu of its own.
        let has = |title: Title<'_>| [title.page, title.title].contains(&page);
        assert!(titles.any(|title| title.group.name() == group && has(title)));
        assert!(menu.len() <= MOST_OPTIONS, "{page}");
        let same = |other: &&&[Offered<'_>]| (other[0].group, other[0].page) == (group, page);
        assert_eq!(menus.iter().filter(same).count(), 1, "{page} is torn apart");
    }
}

/// [2: MAP-075] [2: FPL-153]
#[test]
fn a_cited_requirement_shows_each_label_and_the_order_is_its_order() {
    let (table, words) = (rows(), Words::read());
    let mut last = [None; 2];
    let whole = [
        ("Navigation Map", "MAP-075"),
        ("Active Flight Plan", "FPL-153"),
    ];
    for option in all() {
        let ids = option.rows.split(' ');
        let texts: Vec<_> = ids
            .map(|id| words.ours(&table[&row_id("2", id).unwrap()].text))
            .collect();
        let shown = |text: &String| quoted(text).contains(&option.label);
        assert!(
            texts.iter().any(shown),
            "{texts:#?} do not say {}",
            option.label
        );
        for ((page, id), last) in whole.into_iter().zip(&mut last) {
            if option.page == page {
                let all = words.ours(&table[&row_id("2", id).unwrap()].text);
                let place = quoted(&all).iter().position(|label| *label == option.label);
                assert!(place.is_some() && place > *last, "{}", option.label);
                *last = place;
            }
        }
    }
}
