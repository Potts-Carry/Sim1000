// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::navdata::{
    EmptyNavDb, FuelKind, NavPoint, PlaceName, PointKind, Region, TimeZone,
};
use avionics_base::readings::Bearing;
use sim_glass::Faces;
use sim1000_avionics::flight_display::{FlightDisplay, Window};
use sim1000_avionics::navigation_status::Ahead;
use sim1000_avionics::nearest::{Approach, Landing, NearestList, Nobody, Talk};
use sim1000_avionics::waypoint::Waypoint;
use sim1000_avionics::waypoint_page::{AirportFacts, Kind, Service};

use super::*;
use crate::seen::{At, Seen, Shape, instrument, texts};

/// The number of the window among the scenes of the flight display.
const SCENE: usize = 12;

fn waypoint(ident: &str) -> Waypoint {
    let point = NavPoint {
        name: PlaceName::new("Lakes Field").unwrap(),
        region: Region::new("N CEN USA").unwrap(),
        elevation_ft: Some(757.4),
        ..NavPoint::new(
            Ident::new(ident).unwrap(),
            PointKind::Airport,
            LatLon::new(39.123, -94.592_833),
        )
    };
    let mut waypoint = Waypoint::of_the_database(&point, &EmptyNavDb);
    waypoint.city = PlaceName::new("Lincoln").unwrap();
    waypoint
}

fn near(ident: &str, [bearing, distance_nm]: [f64; 2], landing: Landing) -> Option<Near> {
    let waypoint = waypoint(ident);
    Some(Near {
        ident: waypoint.ident,
        at: waypoint.at,
        sign: waypoint.sign(),
        landing: Some(landing),
        way: Ahead {
            distance_nm: Some(distance_nm),
            bearing: Some(Bearing(bearing)),
        },
    })
}

fn talk(service: &str, khz: u32) -> Option<Talk> {
    let service = Service::new(service).unwrap();
    Some(Talk { service, khz })
}

/// As in 02177-03b#fig-5-27, with other airports.
fn list() -> NearestWindow {
    let lines = [
        near(
            "KAAA",
            [180.0, 0.42],
            Landing {
                talk: talk("Tower", 133_300),
                longest_ft: Some(6_827.0),
                approach: Some(Approach::Instrument),
            },
        ),
        near(
            "KBBB",
            [329.0, 12.4],
            Landing {
                talk: None,
                longest_ft: None,
                approach: None,
            },
        ),
        near(
            "KCCC",
            [133.0, 9.96],
            Landing {
                talk: talk("Unicom", 122_800),
                longest_ft: Some(4_016.0),
                approach: Some(Approach::Satellites),
            },
        ),
    ];
    NearestWindow {
        list: NearestList {
            lines: Ok(lines),
            above: 0,
            all: 25,
            selected: 0,
            is_reckoned: false,
            may_lack: false,
        },
        cursor: Cursor::Ident,
        is_dark: false,
    }
}

fn shown(window: Window) -> Vec<Seen> {
    let display = FlightDisplay {
        window: Some(window),
        ..FlightDisplay::default()
    };
    instrument(&display, SCENE)
}

fn of_the_list(window: NearestWindow) -> Vec<Seen> {
    shown(Window::Nearest(window))
}

fn all(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let texts = texts(seen, colour).into_iter();
    texts.map(|(word, _)| word).collect()
}

/// Where a word begins, from the corner of the window.
fn place(seen: &[Seen], colour: Rgba8, word: &str) -> At {
    let texts = texts(seen, colour);
    let (_, [x, y]) = texts.iter().find(|(it, _)| it == word).unwrap();
    [x - FIELD.x, y - FIELD.y]
}

