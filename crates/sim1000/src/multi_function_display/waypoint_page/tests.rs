// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::navdata::{
    EmptyNavDb, FrequencyUse, FuelKind, NavPoint, NavaidKind, PlaceName, PointKind, Region,
    RunwayLights, RunwaySurface, StationClass, WrittenOffset,
};
use avionics_base::readings::Bearing;
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::waypoint::Search;
use sim1000_avionics::waypoint_page::{AirportFacts, Kind, Service, ShownFrequency, ShownRunway};

use super::*;
use crate::colours::MORE_LETTER;
use crate::multi_function_display::named_box::tests::boxes;
use crate::seen::{Seen, areas, right, texts};

/// The page of an airport is drawn 177.5 pixels wide in 02177-03b#fig-5-30, and that has the width of its boxes. The
/// upper edge of the softkeys is at pixel 465 there, and the title at pixel 11.
const ACROSS: f32 = BOX_WIDTH / 177.5;
const DOWN: f32 = (737.5 - 41.0) / (465.0 - 11.0);

fn ident(name: &str) -> Ident {
    Ident::new(name).unwrap()
}

fn waypoint(name: &str, kind: PointKind, [north, east]: [f64; 2]) -> Waypoint {
    let point = NavPoint {
        name: PlaceName::new("Lawrence Mun").unwrap(),
        region: Region::new("KS").unwrap(),
        elevation_ft: Some(833.0),
        khz: Some(if kind == PointKind::Ndb { 521 } else { 117_900 }),
        ..NavPoint::new(ident(name), kind, LatLon::new(north, east))
    };
    let mut waypoint = Waypoint::of_the_database(&point, &EmptyNavDb);
    waypoint.city = PlaceName::new("Lawrence").unwrap();
    waypoint
}

fn frequency(service: &str, khz: u32, usable: FrequencyUse) -> Option<ShownFrequency> {
    Some(ShownFrequency {
        service: Service::new(service).unwrap(),
        khz,
        usable,
        is_part_time: false,
        has_notes: false,
    })
}

/// The airport of the figure.
fn airport() -> WaypointPage {
    use FrequencyUse::{Navigate, ReceiveOnly, TalkAndListen};
    let runway = ShownRunway {
        ends: ["01", "19"].map(ident),
        size_ft: [3_901.0, 75.0],
        surface: RunwaySurface::Hard,
        lights: RunwayLights::Piloted(123_000),
        place: 0,
        all: 2,
    };
    let noted = |line: Option<ShownFrequency>| {
        line.map(|line| ShownFrequency {
            has_notes: true,
            ..line
        })
    };
    let facts = AirportFacts {
        kind: Some(Kind::Public),
        fuels: [Some(FuelKind::Avgas), Some(FuelKind::Jet), None],
        has_fuel: Some(true),
        time_zone: None,
        runway: Some(runway),
        frequencies: [
            frequency("ASOS", 121_225, ReceiveOnly),
            noted(frequency("ASOS", 121_275, ReceiveOnly)),
            frequency("Clearance", 121_825, TalkAndListen),
            frequency("Unicom", 123_000, TalkAndListen),
            frequency("Center", 123_800, TalkAndListen),
            frequency("ILS 33", 108_900, Navigate),
            None,
            None,
        ],
        above: 0,
        all: 6,
    };
    page(
        Sort::Airport,
        waypoint("KLWC", PointKind::Airport, [39.011_166, -95.216_5]),
        Facts::Airport(facts),
    )
}

fn page(sort: Sort, waypoint: Waypoint, facts: Facts) -> WaypointPage {
    WaypointPage {
        sort,
        waypoint: Some(waypoint),
        search: Search::whole(Some(waypoint.ident)),
        facts: Some(facts),
        offset: Some(WrittenOffset::new("UTC-6").unwrap()),
        way: Placed::Measured(Ahead {
            distance_nm: Some(7.8),
            bearing: Some(Bearing(116.0)),
        }),
        cursor: None,
        is_dark: false,
        duplicates: None,
        is_unreadable: false,
    }
}

fn beside(name: &str, kind: PointKind, [bearing, nm]: [f64; 2]) -> Option<Beside> {
    Some(Beside {
        waypoint: waypoint(name, kind, [39.0, -95.0]),
        way: Ahead {
            distance_nm: Some(nm),
            bearing: Some(Bearing(bearing)),
        },
    })
}

