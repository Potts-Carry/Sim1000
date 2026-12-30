// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use avionics_base::memory::{Ident, Name};
use avionics_base::navdata::{
    ApproachGuidance, EmptyNavDb, FrequencyUse, NavPoint, NavaidKind, PlaceName, PointKind, Region,
    RunwayLights, RunwaySurface, StationClass,
};
use avionics_base::readings::Bearing;
use sim_glass::Faces;
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::navigation_status::Ahead;
use sim1000_avionics::nearest::{NearestList, Nobody};
use sim1000_avionics::nearest_page::{ApproachList, LINES as MOST, ShownApproach};
use sim1000_avionics::waypoint_page::{AirportFacts, Service, ShownFrequency, ShownRunway};

use super::*;
use crate::colours::ORANGE;
use crate::multi_function_display::named_box::tests::boxes;
use crate::seen::{At, Seen, Shape, areas, right, texts};
use crate::waypoint_sign::PURPLE;

mod airspaces;
mod of_an_airport;
mod units;

pub(in crate::multi_function_display) fn waypoint(
    ident: &str,
    kind: PointKind,
    [name, city, region]: [&str; 3],
) -> Waypoint {
    let point = NavPoint {
        name: PlaceName::new(name).unwrap(),
        region: Region::new(region).unwrap(),
        elevation_ft: Some(1_073.2),
        khz: Some(if kind == PointKind::Ndb { 521 } else { 117_800 }),
        ..NavPoint::new(
            Ident::new(ident).unwrap(),
            kind,
            LatLon::new(39.120_333, -95.687),
        )
    };
    let mut waypoint = Waypoint::of_the_database(&point, &EmptyNavDb);
    waypoint.city = PlaceName::new(city).unwrap();
    waypoint
}

/// A page with these around, of which the first is selected and is this waypoint.
pub(in crate::multi_function_display) fn page(
    sort: Sort,
    waypoint: Waypoint,
    ways: &[(&str, [f64; 2])],
) -> NearestPage {
    let mut lines = [None; MOST];
    for (line, (ident, [bearing, distance_nm])) in lines.iter_mut().zip(ways) {
        *line = Some(Near {
            ident: Ident::new(ident).unwrap(),
            at: waypoint.at,
            sign: waypoint.sign(),
            landing: None,
            way: Ahead {
                distance_nm: Some(*distance_nm),
                bearing: Some(Bearing(*bearing)),
            },
        });
    }
    NearestPage {
        sort,
        list: NearestList {
            lines: Ok(lines),
            above: 0,
            all: ways.len(),
            selected: 0,
            is_reckoned: false,
            may_lack: false,
        },
        selected: Some(Selected {
            waypoint,
            facts: None,
            approaches: None,
            references: [None; 2],
            is_unreadable: false,
        }),
        cursor: None,
        is_dark: false,
    }
}

fn told(page: &mut NearestPage) -> &mut Selected {
    page.selected.as_mut().unwrap()
}

/// As in the picture of 02177-03b#fig-5-33 with the beacons.
fn beacons() -> NearestPage {
    let ways = [
        ("TO", [165.0, 20.7]),
        ("FNB", [11.0, 38.2]),
        ("JZ", [135.0, 43.9]),
    ];
    let mut beacon = waypoint("TO", PointKind::Ndb, ["Biloy", "Topeka", "KS"]);
    beacon.sends = Some(NavaidKind::Locator);
    let mut page = page(Sort::Ndbs, beacon, &ways);
    told(&mut page).facts = Some(Facts::Navaid {
        class: Some(StationClass::Locator),
        variation_deg: None,
        airport: None,
    });
    page
}

fn ranges() -> NearestPage {
    let mut range = waypoint("TOP", PointKind::Vor, ["Topeka", "Topeka", "KS"]);
    range.sends = Some(NavaidKind::Vortac);
    let mut page = page(Sort::Vors, range, &[("TOP", [142.0, 14.4])]);
    told(&mut page).facts = Some(Facts::Navaid {
        class: Some(StationClass::Low),
        variation_deg: Some(5.0),
        airport: None,
    });
    page
}

