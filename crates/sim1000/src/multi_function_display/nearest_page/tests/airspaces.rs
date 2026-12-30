// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the airspaces, held against 02177-03b#fig-5-36.

use std::time::Duration;

use avionics_base::navdata::{AirspaceClass, AirspaceId, Limit, PublishedLimit};
use sim1000_avionics::nearest::airspaces::{NearAirspace, Proximity};
use sim1000_avionics::nearest_page::airspaces::{AirspaceCursor, AirspacesPage, SentList};

use super::*;
use crate::colours::BLACK;

/// An airspace with a name that has room in one line.
fn one(number: u32, proximity: Proximity, entry_s: Option<u64>) -> NearAirspace {
    NearAirspace {
        id: AirspaceId { edition: 1, number },
        name: Name::written(format_args!("AREA {number}")).unwrap(),
        ident: Some(Name::new("KIXD").unwrap()),
        class: AirspaceClass::D,
        agency: Some(Name::new("NEW CENTURY TOWER").unwrap()),
        floor: Limit {
            published: PublishedLimit::Surface,
            above_sea_ft: None,
        },
        ceiling: Limit::above_sea(3_600.0),
        proximity,
        entry: entry_s.map(Duration::from_secs),
        has_message: false,
        edge_nm: 1.0,
    }
}

fn sends(khz: u32) -> ShownFrequency {
    ShownFrequency {
        service: Service::new("Tower").unwrap(),
        khz,
        usable: FrequencyUse::TalkAndListen,
        is_part_time: false,
        has_notes: false,
    }
}

fn three() -> AirspacesPage {
    let first = one(1, Proximity::Inside, None);
    AirspacesPage {
        lines: Ok([
            Some(first),
            Some(one(2, Proximity::AheadNear, Some(65))),
            Some(one(3, Proximity::Near, None)),
        ]),
        above: 0,
        all: 5,
        selected: 0,
        may_lack: false,
        is_reckoned: false,
        told: Some(first),
        sent: SentList {
            lines: [118_000, 119_350, 121_700, 133_000].map(|khz| Some(sends(khz))),
            above: 0,
            all: 6,
            is_unreadable: false,
        },
        cursor: None,
        is_dark: false,
    }
}

fn shown(page: AirspacesPage) -> Vec<Seen> {
    let display = MultiFunctionDisplay {
        nearest: Some(Nearby::Airspaces(page)),
        ..MultiFunctionDisplay::default()
    };
    right(&display).pop().unwrap()
}

fn said(page: AirspacesPage, colour: Rgba8) -> Vec<(String, At)> {
    texts(&shown(page), colour)
}

fn has(page: AirspacesPage, word: &str) -> bool {
    said(page, WHITE).iter().any(|(it, _)| it == word)
}

