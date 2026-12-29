// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::navdata::{EmptyNavDb, NavPoint, PointKind};
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::setup::North;
use sim1000_avionics::trip_page::{FuelStats, Inputs, TripStats};
use sim1000_avionics::waypoint::{Duplicates, Waypoint};

use super::*;
use crate::seen::{Seen, Shape, areas, lines as strokes, right, texts};

mod entered;

const HOUR: u64 = 3_600;

const fn clock_at(hours: u64, minutes: u64) -> Option<Duration> {
    Some(Duration::from_secs(hours * HOUR + minutes * 60))
}

fn end_at(ident: &str) -> End {
    End::Waypoint(Ident::new(ident).unwrap())
}

/// The page after 02177-03b#fig-5-80. That one has a waypoint for the beginning, other times of the sun, dashes for
/// what needs the airspeed, and the safe altitude, which is not here.
fn page() -> TripPage {
    TripPage {
        mode: Mode::Manual,
        is_by_waypoints: false,
        plan: 0,
        legs: Legs::All,
        ends: [End::Here, end_at("KCOS")],
        inputs: Inputs {
            departure: clock_at(5, 5),
            ground_speed: Some(140.0),
            fuel_flow: Some(10.0),
            fuel: Some(53.0),
            airspeed: Some(110.0),
            altitude: Some(10_000.0),
            setting: Some(AltimeterSetting::InchesOfMercury { hundredths: 2_992 }),
            temperature: Some(-0.04),
        },
        departure: clock_at(5, 5),
        setting: Some(AltimeterSetting::InchesOfMercury { hundredths: 2_992 }),
        told_in: (TimeFormat::Utc, PressureUnit::Inches),
        is_speed_reckoned: false,
        is_way_reckoned: false,
        trip: TripStats {
            track: None,
            distance: Some(699.6),
            enroute: Some(Duration::from_secs(4 * HOUR + 59 * 60 + 59)),
            arrival: clock_at(10, 5),
            sun: [clock_at(13, 21), clock_at(23, 11)],
        },
        fuel: FuelStats {
            efficiency: Some(14.0),
            endurance: clock_at(5, 18),
            remaining: Some(6.3),
            remaining_endurance: clock_at(0, 38),
            required: Some(46.74),
            range: Some(742.0),
        },
        other: OtherStats {
            density_altitude: Some(10_300.4),
            airspeed: Some(128.0),
        },
        cursor: None,
        duplicates: None,
        way: Placed::default(),
    }
}

/// What the page shows, and what stands over it.
fn told(page: TripPage, units: Units) -> Vec<Vec<Seen>> {
    let scenes = right(&MultiFunctionDisplay {
        trip: Some(page),
        units,
        ..MultiFunctionDisplay::default()
    });
    scenes[6..].to_vec()
}

fn seen(page: TripPage) -> Vec<Seen> {
    told(page, Units::default()).remove(0)
}

/// Every text at this height from one place to another, from the left, with its colour.
fn between(seen: &[Seen], [from, to]: [f32; 2], y: f32) -> Vec<(String, Rgba8)> {
    let colours = [LABEL, WHITE, CYAN, AMBER, BLACK, IDLE];
    let all = colours
        .iter()
        .flat_map(|colour| texts(seen, *colour).into_iter().map(|text| (text, *colour)));
    let mut all: Vec<_> = all
        .filter(|((_, at), _)| (from..=to).contains(&at[0]) && (at[1] - y).abs() < 2.0)
        .collect();
    all.sort_by(|((_, a), _), ((_, b), _)| a[0].total_cmp(&b[0]));
    all.into_iter()
        .map(|((word, _), colour)| (word, colour))
        .collect()
}

/// A line of a column: its label, and its value with the unit.
fn line(seen: &[Seen], column: Column, number: usize) -> (String, String) {
    let all = between(seen, [column.label - 1.0, column.end], column.y(number));
    let label = all.iter().filter(|(_, colour)| *colour == LABEL);
    let value = all.iter().filter(|(_, colour)| *colour != LABEL);
    (
        label.map(|(word, _)| word.as_str()).collect(),
        value.map(|(word, _)| word.as_str()).collect(),
    )
}

fn column<const N: usize>(seen: &[Seen], column: Column) -> [(String, String); N] {
    core::array::from_fn(|number| line(seen, column, number))
}

fn lines<const N: usize>(lines: [(&str, &str); N]) -> [(String, String); N] {
    lines.map(|(label, value)| (label.to_owned(), value.to_owned()))
}

/// The words at the two fields of the plan, or at the two ends of the way.
fn words(seen: &[Seen], y: f32) -> Vec<(String, Rgba8)> {
    between(seen, [PLAN_X[0], LEFT.end], y)
}