fn own() -> NearestPage {
    let point = waypoint("BELARE", PointKind::User, ["ICT053 / 9", "", ""]);
    let mut page = page(Sort::UserPoints, point, &[("BELARE", [223.0, 138.2])]);
    told(&mut page).references[0] = Some(Beside {
        waypoint: waypoint("ICT", PointKind::Vor, ["Wichita", "", ""]),
        way: Ahead {
            distance_nm: Some(9.3),
            bearing: Some(Bearing(53.4)),
        },
    });
    page
}

fn intersections() -> NearestPage {
    let fix = waypoint("DIGGY", PointKind::Fix, ["", "", "KS"]);
    let mut page = page(Sort::Intersections, fix, &[("DIGGY", [286.0, 0.6])]);
    told(&mut page).facts = Some(Facts::Intersection(Some(Beside {
        waypoint: waypoint("TOP", PointKind::Vor, ["Topeka", "", ""]),
        way: Ahead {
            distance_nm: Some(19.4),
            bearing: Some(Bearing(8.0)),
        },
    })));
    page
}

fn visual_points() -> NearestPage {
    let point = waypoint(
        "VPKTU",
        PointKind::VisualPoint,
        ["Turner Hall", "", "N CEN USA"],
    );
    page(Sort::VisualPoints, point, &[("VPKTU", [118.0, 40.9])])
}

/// What is drawn of a page.
fn seen(page: NearestPage) -> Vec<Seen> {
    let display = MultiFunctionDisplay {
        nearest: Some(Nearby::Waypoints(page)),
        ..MultiFunctionDisplay::default()
    };
    right(&display).pop().unwrap()
}

/// The words of a page in this colour, with the place of each.
fn words(page: NearestPage, colour: Rgba8) -> Vec<(String, At)> {
    texts(&seen(page), colour)
}

/// Where this word stands.
#[track_caller]
fn find(words: &[(String, At)], word: &str) -> At {
    let found = words.iter().find(|(it, _)| it == word);
    found.unwrap_or_else(|| panic!("{word} in {words:?}")).1
}

#[track_caller]
fn near(is: f32, to: f32) {
    assert!((is - to).abs() < 2.0, "{is} {to}");
}

/// Asks that the words stand there, in pixels of a picture whose boxes begin at this pixel and which is one pixel for
/// one unit.
#[track_caller]
fn stand(all: &[(String, At)], left: f32, wanted: &[(&str, At)]) {
    for (word, [x, y]) in wanted {
        let at = find(all, word);
        near(at[0], 745.1 + (x - left) * 1.0115);
        near(at[1], *y);
    }
}

fn edges(page: NearestPage) -> Vec<[f32; 2]> {
    let seen = seen(page);
    boxes(&seen).map(|[_, top, _, foot]| [top, foot]).collect()
}

/// [2: WPT-072] [2: WPT-077] [2: WPT-080]
#[test]
fn the_page_of_the_beacons_is_as_in_the_figure() {
    let white = words(beacons(), WHITE);
    let cyan = words(beacons(), CYAN);
    // The picture begins 64 units below the upper edge of the display.
    let down = 64.4;
    let line = |x, y: f32| [x, y + down];
    let idents = [("TO", 38.0), ("FNB", 68.0), ("JZ", 98.0)];
    for (ident, y) in idents {
        stand(&cyan, 14.0, &[(ident, line(44.0, y))]);
    }
    let ways = [
        ("165°", line(165.0, 38.0)),
        ("011°", line(165.0, 68.0)),
        ("135°", line(165.0, 98.0)),
        ("Biloy", line(21.0, 436.0)),
        ("Topeka KS", line(21.0, 466.0)),
        ("Compass Locator (LOM)", line(21.0, 495.5)),
        ("521.0", line(61.0, 614.0)),
    ];
    stand(&white, 14.0, &ways);
    // The distance ends at the same place in each line.
    for (ends, word) in [(0, "20.7"), (1, "38.2"), (2, "43.9")] {
        near(find(&white, word)[1], 101.8 + 30.0 * ends as f32);
    }
    let measured = [[79.3, 453.3], [476.8, 631.3], [654.8, 698.8]];
    for (is, to) in edges(beacons()).iter().zip(measured) {
        near(is[0], to[0]);
        near(is[1], to[1]);
    }
    assert_eq!(edges(beacons()).len(), 3);
}