pub(in crate::multi_function_display) fn intersection() -> WaypointPage {
    page(
        Sort::Intersection,
        waypoint("HORRO", PointKind::Fix, [38.684_166, -95.247_666]),
        Facts::Intersection(beside("TOP", PointKind::Vor, [147.0, 30.6])),
    )
}

pub(in crate::multi_function_display) fn navaid(sort: Sort) -> WaypointPage {
    let (kind, class, sends) = if sort == Sort::Vor {
        (PointKind::Vor, StationClass::Low, NavaidKind::VorDme)
    } else {
        (PointKind::Ndb, StationClass::Locator, NavaidKind::Locator)
    };
    let facts = Facts::Navaid {
        class: Some(class),
        variation_deg: Some(8.2),
        airport: beside("KBVO", PointKind::Airport, [173.0, 4.3]),
    };
    let mut navaid = waypoint("BVO", kind, [36.834_333, -96.0185]);
    navaid.sends = Some(sends);
    page(sort, navaid, facts)
}

pub(in crate::multi_function_display) fn visual_point() -> WaypointPage {
    page(
        Sort::VisualPoint,
        waypoint("AADIV", PointKind::VisualPoint, [54.6075, -6.01]),
        Facts::VisualPoint,
    )
}

/// What is drawn of a page.
fn seen(page: WaypointPage) -> Vec<Seen> {
    let display = MultiFunctionDisplay {
        waypoint: Some(page),
        ..MultiFunctionDisplay::default()
    };
    right(&display).pop().unwrap()
}

/// The words of a page, whatever their colour, with the place of each.
fn written(page: WaypointPage) -> Vec<(String, [f32; 2])> {
    let seen = seen(page);
    let colours = [WHITE, CYAN, LABEL, BLACK];
    let all = colours.into_iter().flat_map(|colour| texts(&seen, colour));
    all.collect()
}

fn has(page: WaypointPage, words: &[&str]) {
    let written = written(page);
    for word in words {
        let is_there = written.iter().any(|(it, _)| it == word);
        assert!(is_there, "{word} in {written:?}");
    }
}

/// The page stays there, and the window over it is the last that is drawn.
#[test]
fn an_unreadable_database_is_told_over_the_page() {
    let mut told = airport();
    has(told, &["KLWC"]);
    told.is_unreadable = true;
    has(told, &["Navigation database cannot be read."]);
}

/// Places in pixels of the figure, the first from the left edge of the boxes.
///
/// [2: WPT-014] [2: WPT-015] [2: WPT-016]
#[test]
fn the_page_of_an_airport_is_as_in_the_figure() {
    let seen = seen(airport());
    let near = |is: f32, to: f32| assert!((is - to).abs() < 2.5, "{is} {to}");
    let of = |colour, word: &str, [x, y]: [f32; 2]| {
        let texts = texts(&seen, colour);
        let found = texts.iter().find(|(it, _)| it == word);
        let (_, at) = found.unwrap_or_else(|| panic!("{word} in {texts:?}"));
        near(at[0], BOX_X + x * ACROSS);
        near(at[1], 41.0 + (y - 11.0) * DOWN);
    };
    of(CYAN, "KLWC", [4.9, 51.0]);
    of(CYAN, "Lawrence Mun", [4.9, 70.2]);
    of(CYAN, "Lawrence KS", [4.9, 89.8]);
    of(WHITE, "Public", [107.5, 51.0]);
    of(WHITE, "KS", [4.9, 109.5]);
    of(WHITE, "UTC-6", [4.9, 163.0]);
    of(WHITE, "AVGAS", [143.9, 128.0]);
    of(WHITE, "JET", [144.0, 141.0]);
    of(CYAN, "01-19", [13.5, 205.0]);
    of(WHITE, "Hard Surface", [18.3, 244.3]);
    of(WHITE, "Lights", [18.3, 265.0]);
    of(WHITE, "ASOS", [5.0, 309.5]);
    of(CYAN, "ASOS", [5.0, 328.8]);
    of(WHITE, "CLEARANCE", [5.0, 348.0]);
    of(WHITE, "ILS 33", [5.0, 406.5]);
    of(WHITE, "123.800", [142.0, 387.5]);
    let measured = [[36.0, 177.0], [190.0, 278.0], [290.5, 461.5]];
    for ([_, top, _, foot], [from, to]) in boxes(&seen).zip(measured) {
        near(top, 41.0 + (from - 11.0) * DOWN);
        near(foot, 41.0 + (to - 11.0) * DOWN);
    }
}