/// [2: TRP-001] [2: TRP-003] [2: TRP-014] [2: TRP-015]
#[test]
fn every_value_has_its_label_and_its_unit() {
    let seen = seen(page());
    let left = [
        ("Departure Time", "05:05UTC"),
        ("Ground Speed", "140KT"),
        ("Fuel Flow", "10.0GAL/HR"),
        ("Fuel on Board", "53GAL"),
    ];
    assert_eq!(column(&seen, LEFT), lines(left));
    let right = [
        ("Calibrated Airspeed", "110KT"),
        ("Indicated Altitude", "10000FT"),
        ("Barometric Pressure", "29.92IN"),
        ("Total Air Temperature", "0\u{b0}C"),
    ];
    assert_eq!(column(&seen, RIGHT), lines(right));
    let trip = [
        ("Desired Track", "___\u{b0}"),
        ("Distance", "700NM"),
        ("ETE", "4+59"),
        ("ETA", "10:05UTC"),
        ("", ""),
        ("Sunrise", "13:21UTC"),
        ("Sunset", "23:11UTC"),
    ];
    assert_eq!(column(&seen, TRIP_LINES), lines(trip));
    let fuel = [
        ("Efficiency", "14.000NM/GAL"),
        ("Total Endurance", "5+18"),
        ("Remaining Fuel", "6GAL"),
        ("Remaining Endurance", "0+38"),
        ("Fuel Required", "46.7GAL"),
        ("Total Range", "742NM"),
    ];
    assert_eq!(column(&seen, FUEL_LINES), lines(fuel));
    let other = [("Density Altitude", "10300FT"), ("True Airspeed", "128KT")];
    assert_eq!(column(&seen, OTHER_LINES), lines(other));
    let mode = between(&seen, [MODE_X[0], RIGHT.end], MODE_Y);
    assert_eq!(mode[1], ("Manual".to_owned(), WHITE));
    let names = texts(&seen, WHITE);
    for name in ["Input Data", "Trip Stats", "Fuel Stats", "Other Stats"] {
        assert!(names.iter().any(|(it, _)| it == name), "{name}");
    }
}

/// [2: TRP-040]
#[test]
fn what_nobody_knows_has_dashes() {
    let mut shown = page();
    shown.inputs = Inputs::default();
    shown.departure = None;
    shown.setting = None;
    shown.trip = TripStats::default();
    shown.fuel = FuelStats::default();
    shown.other = OtherStats::default();
    shown.ends = [End::Unknown; 2];
    let nothing = seen(shown);
    let values = |seen: &[Seen], from: Column, many: usize| -> Vec<String> {
        (0..many).map(|number| line(seen, from, number).1).collect()
    };
    let left = ["__:__UTC", "___KT", "___._GAL/HR", "___GAL"];
    assert_eq!(values(&nothing, LEFT, 4), left);
    let right = ["___KT", "_____FT", "__.__IN", "___\u{b0}C"];
    assert_eq!(values(&nothing, RIGHT, 4), right);
    let trip = [
        "___\u{b0}",
        "____NM",
        "_+__",
        "__:__UTC",
        "",
        "__:__UTC",
        "__:__UTC",
    ];
    assert_eq!(values(&nothing, TRIP_LINES, 7), trip);
    let fuel = [
        "__.___NM/GAL",
        "_+__",
        "___GAL",
        "_+__",
        "___._GAL",
        "____NM",
    ];
    assert_eq!(values(&nothing, FUEL_LINES, 6), fuel);
    assert_eq!(values(&nothing, OTHER_LINES, 2), ["______FT", "___KT"]);
    let dashes = ("______".to_owned(), WHITE);
    assert_eq!(words(&nothing, WAY_Y), [dashes.clone(), dashes]);
    shown.told_in.1 = PressureUnit::Hectopascals;
    assert_eq!(line(&seen(shown), RIGHT, 2).1, "____HPA");
}

/// [2: TRP-014 limit] [2: TRP-015 limit] [2: TRP-044]
#[test]
fn far_and_near_ways_have_their_own_forms() {
    let of = |distance, seconds| {
        let mut shown = page();
        shown.trip = TripStats {
            distance: Some(distance),
            enroute: Some(Duration::from_secs(seconds)),
            track: Some(7),
            ..shown.trip
        };
        let seen = seen(shown);
        [0, 1, 2].map(|number| line(&seen, TRIP_LINES, number).1)
    };
    assert_eq!(of(99.94, 59 * 60 + 59), ["007\u{b0}", "99.9NM", "59:59"]);
    assert_eq!(of(100.0, 3_600), ["007\u{b0}", "100NM", "1+00"]);
    assert_eq!(of(9_999.4, 59), ["007\u{b0}", "9999NM", "00:59"]);
    assert_eq!(of(10_000.0, 45 * 3_600), ["007\u{b0}", "____NM", "45+00"]);
}

