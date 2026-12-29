// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the nearest airports.

use sim1000_avionics::nearest_page::APPROACHES;

use super::*;

/// 02177-03b#fig-5-29 is drawn 181.5 pixels wide where the page has the width of its boxes, and its pixel 390 is their
/// left edge. So one of its pixels is one and a half units. The title is at its pixel 13 and the upper edge of the softkeys at pixel 465.
const ACROSS: f32 = 1.52;
const DOWN: f32 = (737.5 - 41.0) / (465.0 - 13.0);

fn frequency(service: &str, khz: u32, usable: FrequencyUse) -> ShownFrequency {
    ShownFrequency {
        service: Service::new(service).unwrap(),
        khz,
        usable,
        is_part_time: false,
        has_notes: false,
    }
}

fn approach(title: &str, guidance: ApproachGuidance) -> ShownApproach {
    ShownApproach {
        title: Name::new(title).unwrap(),
        guidance,
    }
}

/// The page of the figure.
pub(super) fn airports() -> NearestPage {
    use FrequencyUse::{ReceiveOnly, TalkAndListen};
    let ways = [
        ("K59", [58.0, 12.0]),
        ("KFLV", [103.0, 23.7]),
        ("KTOP", [200.0, 26.2]),
        ("KLWC", [160.0, 29.0]),
        ("KSTJ", [49.0, 29.2]),
    ];
    let airport = waypoint("K59", PointKind::Airport, ["Earhart", "Atchison", "KS"]);
    let mut page = page(Sort::Airports, airport, &ways);
    page.list.all = 25;
    let mut frequencies = [None; 8];
    frequencies[0] = Some(frequency("AWOS", 123_675, ReceiveOnly));
    frequencies[1] = Some(frequency("Clearance", 118_100, TalkAndListen));
    frequencies[2] = Some(frequency("Unicom", 122_800, TalkAndListen));
    frequencies[3] = Some(frequency("Center", 123_800, TalkAndListen));
    let selected = told(&mut page);
    selected.facts = Some(Facts::Airport(AirportFacts {
        kind: None,
        fuels: [None; 3],
        has_fuel: None,
        time_zone: None,
        runway: Some(ShownRunway {
            ends: ["16", "34"].map(|end| Ident::new(end).unwrap()),
            size_ft: [3_000.0, 48.0],
            surface: RunwaySurface::Unknown,
            lights: RunwayLights::Unknown,
            place: 0,
            all: 1,
        }),
        frequencies,
        above: 0,
        all: 4,
    }));
    let mut lines = [None; APPROACHES];
    lines[0] = Some(approach("RNAV 16", ApproachGuidance::LnavPlusV));
    lines[1] = Some(approach("VOR/DME 16", ApproachGuidance::Vor));
    selected.approaches = Some(ApproachList {
        lines,
        above: 0,
        all: 2,
    });
    page
}

/// The page with other facts on its airport.
fn with(change: impl Fn(&mut AirportFacts)) -> NearestPage {
    let mut page = airports();
    if let Some(Facts::Airport(facts)) = &mut told(&mut page).facts {
        change(facts);
    }
    page
}

/// [2: WPT-043 normal] [2: WPT-045]
#[test]
fn the_page_is_as_in_the_figure() {
    let page = airports();
    let (white, cyan) = (words(page, WHITE), words(page, CYAN));
    let of = |all: &[(String, At)], word: &str, [x, y]: At| {
        let at = find(all, word);
        let to = [745.1 + (x - 390.0) * ACROSS, 41.0 + (y - 13.0) * DOWN];
        assert!((at[0] - to[0]).abs() < 4.0, "{word} at {at:?}, not {to:?}");
        near(at[1], to[1]);
    };
    of(&cyan, "K59", [408.0, 53.5]);
    of(&cyan, "KSTJ", [408.0, 131.5]);
    of(&white, "058°", [492.0, 53.5]);
    of(&white, "049°", [492.0, 131.5]);
    of(&white, "Earhart", [394.0, 175.0]);
    of(&white, "Atchison KS", [394.0, 194.0]);
    of(&white, "16-34", [402.0, 238.5]);
    of(&white, "3000", [407.5, 257.5]);
    of(&white, "AWOS", [394.0, 303.0]);
    of(&white, "UNICOM", [394.0, 341.0]);
    // In the middle of its frame.
    of(&white, "123.675", [532.0, 303.0]);
    of(&cyan, "K59-RNAV", [394.0, 385.0]);
    of(&cyan, "K59-VOR/DME 16", [394.0, 404.0]);
    near(find(&white, "1073")[1], 41.0 + (194.0 - 13.0) * DOWN);
    // Three of the four frequencies are in sight.
    assert!(!white.iter().any(|(word, _)| word == "CENTER"));
    let names = [
        "Nearest Airports",
        "Information",
        "Runways",
        "Frequencies",
        "Approaches",
    ];
    let measured = [
        [38.0, 143.5],
        [158.5, 207.5],
        [223.0, 271.0],
        [286.0, 353.5],
        [369.5, 457.0],
    ];
    let edges = edges(page);
    assert_eq!(edges.len(), 5);
    for ((is, to), name) in edges.iter().zip(measured).zip(names) {
        near(is[0], 41.0 + (to[0] - 13.0) * DOWN);
        near(is[1], 41.0 + (to[1] - 13.0) * DOWN);
        near(find(&white, name)[1], is[0]);
    }
}