/// The two columns stand apart for every bearing and distance.
#[test]
fn the_bearing_does_not_run_into_the_distance() {
    let faces = Faces::load().unwrap();
    for way in [[288.0, 20.8], [88.0, 9.8], [188.0, 199.0]] {
        for mut page in [beacons(), of_an_airport::airports()] {
            let line = page.list.lines.as_mut().unwrap()[0].as_mut().unwrap();
            line.way.bearing = Some(Bearing(way[0]));
            line.way.distance_nm = Some(way[1]);
            let white = words(page, WHITE);
            let mut line: Vec<_> = white
                .iter()
                .filter(|(_, at)| (at[1] - FIRST).abs() < 5.0)
                .collect();
            line.sort_by(|one, other| one.1[0].total_cmp(&other.1[0]));
            let [bearing, distance, unit] = line[..] else {
                panic!("{line:?}");
            };
            let wide = faces.width(WAY.face, WAY.size, &bearing.0).unwrap();
            let gap = distance.1[0] - bearing.1[0] - wide;
            assert!(gap > 2.5, "{gap} between {bearing:?} and {distance:?}");
            assert_eq!(unit.0, "NM");
        }
    }
}

/// Its middle is at the middle of the line, and it is as long as the figure has it.
#[test]
fn the_arrow_stands_at_the_waypoint_that_is_selected() {
    for selected in [0, 2] {
        let mut page = beacons();
        page.list.selected = selected;
        let seen = seen(page);
        let arrow = areas(&seen, WHITE);
        let (across, down): (Vec<_>, Vec<_>) =
            arrow.iter().flatten().map(|[x, y]| (*x, *y)).unzip();
        let low = |all: &[f32]| all.iter().copied().fold(f32::MAX, f32::min);
        let high = |all: &[f32]| all.iter().copied().fold(f32::MIN, f32::max);
        near(low(&across), 753.5);
        near(high(&across), 768.0);
        let middle = f32::midpoint(low(&down), high(&down));
        near(middle, 101.8 + 30.0 * selected as f32);
    }
}

/// [2: WPT-073] [2: WPT-079] [2: WPT-081]
#[test]
fn a_vor_has_its_class_the_variation_there_and_a_frequency_in_a_frame() {
    let white = words(ranges(), WHITE);
    let lines = [
        ("Topeka", LINES[0]),
        ("Topeka KS", LINES[1]),
        ("Low Altitude", LINES[2]),
        ("5°E", LINES[2]),
    ];
    for (word, y) in lines {
        near(find(&white, word)[1], y);
    }
    assert!(find(&white, "5°E")[0] > find(&white, "Low Altitude")[0]);
    let sent = find(&white, "117.80");
    near(sent[1], 678.8);
    // The frame is there around it, and is filled under the cursor.
    let lit = |is_dark| {
        let mut page = ranges();
        page.cursor = Some(Cursor::Frequency(0));
        page.is_dark = is_dark;
        page
    };
    assert_eq!(words(lit(false), BLACK), [(String::from("117.80"), sent)]);
    assert_eq!(words(lit(true), BLACK), []);
    assert_eq!(words(lit(true), WHITE), white);
}