/// [2: WPT-033] [2: WPT-035] [2: WPT-036]
#[test]
fn an_airport_has_two_lines() {
    let seen = of_the_list(list());
    let cyan = all(&seen, CYAN);
    assert_eq!(
        cyan,
        ["Nearest Airports", "133.300", "KBBB", "KCCC", "122.800"]
    );
    // The first identifier is under the cursor.
    assert_eq!(all(&seen, BLACK), ["KAAA"]);
    let white = all(&seen, WHITE).concat();
    let lines = [
        "180\u{b0}0.4NMILSTOWERRWY6827FT",
        "329\u{b0}12NM___RWY____FT",
        "133\u{b0}10NMRNAUNICOMRWY4016FT",
    ];
    assert_eq!(white, lines.concat());
    // The two lines of an airport, and the same of the next one, as the figure has them.
    assert_eq!(place(&seen, BLACK, "KAAA"), [10.0, 38.5]);
    assert_eq!(place(&seen, CYAN, "KBBB"), [10.0, 101.5]);
    assert_eq!(place(&seen, CYAN, "KCCC"), [10.0, 164.5]);
    for (word, left_of_it) in [
        ("0.4", [172.5, 38.5]),
        ("ILS", [241.5, 38.5]),
        ("TOWER", [10.0, 69.0]),
        ("RWY", [181.5, 69.0]),
        ("6827", [217.5, 67.5]),
    ] {
        assert_eq!(place(&seen, WHITE, word), left_of_it, "{word}");
    }
    for (word, y) in [("133.300", 67.5), ("122.800", 193.5)] {
        assert_eq!(place(&seen, CYAN, word), [89.5, y], "{word}");
    }
    // A bearing ends there, whatever it is.
    for (word, y) in [("180\u{b0}", 38.5), ("329\u{b0}", 101.5)] {
        assert_eq!(place(&seen, WHITE, word), [156.0, y], "{word}");
    }
}

/// [2: SYS-448]
#[test]
fn a_bearing_from_true_north_has_its_letter_before_the_distance() {
    let faces = Faces::load().unwrap();
    let mut display = FlightDisplay {
        window: Some(Window::Nearest(list())),
        ..FlightDisplay::default()
    };
    display.units.north = North::True;
    let seen = instrument(&display, SCENE);
    let letters: Vec<_> = texts(&seen, WHITE);
    let letters = letters.iter().filter(|(word, _)| word == "T");
    let ends = letters.map(|(word, [x, _])| x + faces.width(SMALL.face, SMALL.size, word).unwrap());
    let ends: Vec<_> = ends.collect();
    assert_eq!(ends.len(), 3);
    assert!(ends.iter().all(|end| DISTANCE - end > 2.5), "{ends:?}");
}

/// [2: SYS-340]
#[test]
fn the_place_of_an_airport_can_have_seconds() {
    let mut display = FlightDisplay {
        window: Some(Window::Airport(one())),
        ..FlightDisplay::default()
    };
    display.units.position = PositionFormat::Seconds;
    let white = all(&instrument(&display, SCENE), WHITE);
    let words = ["39\u{b0}07'22.8\"", "094\u{b0}35'34.2\""];
    assert!(
        words.iter().all(|word| white.iter().any(|it| it == word)),
        "{white:?}"
    );
}

/// The bar is there while there are more than have room, and its thumb says which ones are shown.
///
/// [2: WPT-033]
#[test]
fn a_longer_list_has_a_bar() {
    let thumb = |above, all| {
        let window = list();
        let list = NearestList {
            above,
            selected: above,
            all,
            ..window.list
        };
        let seen = of_the_list(NearestWindow { list, ..window });
        let ends = |shape: &Shape| match shape {
            Shape::Area(corners) => {
                let [xs, ys] = [0, 1].map(|axis| corners.iter().map(move |at| at[axis]));
                let least = |all: &mut dyn Iterator<Item = f32>| all.fold(f32::MAX, f32::min);
                let most = |all: &mut dyn Iterator<Item = f32>| all.fold(f32::MIN, f32::max);
                let [left, right] = [least(&mut xs.clone()), most(&mut xs.clone())];
                let [top, foot] = [least(&mut ys.clone()), most(&mut ys.clone())];
                let is_it = right - left == 5.0 && left > FIELD.x + 290.0 && foot - top > 5.0;
                is_it.then_some([top - FIELD.y, foot - FIELD.y])
            }
            _ => None,
        };
        seen.iter().find_map(|it| ends(&it.shape))
    };
    assert_eq!(thumb(0, 3), None);
    let [top, foot] = thumb(0, 25).unwrap();
    // The figure has it from 31 to 53.
    assert!(
        (top - 31.0).abs() < 0.5 && (foot - 53.0).abs() < 1.0,
        "{top} {foot}"
    );
    let [_, foot] = thumb(22, 25).unwrap();
    assert!((foot - 209.0).abs() < 0.5, "{foot}");
}

#[test]
fn the_cursor_stands_on_the_airport_or_on_its_frequency() {
    let lit = |window| all(&of_the_list(window), BLACK);
    let base = list();
    assert_eq!(lit(base), ["KAAA"]);
    let on_frequency = NearestWindow {
        cursor: Cursor::Frequency,
        ..base
    };
    assert_eq!(lit(on_frequency), ["133.300"]);
    let is_dark = true;
    assert_eq!(lit(NearestWindow { is_dark, ..base }), [""; 0]);
    let further = NearestList {
        above: 4,
        selected: 6,
        ..base.list
    };
    let further = NearestWindow {
        list: further,
        ..on_frequency
    };
    assert_eq!(lit(further), ["122.800"]);
}