/// [2: ASP-013] [2: ASP-015] [2: ASP-016] [2: ASP-017] [2: ASP-018] [2: ASP-019]
#[test]
fn the_page_of_the_airspaces_is_as_in_the_figure() {
    let white = said(three(), WHITE);
    for (word, [x, y]) in [
        ("AREA 1", [795.7, 102.3]),
        ("INSIDE", [795.7, 147.8]),
        ("AREA 2", [795.7, 178.2]),
        ("AHEAD < 2nm", [795.7, 223.7]),
        ("AREA 3", [795.7, 254.1]),
        ("WITHIN 2nm", [795.7, 299.6]),
        ("CL D", [753.0, 383.1]),
        ("NEW CENTURY TOWER", [753.0, 414.2]),
        ("Surface", [753.0, 516.5]),
        ("KIXD", [753.0, 580.7]),
        ("118.000", [963.55, 611.4]),
        ("133.000", [963.55, 702.0]),
    ] {
        let at = find(&white, word);
        assert!((at[0] - x).abs() < 5.0, "{word}: {at:?}");
        near(at[1], y);
    }
    let feet = find(&white, "3600");
    near(feet[1], 484.3);
    assert!(find(&white, "FT")[0] > feet[0] && find(&white, " msl")[0] > find(&white, "FT")[0]);
    // Only what lies ahead has a time.
    let times = white
        .iter()
        .filter(|(word, _)| word.matches(':').count() == 2);
    let times: Vec<_> = times.map(|(word, _)| word.as_str()).collect();
    assert_eq!(times, ["__:__:__", "00:01:05", "__:__:__"]);
    let numbers = said(three(), CYAN);
    let numbers: Vec<_> = numbers.iter().map(|(word, _)| word.as_str()).collect();
    assert_eq!(numbers, ["1", "2", "3"]);
    let ends = [
        [79.3, 334.5],
        [358.2, 432.9],
        [458.2, 532.1],
        [557.0, 722.7],
    ];
    let seen = shown(three());
    let drawn: Vec<_> = boxes(&seen).map(|[_, top, _, foot]| [top, foot]).collect();
    assert_eq!(drawn.len(), ends.len());
    for (is, to) in drawn.iter().flatten().zip(ends.iter().flatten()) {
        near(*is, *to);
    }
    for name in [
        "Airspace Alerts",
        "Airspace, Agency",
        "Vertical Limits",
        "Frequencies",
    ] {
        assert!(has(three(), name), "{name}");
    }
}

/// The numbers and the arrow go with the list.
///
/// [2: ASP-021]
#[test]
fn the_cursor_is_at_the_airspace_that_is_selected() {
    let mut page = three();
    (page.above, page.selected) = (2, 3);
    let numbers = said(page, CYAN);
    let numbers: Vec<_> = numbers.iter().map(|(word, _)| word.as_str()).collect();
    assert_eq!(numbers, ["3", "4", "5"]);
    assert_eq!(said(page, BLACK), []);
    page.cursor = Some(AirspaceCursor::Airspace);
    let dark = said(page, BLACK);
    assert_eq!(dark.len(), 1);
    assert_eq!(dark[0].0, "AREA 2");
    near(dark[0].1[1], 178.2);
    page.is_dark = true;
    assert_eq!(said(page, BLACK), []);
    page.is_dark = false;
    page.cursor = Some(AirspaceCursor::Frequency(1));
    let dark = said(page, BLACK);
    assert_eq!(dark[0].0, "119.350");
    page.sent.above = 1;
    assert_eq!(said(page, BLACK)[0].0, "118.000");
}

/// A name that is too long for a line goes on in the next one, and is never cut.
///
/// [2: ASP-015]
#[test]
fn a_long_name_has_two_lines_with_all_of_its_words() {
    let mut page = three();
    let first = |page: &mut AirspacesPage, name: &str| {
        let line = page.lines.as_mut().unwrap()[0].as_mut().unwrap();
        line.name = Name::new(name).unwrap();
    };
    let lines = |page: AirspacesPage| {
        let mut lines = said(page, WHITE);
        lines.retain(|(_, at)| at[1] > 95.0 && at[1] < 130.0);
        lines
    };
    first(&mut page, "NEW CENTURY AIRCENTER CLASS D");
    let two = lines(page);
    let words: Vec<_> = two.iter().map(|(word, _)| word.as_str()).collect();
    assert_eq!(words.join(" "), "NEW CENTURY AIRCENTER CLASS D");
    assert_eq!(two.len(), 2);
    near(two[1].1[1], 123.3);
    // The longest name of all has room too, with lower letters.
    first(
        &mut page,
        "AN EXTRAORDINARILY LONG NAME OF AN AIRSPACE W-49",
    );
    let faces = Faces::load().unwrap();
    let words: Vec<_> = lines(page).into_iter().map(|(word, _)| word).collect();
    assert_eq!(
        words.join(" "),
        "AN EXTRAORDINARILY LONG NAME OF AN AIRSPACE W-49"
    );
    let of_the_name = shown(page).into_iter().filter_map(|seen| match seen.shape {
        Shape::Text(words, at, size, _) if at[1] > 95.0 && at[1] < 130.0 => {
            faces.width(VALUE.face, size, &words).ok()
        }
        _ => None,
    });
    let widest = of_the_name.fold(0.0_f32, f32::max);
    assert!(widest > 150.0 && widest < 194.0, "{widest}");
}