/// [2: WPT-075] [2: WPT-082]
#[test]
fn a_waypoint_of_the_crew_is_told_from_a_navaid() {
    let white = words(own(), WHITE);
    let line = |x, y: f32| [x, y + 63.4];
    let wanted = [
        ("ICT053 / 9", line(15.0, 437.0)),
        ("ICT", line(15.0, 555.0)),
        ("053.4°", line(32.0, 584.0)),
        ("______", line(15.0, 614.0)),
        ("___._°", line(32.0, 643.0)),
    ];
    stand(&white, 8.0, &wanted);
    near(find(&white, "9.3")[1], 584.0 + 63.4);
    // Almost north is north.
    let mut north = own();
    let from = told(&mut north).references[0].as_mut().unwrap();
    from.way.bearing = Some(Bearing(359.97));
    find(&words(north, WHITE), "360.0°");
    let mut both = own();
    let references = &mut told(&mut both).references;
    references[1] = references[0];
    let lines = words(both, WHITE);
    assert_eq!(lines.iter().filter(|(word, _)| word == "ICT").count(), 2);
    // Without a navaid both have lines.
    let mut alone = own();
    told(&mut alone).references[0] = None;
    let lines = words(alone, WHITE);
    let empty = lines.iter().filter(|(word, _)| word == "___._°");
    assert_eq!(empty.count(), 2);
}

/// [2: WPT-071] [2: WPT-074]
#[test]
fn an_intersection_has_a_vor_and_a_visual_point_its_country() {
    let white = words(intersections(), WHITE);
    let [first, second] = REFERENCE_Y;
    for (word, y) in [
        ("TOP", first),
        ("117.80", first),
        ("008°", second),
        ("19.4", second),
    ] {
        near(find(&white, word)[1], y);
    }
    let mut alone = intersections();
    told(&mut alone).facts = Some(Facts::Intersection(None));
    find(&words(alone, WHITE), "___.__");
    let mut broken = intersections();
    (told(&mut broken).facts, told(&mut broken).is_unreadable) = (None, true);
    find(&words(broken, WHITE), UNREADABLE);

    let white = words(visual_points(), WHITE);
    near(find(&white, "Turner Hall")[1], LINES[0]);
    near(find(&white, "N CEN USA")[1], LINES[1]);
    // The box ends close below the longitude, as in 02177-03b#fig-5-33.
    near(find(&white, "W")[1], 530.0 + 52.8);
    near(edges(visual_points())[1][1], 547.0 + 52.8);
}

/// [2: WPT-071 normal] [2: WPT-072 normal] [2: WPT-073 normal] [2: WPT-074 normal] [2: WPT-075 normal]
#[test]
fn each_page_has_its_boxes() {
    // A name is in the middle of the upper edge of its box.
    let named = |page: NearestPage| -> Vec<_> {
        let (white, edges) = (words(page, WHITE), edges(page));
        let of = |[top, _]: &[f32; 2]| {
            let mut names = white.iter().filter(|(_, at)| (at[1] - top).abs() < 0.1);
            (names.next().unwrap().0.clone(), names.next())
        };
        let names = edges.iter().map(of);
        names
            .map(|(name, other)| {
                assert_eq!(other, None);
                name
            })
            .collect()
    };
    let told = "Information";
    let sent = "Frequency";
    assert_eq!(
        named(intersections()),
        ["Nearest INT", told, "Reference VOR"]
    );
    assert_eq!(named(beacons()), ["Nearest NDB", told, sent]);
    assert_eq!(named(ranges()), ["Nearest VOR", told, sent]);
    assert_eq!(named(visual_points()), ["Nearest VRP", told]);
    assert_eq!(named(own()), ["Nearest User", told, "Reference Waypoints"]);
}