/// [2: SYS-339] [2: SYS-342] [2: TRP-016]
#[test]
fn the_values_are_in_the_units_of_the_crew() {
    let mut shown = page();
    shown.told_in = (TimeFormat::LocalTwelve, PressureUnit::Hectopascals);
    shown.setting = Some(AltimeterSetting::Hectopascals { whole: 1_013 });
    let units = Units {
        north: North::True,
        temperature: TemperatureUnit::Fahrenheit,
        ..Units::default()
    };
    let seen = told(shown, units).remove(0);
    assert_eq!(line(&seen, TRIP_LINES, 0).1, "___\u{b0}T");
    assert_eq!(line(&seen, TRIP_LINES, 3).1, "10:05AM");
    assert_eq!(line(&seen, TRIP_LINES, 6).1, "11:11PM");
    assert_eq!(line(&seen, LEFT, 0).1, "05:05AM");
    assert_eq!(line(&seen, RIGHT, 2).1, "1013HPA");
    assert_eq!(line(&seen, RIGHT, 3).1, "32\u{b0}F");
    shown.setting = Some(AltimeterSetting::Standard);
    let seen = told(shown, units).remove(0);
    assert_eq!(line(&seen, RIGHT, 2).1, "STD");
}

/// [2: TRP-044]
#[test]
fn what_the_crew_chooses_the_way_with_is_cyan() {
    let mut shown = page();
    let of = |shown: TripPage| [PLAN_Y, WAY_Y].map(|y| words(&seen(shown), y));
    let word = |word: &str, colour| (word.to_owned(), colour);
    let [plan, ends] = of(shown);
    let first = [
        word("FPL", LABEL),
        word("00", CYAN),
        word("LEG", LABEL),
        word("REM", CYAN),
    ];
    assert_eq!(plan, first);
    assert_eq!(ends, [word("P.POS", WHITE), word("KCOS", WHITE)]);
    for (plan, legs, want) in [
        (4, Legs::All, ["04", "CUM"]),
        (12, Legs::Leg(3), ["12", "03"]),
    ] {
        (shown.plan, shown.legs) = (plan, legs);
        let [plan, _] = of(shown);
        assert_eq!(
            [&plan[1], &plan[3]],
            [&word(want[0], CYAN), &word(want[1], CYAN)]
        );
    }
    shown.is_by_waypoints = true;
    let [plan, ends] = of(shown);
    assert!(plan.iter().all(|(_, colour)| *colour == IDLE), "{plan:?}");
    assert_eq!(ends, [word("P.POS", CYAN), word("KCOS", CYAN)]);
    shown.ends = [End::Unknown; 2];
    assert_eq!(of(shown)[1], [word("______", CYAN), word("______", CYAN)]);
}

/// [2: TRP-030] [2: TRP-044] [2: MAP-239]
#[test]
fn a_value_has_the_colour_of_where_it_comes_from() {
    let colour = |shown: TripPage, column: Column, number: usize| {
        let seen = seen(shown);
        let all = between(&seen, [column.label - 1.0, column.end], column.y(number));
        let mut colours: Vec<_> = all.into_iter().map(|(_, colour)| colour).collect();
        colours.dedup();
        assert_eq!((colours.len(), colours[0]), (2, LABEL), "{colours:?}");
        colours[1]
    };
    let mut shown = page();
    assert_eq!(colour(shown, LEFT, 1), CYAN);
    assert_eq!(colour(shown, TRIP_LINES, 1), WHITE);
    shown.mode = Mode::Automatic;
    assert_eq!(colour(shown, LEFT, 1), WHITE);
    shown.trip.track = Some(7);
    // Which of them go by the speed over the ground, by the place of the aircraft, and by either.
    let (trip, fuel) = (
        ["course", "way", "", "", "blank", "", ""],
        ["speed", "", "", "", "", "speed"],
    );
    for (is_speed_reckoned, is_way_reckoned) in [(false, false), (true, false), (false, true)] {
        (shown.is_speed_reckoned, shown.is_way_reckoned) = (is_speed_reckoned, is_way_reckoned);
        let want = |by: &str| match by {
            "course" => WHITE,
            "way" if !is_way_reckoned => WHITE,
            "speed" if !is_speed_reckoned => WHITE,
            _ if is_way_reckoned || is_speed_reckoned => AMBER,
            _ => WHITE,
        };
        for (number, by) in trip
            .into_iter()
            .enumerate()
            .filter(|(_, by)| *by != "blank")
        {
            assert_eq!(colour(shown, TRIP_LINES, number), want(by), "{number}");
        }
        for (number, by) in fuel.into_iter().enumerate() {
            let want = if number == 1 { WHITE } else { want(by) };
            assert_eq!(colour(shown, FUEL_LINES, number), want, "{number}");
        }
        let speed = if is_speed_reckoned { AMBER } else { WHITE };
        assert_eq!(colour(shown, LEFT, 1), speed);
        assert_eq!(colour(shown, LEFT, 2), WHITE);
        assert_eq!(colour(shown, OTHER_LINES, 1), WHITE);
    }
    // The course of a leg of the plan does not go by the place of the aircraft. That of a way from there does.
    shown.is_by_waypoints = true;
    assert_eq!(colour(shown, TRIP_LINES, 0), AMBER);
    shown.is_way_reckoned = false;
    assert_eq!(colour(shown, TRIP_LINES, 0), WHITE);
}