/// [2: ASP-017 limit]
#[test]
fn a_long_agency_ends_with_dots_where_the_box_ends() {
    let mut page = three();
    let told = page.told.as_mut().unwrap();
    told.agency = Some(Name::new("A CENTER WITH A NAME THAT HAS NO ROOM IN THE BOX").unwrap());
    let white = said(page, WHITE);
    let (word, _) = white
        .iter()
        .find(|(word, _)| word.ends_with("..."))
        .unwrap();
    assert!(word.starts_with("A CENTER WITH A NAME"));
    page.told.as_mut().unwrap().agency = None;
    assert!(has(page, NOTHING));
}

/// [2: ASP-018]
#[test]
fn each_limit_is_told_as_it_is_published() {
    for (published, words) in [
        (
            PublishedLimit::AboveSea(4_500.0),
            ["4500", "FT", " msl"].as_slice(),
        ),
        (
            PublishedLimit::AboveGround(1_200.0),
            &["1200", "FT", " agl"],
        ),
        (PublishedLimit::FlightLevel(180), &["FL180"]),
        (PublishedLimit::Unlimited, &["Unlimited"]),
        (PublishedLimit::Untold, &[NOTHING]),
    ] {
        let mut page = three();
        page.told.as_mut().unwrap().ceiling = Limit {
            published,
            above_sea_ft: Some(9_999.0),
        };
        let mut line = said(page, WHITE);
        line.retain(|(_, at)| (at[1] - 484.3).abs() < 4.0);
        let line: Vec<_> = line.iter().map(|(word, _)| word.as_str()).collect();
        assert_eq!(line, words);
    }
}

/// [2: ASP-029]
#[test]
fn an_empty_list_says_why_and_a_short_one_that_it_is() {
    let empty = |why| AirspacesPage {
        lines: Err(why),
        all: 0,
        told: None,
        sent: SentList::default(),
        ..three()
    };
    for (why, words) in [
        (Nobody::NoneNear, "No Airspaces Near"),
        (Nobody::NoneListed, "None in Database"),
        (Nobody::NoPosition, "NO GPS POSITION"),
        (Nobody::Unreadable, UNREADABLE),
    ] {
        assert!(has(empty(why), words), "{why:?}");
        // The boxes are there, with lines for what nobody tells.
        let lines = said(empty(why), WHITE);
        let lines = lines.iter().filter(|(word, _)| word == NOTHING).count();
        assert_eq!(lines, 5);
    }
    let mut page = three();
    let is_short = |page| said(page, AMBER).iter().any(|(word, _)| word == INCOMPLETE);
    assert!(!is_short(page));
    page.may_lack = true;
    assert!(is_short(page));
}

/// [2: ASP-019]
#[test]
fn an_airspace_without_a_frequency_says_so() {
    let mut page = three();
    page.sent = SentList::default();
    assert!(has(page, "No Frequencies Listed"));
    page.sent.is_unreadable = true;
    assert!(has(page, UNREADABLE));
    assert!(!has(page, "No Frequencies Listed"));
}

/// From a place that is only reckoned.
#[test]
fn how_an_airspace_lies_is_amber_where_the_place_is_reckoned() {
    let mut page = three();
    page.is_reckoned = true;
    let amber: Vec<_> = said(page, AMBER)
        .into_iter()
        .map(|(word, _)| word)
        .collect();
    let wanted = [
        "INSIDE",
        "__:__:__",
        "AHEAD < 2nm",
        "00:01:05",
        "WITHIN 2nm",
        "__:__:__",
    ];
    assert_eq!(amber, wanted);
    assert!(has(page, "AREA 1"));
}