/// [2: WPT-044 normal] [2: WPT-076] [2: WPT-108 normal]
#[test]
fn an_empty_list_says_why() {
    for (why, words_of_it) in [
        (Nobody::NoneNear, "None Within 200nm"),
        (Nobody::NoneListed, "None in Database"),
        (Nobody::NoPosition, "NO GPS POSITION"),
        (Nobody::Unreadable, UNREADABLE),
    ] {
        let mut page = ranges();
        page.list.lines = Err(why);
        (page.list.all, page.selected) = (0, None);
        let white = words(page, WHITE);
        near(find(&white, words_of_it)[1], FIRST);
        let nothing = white.iter().filter(|(word, _)| word == NOTHING);
        assert_eq!(nothing.count(), 3);
        find(&white, "___.__");
    }
    let mut page = ranges();
    assert_eq!(words(page, AMBER), []);
    page.list.may_lack = true;
    find(&words(page, AMBER), INCOMPLETE);
}

/// While the aircraft's place is only reckoned the way to each waypoint is amber, and nothing else.
///
/// [2: MAP-229]
#[test]
fn a_way_from_a_reckoned_place_is_amber() {
    let airports = of_an_airport::airports();
    for page in [
        beacons(),
        ranges(),
        own(),
        intersections(),
        visual_points(),
        airports,
    ] {
        let mut lost = page;
        lost.list.is_reckoned = true;
        let amber = words(lost, AMBER);
        let lines = page.list.lines.unwrap().iter().flatten().count();
        // Direction, distance and unit.
        assert_eq!(amber.len(), 3 * lines, "{amber:?}");
        let white = words(page, WHITE);
        assert!(amber.iter().all(|word| white.contains(word)));
        let left = words(lost, WHITE);
        assert_eq!(left.len() + amber.len(), white.len());
        assert_eq!(words(lost, CYAN), words(page, CYAN));
    }
}

/// [2: WPT-078]
#[test]
fn each_sort_of_waypoint_has_its_sign_in_the_line() {
    let around = |page: NearestPage, colour| -> Vec<Seen> {
        let here = |one: &Seen| {
            let points = match &one.shape {
                Shape::Area(corners) | Shape::Line(corners, _) => corners.clone(),
                Shape::Arc(middle, ..) | Shape::Disc(middle, _) => vec![*middle],
                _ => Vec::new(),
            };
            let near = |[x, y]: &At| (x - SIGN_X).abs() < 9.0 && (y - FIRST).abs() < 9.0;
            one.colour == colour && !points.is_empty() && points.iter().all(near)
        };
        seen(page).into_iter().filter(here).collect()
    };
    // An eye: dots around a ring, and a dash on either side.
    let eye = around(beacons(), PURPLE);
    let of = |eye: &[Seen]| {
        let all = |is: fn(&Shape) -> bool| eye.iter().filter(|one| is(&one.shape)).count();
        [
            all(|shape| matches!(shape, Shape::Disc(..))),
            all(|shape| matches!(shape, Shape::Arc(..))),
            all(|shape| matches!(shape, Shape::Area(_))),
        ]
    };
    assert_eq!(of(&eye), [20, 1, 2]);
    // Another beacon has two rings of dots, and a cross in the middle.
    let mut beacon = beacons();
    let line = &mut beacon.list.lines.as_mut().unwrap()[0];
    line.as_mut().unwrap().sign.sends = Some(NavaidKind::Ndb);
    assert_eq!(of(&around(beacon, PURPLE)), [26, 0, 2]);
    // The arms of a VORTAC around its hexagon.
    assert_eq!(around(ranges(), CYAN).len(), 4);
    let orange = around(visual_points(), ORANGE);
    assert_eq!(orange.len(), 9);
    assert_eq!(around(own(), ORANGE).len(), 1);
}

/// Under the cursor a waypoint is dark on cyan, in the lit half of its flashing.
#[test]
fn the_cursor_stands_on_the_waypoint_that_is_selected() {
    let mut page = beacons();
    page.list.selected = 1;
    page.cursor = Some(Cursor::Waypoint);
    let black = words(page, BLACK);
    assert_eq!(black.len(), 1);
    assert_eq!(black[0].0, "FNB");
    page.is_dark = true;
    assert_eq!(words(page, BLACK), []);
    assert_eq!(words(page, CYAN), words(beacons(), CYAN));
}
