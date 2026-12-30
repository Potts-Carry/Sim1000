// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use rows::ids::row_id;
use rows::table::{Row, Table};
use sim1000_avionics::pages::{Group, Title, titles};

use crate::requirements::rows;
use crate::words::{Words, quoted};

fn all() -> Vec<Title<'static>> {
    titles().unwrap().map(Result::unwrap).collect()
}

fn cited<'a>(title: &Title<'_>, table: &'a Table) -> Vec<&'a Row> {
    let row = |id: &str| {
        let row = table.get(&row_id("2", id).unwrap());
        row.unwrap_or_else(|| panic!("{}: no row {id}", title.title))
    };
    title.rows.split(' ').map(row).collect()
}

fn first_row(title: &Title<'static>) -> &'static str {
    title.rows.split(' ').next().unwrap()
}

#[test]
fn the_groups_stand_in_the_order_of_the_requirement() {
    // That of the checklists is there with an option, and comes last: ADD-257.
    let (option, groups) = Group::ALL.split_last().unwrap();
    assert_eq!(*option, Group::Checklists);
    let names: Vec<_> = groups.iter().map(|group| group.name()).collect();
    let names = names.join(", ");
    let table = rows();
    let row = &table[&row_id("2", "SYS-265").unwrap()];
    assert!(row.text.ends_with(&format!(": {names}.")), "{}", row.text);
    assert!(all().is_sorted_by_key(|title| title.group));
}

/// Whether one of `texts` lists a page: "Group Map: Traffic Map." with nothing left out.
fn listed(texts: &[String], group: Group, page: &str) -> bool {
    let start = format!("Group {}: {page}", group.name());
    let ends = |rest: &str| rest.starts_with(['.', ',', ';', ':']);
    texts
        .iter()
        .any(|text| text.strip_prefix(&start).is_some_and(ends))
}

#[test]
fn a_cited_requirement_shows_the_whole_title_and_the_whole_name_of_the_page() {
    let (table, words) = (rows(), Words::read());
    for title in all() {
        let rows = cited(&title, &table);
        let texts: Vec<_> = rows.iter().map(|row| words.ours(&row.text)).collect();
        for shown in [title.page, title.title] {
            let whole = format!("{} - {shown}", title.group.name());
            let shown_whole = texts.iter().any(|text| quoted(text).contains(&&*whole));
            let there = shown_whole || listed(&texts, title.group, shown);
            assert!(there, "{} do not say {shown:?}: {texts:#?}", title.rows);
        }
    }
}

/// The first requirement of a page has its titles in their order, each with its softkey behind it.
#[test]
fn each_softkey_brings_the_title_that_the_requirement_says() {
    let (table, words) = (rows(), Words::read());
    let all = all();
    for page in all.chunk_by(|a, b| (a.group, a.page) == (b.group, b.page)) {
        let text = words.ours(&cited(&page[0], &table)[0].text);
        let mut text = &*text.replace(['\'', '`'], "");
        for title in page.iter().filter(|title| title.softkey.is_some()) {
            let said = format!("{} ({} softkey)", title.title, title.softkey.unwrap());
            let (_, after) = text.split_once(&said).expect(&said);
            text = after;
        }
        assert!(!text.contains("softkey)"), "{}: {text}", page[0].page);
    }
}

#[test]
fn each_source_of_the_weather_has_its_title() {
    let titles = all();
    let sources = titles
        .iter()
        .filter_map(|title| Some((title.source?, title.title)));
    let expected = ["SRAD", "GTWY", "FIS-B"].map(|by| (by, format!("Weather Data Link ({by})")));
    assert!(sources.eq(expected.iter().map(|(by, title)| (*by, &**title))));
}

#[test]
fn an_option_is_the_one_of_a_cited_requirement() {
    let table = rows();
    for title in all() {
        let mut gear = cited(&title, &table)
            .into_iter()
            .filter_map(|row| row.gear.strip_prefix("opt: "));
        assert_eq!(title.needs, gear.next(), "{}", title.title);
    }
}

/// A requirement that begins with a title describes that page.
#[test]
fn a_page_described_under_an_option_needs_it() {
    let (table, words, titles) = (rows(), Words::read(), all());
    let mut described = 0;
    for (id, row) in &table {
        let text = words.ours(&row.text);
        let begins = |title: &&Title<'_>| {
            let whole = format!("`{} - {}`", title.group.name(), title.title);
            text.starts_with(&whole)
        };
        let Some(title) = titles.iter().find(begins) else {
            continue;
        };
        described += 1;
        if let Some(option) = row.gear.strip_prefix("opt: ") {
            assert_eq!(title.needs, Some(option), "{id}: {}", title.title);
        }
    }
    assert!(described > 0);
}

/// The requirements SYS-268 to SYS-301 are the list of pages, one each, in the printed order. The
/// three terrain pages share one, and that of the checklists is not in it.
#[test]
fn every_page_of_the_list_is_there_once_and_in_order() {
    let mut pages: Vec<_> = all()
        .iter()
        .map(|title| (first_row(title), title.page))
        .collect();
    pages.dedup();
    assert_eq!(pages.pop(), Some(("ADD-257", "Checklist")));
    let terrain = pages.iter().filter(|(row, _)| *row == "SYS-273").count();
    assert_eq!(terrain, 3);
    pages.dedup_by_key(|(row, _)| *row);
    let list: Vec<_> = (268..=301).map(|number| format!("SYS-{number}")).collect();
    let rows: Vec<_> = pages.iter().map(|(row, _)| *row).collect();
    assert_eq!(rows, list);
}

#[test]
fn every_further_title_of_a_page_says_what_brings_it() {
    let all = all();
    for page in all.chunk_by(|a, b| (a.group, a.page) == (b.group, b.page)) {
        for title in &page[1..] {
            let ways = [title.softkey, title.source];
            assert_eq!(ways.iter().flatten().count(), 1, "{}", title.title);
        }
        assert!(
            page.len() > 1 || page[0].softkey.is_none(),
            "{}",
            page[0].title
        );
    }
}

#[test]
fn no_title_and_no_page_comes_twice() {
    let all = all();
    let mut titles: Vec<_> = all.iter().map(|title| (title.group, title.title)).collect();
    titles.sort_unstable();
    assert!(titles.is_sorted_by(|a, b| a < b), "{titles:?}");
    let mut pages: Vec<_> = all.iter().map(|title| (title.group, title.page)).collect();
    pages.dedup();
    pages.sort_unstable();
    assert!(pages.is_sorted_by(|a, b| a < b), "{pages:?}");
}