/// Small letters say that it is by satellites, and its end how these guide.
///
/// [2: WPT-045 normal]
#[test]
fn an_approach_is_written_as_the_guide_writes_it() {
    use ApproachGuidance::{Ils, Lnav, LnavPlusV, LnavVnav, Localizer, Lp, LpPlusV, Lpv, Ndb, Vor};
    let written = |title: &str, guidance| {
        let mut page = airports();
        let list = told(&mut page).approaches.as_mut().unwrap();
        list.lines = [None; APPROACHES];
        list.lines[0] = Some(approach(title, guidance));
        let mut line = words(page, CYAN);
        line.retain(|(_, at)| (at[1] - 613.5).abs() < 5.0);
        line.sort_by(|one, other| one.1[0].total_cmp(&other.1[0]));
        let words: Vec<_> = line.into_iter().map(|(word, _)| word).collect();
        words.concat()
    };
    for (title, guidance, whole) in [
        ("RNAV 16", LnavPlusV, "K59-RNAVGPS 16 LNAV+V"),
        ("RNAV 04R", Lnav, "K59-RNAVGPS 04R LNAV"),
        ("RNAV 04R", LnavVnav, "K59-RNAVGPS 04R LNAV/VNAV"),
        ("RNAV 04R", Lp, "K59-RNAVGPS 04R LP"),
        ("RNAV 04R", LpPlusV, "K59-RNAVGPS 04R LP+V"),
        ("RNAV 04R", Lpv, "K59-RNAVGPS 04R LPV"),
        ("ILS 04R", Ils, "K59-ILS 04R"),
        ("LOC 04R", Localizer, "K59-LOC 04R"),
        ("VOR 16", Vor, "K59-VOR 16"),
        ("NDB 16", Ndb, "K59-NDB 16"),
    ] {
        assert_eq!(written(title, guidance), whole);
    }
}

/// [2: WPT-044] [2: WPT-116]
#[test]
fn a_box_without_lines_says_so() {
    let empty = with(|facts| (facts.runway, facts.all, facts.frequencies) = (None, 0, [None; 8]));
    let white = words(empty, WHITE);
    find(&white, "No Runways Listed");
    find(&white, "No Frequencies Listed");
    let mut none = airports();
    told(&mut none).approaches = Some(ApproachList::default());
    find(&words(none, WHITE), "No Approaches Listed");
    told(&mut none).approaches = None;
    find(&words(none, WHITE), "No Approach Data");
    // Whether it has any is not known.
    let mut broken = airports();
    let selected = told(&mut broken);
    (selected.facts, selected.approaches, selected.is_unreadable) = (None, None, true);
    let white = words(broken, WHITE);
    let all = white.iter().filter(|(word, _)| word == UNREADABLE);
    assert_eq!(all.count(), 3);
    assert!(!white.iter().any(|(word, _)| word.starts_with("No ")));
}

/// A runway that is not the only one can be changed, and is cyan. The surface is told where it is known.
///
/// [2: WPT-045 normal]
#[test]
fn a_runway_has_its_surface() {
    let two = with(|facts| {
        if let Some(runway) = &mut facts.runway {
            (runway.all, runway.surface) = (2, RunwaySurface::Hard);
        }
    });
    find(&words(two, CYAN), "16-34");
    find(&words(two, WHITE), "Hard Surface");
    let one = words(airports(), WHITE);
    assert!(!one.iter().any(|(word, _)| word.ends_with("Surface")));
}

/// What is under the cursor is dark on cyan, and nothing else is.
#[test]
fn the_cursor_goes_to_each_box() {
    for (cursor, wanted) in [
        (Cursor::Waypoint, &["K59"][..]),
        (Cursor::Runway, &["16-34"]),
        (Cursor::Frequency(1), &["118.100"]),
        (Cursor::Approach(1), &["K59-VOR/DME 16"]),
    ] {
        let lit = |is_dark| {
            let mut page = airports();
            (page.cursor, page.is_dark) = (Some(cursor), is_dark);
            words(page, BLACK)
        };
        let mut black: Vec<_> = lit(false).into_iter().map(|(word, _)| word).collect();
        black.retain(|word| !word.is_empty());
        assert_eq!(black, wanted, "{cursor:?}");
        assert_eq!(lit(true), []);
    }
}

/// Where the lists have gone on, the arrow and the cursor stand at the same waypoint and line as before.
#[test]
fn in_lists_that_have_gone_on_the_marks_go_with_their_lines() {
    let page = |cursor| {
        let mut page = with(|facts| facts.above = 1);
        (page.list.above, page.list.selected) = (3, 5);
        page.cursor = Some(cursor);
        page
    };
    let black = |cursor| -> Vec<_> {
        let words = words(page(cursor), BLACK).into_iter();
        words.map(|(word, _)| word).collect()
    };
    // The third of those in sight.
    assert_eq!(black(Cursor::Waypoint), ["KTOP"]);
    // The first and the third line that are in sight are the second and the fourth of the list.
    assert_eq!(black(Cursor::Frequency(1)), ["123.675"]);
    assert_eq!(black(Cursor::Frequency(3)), ["122.800"]);
    let arrow = areas(&seen(page(Cursor::Runway)), WHITE);
    let of_the_third = FIRST + PITCH * 2.0;
    let is_there = |all: &Vec<At>| all.iter().any(|[_, y]| (y - of_the_third).abs() < 0.1);
    assert!(arrow.iter().any(is_there), "{arrow:?}");
}