/// One arrow is green for the runway behind this one, and there is none before it.
///
/// [2: WPT-015]
#[test]
fn an_arrow_tells_of_another_runway() {
    let green = airport::GREEN;
    let with = |place| {
        let mut page = airport();
        if let Some(Facts::Airport(facts)) = &mut page.facts {
            facts.runway = facts.runway.map(|runway| ShownRunway { place, ..runway });
        }
        areas(&seen(page), green)
    };
    let [first, last] = [with(0), with(1)];
    assert_eq!((first.len(), last.len()), (1, 1));
    assert!(first[0][0][0] > last[0][0][0]);
}

/// [2: WPT-018] [2: WPT-019] [2: WPT-020]
#[test]
fn an_airport_has_the_words_of_the_guide() {
    use RunwaySurface::{Dirt, Gravel, Hard, Sealed, Soft, Turf, Unknown, Water};
    let with = |change: &dyn Fn(&mut AirportFacts)| {
        let mut page = airport();
        if let Some(Facts::Airport(facts)) = &mut page.facts {
            change(facts);
        }
        page
    };
    for (kind, word) in [
        (Some(Kind::Public), "Public"),
        (Some(Kind::Military), "Military"),
        (Some(Kind::Private), "Private"),
        (Some(Kind::Heliport), "Heliport"),
        (None, "_______"),
    ] {
        has(with(&|facts| facts.kind = kind), &[word]);
    }
    let runway = |change: &dyn Fn(&mut ShownRunway)| {
        with(&|facts| {
            if let Some(runway) = &mut facts.runway {
                change(runway);
            }
        })
    };
    for (surface, word) in [
        (Hard, "Hard Surface"),
        (Turf, "Turf Surface"),
        (Sealed, "Sealed Surface"),
        (Gravel, "Gravel Surface"),
        (Dirt, "Dirt Surface"),
        (Soft, "Soft Surface"),
        (Unknown, "Unknown Surface"),
        (Water, "Water Surface"),
    ] {
        has(runway(&|runway| runway.surface = surface), &[word]);
    }
    for (lights, word) in [
        (RunwayLights::None, "No Lights"),
        (RunwayLights::PartTime, "Part Time Lights"),
        (RunwayLights::FullTime, "Full Time Lights"),
        (RunwayLights::Unknown, "Unknown Lights"),
        (RunwayLights::Piloted(122_800), "122.800"),
    ] {
        has(runway(&|runway| runway.lights = lights), &[word]);
    }
    for (has_fuel, word) in [
        (Some(true), "FUEL"),
        (Some(false), "NO FUEL"),
        (None, "_____"),
    ] {
        let page = with(&|facts| (facts.fuels, facts.has_fuel) = ([None; 3], has_fuel));
        has(page, &[word]);
    }
}

/// The sign that there is more to say has a column of its own, and leaves it only for more words.
///
/// [2: WPT-021]
#[test]
fn the_use_of_a_frequency_stands_before_it() {
    let signs = |usable, is_part_time, has_notes| {
        let mut page = airport();
        if let Some(Facts::Airport(facts)) = &mut page.facts {
            facts.frequencies = [None; 8];
            facts.frequencies[0] = Some(ShownFrequency {
                is_part_time,
                has_notes,
                ..frequency("Tower", 118_300, usable).unwrap()
            });
        }
        let sign = texts(&seen(page), MORE_LETTER);
        let mut words: Vec<_> = written(page)
            .into_iter()
            .chain(sign)
            .filter(|(_, at)| (at[1] - 498.9).abs() < 1.0)
            .collect();
        words.sort_by(|one, other| one.1[0].total_cmp(&other.1[0]));
        words
    };
    let line = |usable, is_part_time, has_notes| {
        let signs = signs(usable, is_part_time, has_notes);
        signs.into_iter().map(|(word, _)| word).collect::<Vec<_>>()
    };
    use FrequencyUse::{ReceiveOnly, TalkAndListen, TransmitOnly};
    assert_eq!(line(TalkAndListen, false, false), ["TOWER", "118.300"]);
    assert_eq!(line(ReceiveOnly, false, false), ["TOWER", "RX", "118.300"]);
    assert_eq!(line(TransmitOnly, false, false), ["TOWER", "TX", "118.300"]);
    let sign = |usable, is_part_time| signs(usable, is_part_time, true)[1].1[0];
    assert!((sign(TalkAndListen, false) - sign(ReceiveOnly, false)).abs() < 0.1);
    assert!(sign(ReceiveOnly, true) < sign(ReceiveOnly, false));
    assert_eq!(
        line(ReceiveOnly, true, true),
        ["TOWER", "i", "PT", "RX", "118.300"]
    );
}