/// The arrow leads to the second of the two names, and the small map has its frame, though nothing in it yet.
#[test]
fn an_arrow_leads_from_the_one_end_to_the_other() {
    let seen = seen(page());
    let arrow = strokes(&seen, WHITE, 1.5);
    let barbs = arrow.iter().filter(|[from, to]| from[1] != to[1]);
    let barbs: Vec<_> = barbs.collect();
    assert_eq!(barbs.len(), 2);
    for [from, to] in barbs {
        assert_eq!(*to, [ARROW[1], WAY_Y]);
        assert!(from[0] < to[0]);
    }
    let frame = seen.iter().filter_map(|it| match &it.shape {
        Shape::Line(corners, 1.0) if it.colour == EDGE => Some(corners),
        _ => None,
    });
    let corners: Vec<_> = frame.flatten().collect();
    for want in [[MAP.x, MAP.y], [MAP.x + MAP.w, MAP.y + MAP.h]] {
        let is_there = |at: &&[f32; 2]| at.iter().zip(want).all(|(at, to)| (at - to).abs() < 0.1);
        assert!(corners.iter().copied().any(|at| is_there(&at)), "{want:?}");
    }
}

#[test]
fn the_cursor_is_dark_on_cyan_while_it_is_bright() {
    for (field, is_by_waypoints, words) in [
        (Field::Plan, false, "00"),
        (Field::Legs, false, "REM"),
        (Field::From, true, "P.POS"),
        (Field::To, true, "KCOS"),
        (Field::GroundSpeed, false, "140KT"),
        (Field::Temperature, false, "0\u{b0}C"),
    ] {
        for is_dark in [false, true] {
            let mut shown = page();
            shown.is_by_waypoints = is_by_waypoints;
            shown.cursor = Some(Cursor {
                field,
                entry: Entry::Nothing,
                is_dark,
            });
            let seen = seen(shown);
            let dark = texts(&seen, BLACK).into_iter().map(|(word, _)| word);
            let want = if is_dark { ("", 0) } else { (words, 1) };
            let has = (dark.collect::<String>(), areas(&seen, CYAN).len());
            assert_eq!((has.0.as_str(), has.1), want, "{field:?}");
            if is_by_waypoints && !is_dark {
                // It has room for the longest name.
                let ground = areas(&seen, CYAN).remove(0);
                let ends = ground.iter().map(|corner| corner[0]);
                let wide = ends.clone().fold(f32::MIN, f32::max) - ends.fold(f32::MAX, f32::min);
                assert!((wide - 6.0 * ROOM[0]).abs() < 0.1, "{wide}");
            }
        }
    }
}

/// [2: TRP-037]
#[test]
fn the_waypoints_with_one_name_stand_in_a_window_of_their_own() {
    let ident = Ident::new("BAN").unwrap();
    let of = |kind| {
        let point = NavPoint::new(ident, kind, LatLon::new(1.0, 1.0));
        Waypoint::of_the_database(&point, &EmptyNavDb)
    };
    let mut shown = page();
    assert_eq!(told(shown, Units::default()).len(), 1);
    shown.duplicates = Some(Duplicates {
        ident,
        near: LatLon::new(0.0, 0.0),
        lines: [
            Some(of(PointKind::Airport)),
            Some(of(PointKind::Vor)),
            None,
            None,
        ],
        above: 0,
        all: 2,
        selected: 0,
    });
    let scenes = told(shown, Units::default());
    let window = texts(scenes.last().unwrap(), WHITE);
    for word in ["Waypoint", "Duplicates", "BAN", "APT", "VOR"] {
        assert!(
            window.iter().any(|(it, _)| it == word),
            "{word} in {window:?}"
        );
    }
}