/// The first words are those of the guide.
///
/// [2: WPT-034] [2: WPT-108]
#[test]
fn a_list_without_airports_says_why() {
    for (why, words) in [
        (Nobody::NoneNear, "None Within 200nm"),
        (Nobody::NoneListed, "None in Database"),
        (Nobody::NoPosition, "NO GPS POSITION"),
        (Nobody::Unreadable, "Navigation database cannot be read."),
    ] {
        let window = list();
        let list = NearestList {
            lines: Err(why),
            all: 0,
            ..window.list
        };
        let seen = of_the_list(NearestWindow { list, ..window });
        assert_eq!(all(&seen, WHITE), [words]);
        assert_eq!(all(&seen, CYAN), ["Nearest Airports"]);
        assert_eq!(all(&seen, BLACK), [""; 0]);
    }
}

/// [2: WPT-108]
#[test]
fn a_list_that_may_lack_an_airport_says_so() {
    let window = list();
    assert_eq!(all(&of_the_list(window), AMBER), [""; 0]);
    let list = NearestList {
        may_lack: true,
        ..window.list
    };
    let seen = of_the_list(NearestWindow { list, ..window });
    assert_eq!(all(&seen, AMBER), ["INCOMPLETE"]);
}

#[test]
fn a_way_from_a_reckoned_place_is_amber() {
    let window = list();
    let list = NearestList {
        is_reckoned: true,
        ..window.list
    };
    let seen = of_the_list(NearestWindow { list, ..window });
    let amber = all(&seen, AMBER).concat();
    assert_eq!(amber, "180\u{b0}0.4NM329\u{b0}12NM133\u{b0}10NM");
}

fn facts() -> AirportFacts {
    AirportFacts {
        kind: Some(Kind::Public),
        fuels: [Some(FuelKind::Avgas), Some(FuelKind::Jet), None],
        has_fuel: Some(true),
        time_zone: None,
        runway: None,
        frequencies: [None; 8],
        above: 0,
        all: 0,
    }
}

fn one() -> AirportWindow {
    let zone = TimeZone {
        standard_min: -360,
        daylight: false,
    };
    AirportWindow {
        waypoint: waypoint("KAAA"),
        facts: Some(facts()),
        offset: Some(zone.written(0.0)),
        is_unreadable: false,
    }
}

/// [2: WPT-038]
#[test]
fn an_airport_has_a_window_of_its_own() {
    let seen = shown(Window::Airport(one()));
    let cyan = all(&seen, CYAN);
    assert_eq!(
        cyan,
        [
            "Airport Information",
            "KAAA",
            "Lincoln N CEN USA",
            "Lakes Field"
        ]
    );
    let white = all(&seen, WHITE);
    let words = [
        "N CEN USA",
        "Public",
        "UTC-6",
        "757",
        "FT",
        "AVGAS",
        "JET",
        "N",
        "39\u{b0}07.38'",
        "W",
        "094\u{b0}35.57'",
    ];
    assert_eq!(white, words);
    assert_eq!(all(&seen, BLACK), ["BACK"]);
    assert_eq!(place(&seen, WHITE, "Public"), [10.0, 93.5]);
    assert_eq!(place(&seen, WHITE, "JET"), [298.0, 141.5]);
}

/// Its name and its place come from the list.
#[test]
fn what_is_not_known_of_an_airport_is_a_line() {
    let mut there = waypoint("KAAA");
    there.city = PlaceName::EMPTY;
    let nothing = AirportWindow {
        waypoint: there,
        facts: None,
        offset: None,
        is_unreadable: false,
    };
    let region = "N CEN USA";
    let place = ["N", "39\u{b0}07.38'", "W", "094\u{b0}35.57'"];
    let seen = shown(Window::Airport(nothing));
    let lines = [region, "_______", "UTC___", "757", "FT", "_____"];
    assert_eq!(all(&seen, WHITE), [&lines[..], &place].concat());
    let unreadable = AirportWindow {
        is_unreadable: true,
        ..nothing
    };
    let seen = shown(Window::Airport(unreadable));
    let lines = [region, "Navigation database cannot be read."];
    assert_eq!(all(&seen, WHITE), [&lines[..], &place].concat());
}