/// [2: WPT-064]
#[test]
fn an_intersection_has_its_place_and_the_nearest_vor() {
    let page = intersection();
    has(
        page,
        &[
            "Intersection",
            "HORRO",
            "KS",
            "N",
            "38\u{b0}41.05'",
            "W",
            "095\u{b0}14.86'",
            "Nearest VOR",
            "TOP",
            "RAD",
            "147\u{b0}",
            "DIS",
            "30.6",
        ],
    );
    let without = WaypointPage {
        facts: Some(Facts::Intersection(None)),
        ..page
    };
    has(without, &["___\u{b0}", "__._"]);
}

/// [2: WPT-057] [2: WPT-058] [2: WPT-065] [2: WPT-066]
#[test]
fn a_navaid_has_its_class_its_frequency_and_the_nearest_airport() {
    has(
        navaid(Sort::Vor),
        &[
            "VOR",
            "BVO",
            "Lawrence Mun",
            "Lawrence KS",
            "VOR-DME",
            "Low Altitude",
            "8\u{b0}E",
            "KS",
            "36\u{b0}50.06'",
            "096\u{b0}01.11'",
            "117.90",
            "Nearest Airport",
            "KBVO",
            "173\u{b0}",
            "4.3",
        ],
    );
    let beacon = written(navaid(Sort::Ndb));
    has(
        navaid(Sort::Ndb),
        &[
            "NDB",
            "BVO",
            "Compass Locator (LOM)",
            "521.0",
            "KBVO",
            "173\u{b0}",
            "4.3",
        ],
    );
    // The variation is that of a range alone.
    assert!(beacon.iter().all(|(word, _)| word != "8\u{b0}E"));
    let with = |change: &dyn Fn(&mut Facts)| {
        let mut page = navaid(Sort::Vor);
        page.facts.iter_mut().for_each(change);
        page
    };
    for (is, word) in [
        (StationClass::High, "High Altitude"),
        (StationClass::Terminal, "Terminal"),
    ] {
        let page = with(&|facts| {
            if let Facts::Navaid { class, .. } = facts {
                *class = Some(is);
            }
        });
        has(page, &[word]);
    }
    for (is, word) in [(NavaidKind::Vortac, "VOR-TACAN"), (NavaidKind::Vor, "VOR")] {
        let mut page = navaid(Sort::Vor);
        page.waypoint.as_mut().unwrap().sends = Some(is);
        has(page, &[word]);
    }
    let west = with(&|facts| {
        if let Facts::Navaid { variation_deg, .. } = facts {
            *variation_deg = Some(-12.6);
        }
    });
    has(west, &["13\u{b0}W"]);
}

/// [2: WPT-067]
#[test]
fn a_visual_point_has_the_way_to_it() {
    has(
        visual_point(),
        &[
            "VRP",
            "AADIV",
            "Lawrence Mun",
            "KS",
            "BRG",
            "116\u{b0}",
            "DIS",
            "7.8",
            "54\u{b0}36.45'",
            "006\u{b0}00.60'",
        ],
    );
}

/// Whatever the cursor stands on is dark on cyan, and in the dark half of the flashing it is not.
#[test]
fn what_is_at_the_cursor_is_lit() {
    let lit = |cursor| {
        let at = |is_dark| {
            let page = WaypointPage {
                cursor: Some(cursor),
                is_dark,
                ..airport()
            };
            let words = texts(&seen(page), BLACK);
            words.into_iter().map(|(word, _)| word).collect::<Vec<_>>()
        };
        assert_eq!(at(true), Vec::<String>::new());
        at(false)
    };
    assert_eq!(lit(Cursor::Waypoint), ["KLWC"]);
    assert_eq!(lit(Cursor::Runway), ["01-19"]);
    assert_eq!(lit(Cursor::Lights), ["123.000"]);
    assert_eq!(lit(Cursor::Frequency(2)), ["121.825"]);
}
