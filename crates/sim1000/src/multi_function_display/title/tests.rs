// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::memory::Ident;
use sim1000_avionics::data_bar::Item;
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::pages::Group;
use sim1000_avionics::setup::{North, TemperatureUnit, TimeFormat};

use super::*;
use crate::colours::AMBER;
use crate::seen::{right, texts};

type Words = Vec<(String, [f32; 2])>;

/// The names of the fields, their figures, and the title.
fn told(shown: &MultiFunctionDisplay) -> [Words; 3] {
    let scenes = right(shown);
    [LABEL, MAGENTA, CYAN].map(|colour| texts(&scenes[1], colour))
}

fn words(placed: &Words) -> Vec<&str> {
    placed.iter().map(|(word, _)| word.as_str()).collect()
}

/// The bar with these fields.
fn with(data: [(Item, Says); 4]) -> MultiFunctionDisplay {
    MultiFunctionDisplay {
        data: data.map(|(item, says)| Placed::Measured(Datum { item, says })),
        ..MultiFunctionDisplay::default()
    }
}

/// The fields that there are at first.
fn first(speed: f64, course: Option<u16>, track: u16, time: Option<u64>) -> MultiFunctionDisplay {
    with([
        (Item::GroundSpeed, Says::Speed(Some(speed))),
        (Item::DesiredTrack, Says::Direction(course)),
        (Item::Track, Says::Direction(Some(track))),
        (Item::TimeEnroute, Says::Time(time.map(Duration::from_secs))),
    ])
}

/// [2: MAP-040, MAP-045, MAP-050, MAP-054, MAP-059]
#[test]
fn four_fields_stand_from_left_to_right_with_lines_for_what_is_not_known() {
    let [names, figures, _] = told(&first(115.6, None, 360, None));
    assert_eq!(words(&names), ["GS", "DTK", "TRK", "ETE"]);
    let known = ["116", "KT", "___\u{b0}", "360\u{b0}", "__:__"];
    assert_eq!(words(&figures), known);
    // Measured, where each name begins.
    for ((name, [x, _]), left) in names.iter().zip([254.0, 382.0, 510.0, 638.0]) {
        assert!((x - left).abs() < 1.0, "{name} {x}");
    }
    let [_, figures, _] = told(&MultiFunctionDisplay::default());
    let unknown = ["___", "KT", "___\u{b0}", "___\u{b0}", "__:__"];
    assert_eq!(words(&figures), unknown);
}

/// As in 02177-03b#fig-5-5. The largest unit has two figures.
///
/// [2: MAP-045, MAP-050]
#[test]
fn course_and_time_of_the_leg_stand_in_their_fields() {
    let figures = |course: u16, seconds: u64| {
        let [_, figures, _] = told(&first(260.0, Some(course), 288, Some(seconds)));
        words(&figures).join(" ")
    };
    assert_eq!(figures(288, 98), "260 KT 288\u{b0} 288\u{b0} 01:38");
    for (seconds, time) in [
        (0, "00:00"),
        (3_599, "59:59"),
        (3_600, "01+00"),
        (3_779, "01+02"),
        (359_999, "99+59"),
    ] {
        let all = figures(5, seconds);
        assert!(
            all.ends_with(&format!("005\u{b0} 288\u{b0} {time}")),
            "{all}"
        );
    }
}

/// What a field says, in figures and the letters behind them.
///
/// [2: MAP-041, MAP-042, MAP-043, MAP-044, MAP-046, MAP-047, MAP-049, MAP-051, MAP-052, MAP-053, MAP-055]
/// [2: MAP-057, MAP-058, MAP-061] [2: MAP-243]
#[test]
fn every_item_has_its_figures_and_its_unit() {
    let written = |says| written(says, Units::default());
    let time = |seconds| Some(Duration::from_secs(seconds));
    let name = Ident::new("KEST").unwrap();
    for (says, figures, unit) in [
        (Says::Place(Some(name)), "KEST", ""),
        (Says::Place(None), "____", ""),
        (Says::Direction(Some(7)), "007°", ""),
        (Says::Aside(Some(0)), "0°", ""),
        (Says::Aside(Some(12)), "12°", "R"),
        (Says::Aside(Some(-180)), "180°", "L"),
        (Says::Aside(None), "___°", ""),
        (Says::Way(Some(4.26)), "4.3", "NM"),
        (Says::Way(Some(123.4)), "123", "NM"),
        (Says::Way(None), "__._", "NM"),
        (Says::Beside(Some(-0.604)), "0.60", "NM"),
        (Says::Beside(None), "_.__", "NM"),
        (Says::Time(time(19_080)), "05+18", ""),
        (Says::Clock(time(45_359), TimeFormat::Utc), "12:35", "UTC"),
        (
            Says::Clock(time(116), TimeFormat::LocalTwentyFour),
            "00:01",
            "LCL",
        ),
        (
            Says::Clock(time(45_359), TimeFormat::LocalTwelve),
            "12:35",
            "PM",
        ),
        (Says::Clock(None, TimeFormat::Utc), "__:__", "UTC"),
        // No more than there is, and what lacks is not hidden.
        (Says::Fuel(Some(52.9)), "52", "GAL"),
        (Says::Fuel(Some(-0.35)), "-1", "GAL"),
        (Says::Fuel(None), "___", "GAL"),
        (Says::Warmer(Some(1.98)), "+2°", "C"),
        (Says::Warmer(None), "___°", "C"),
        (Says::Altitude, "_____", "FT"),
        (Says::Climb, "_____", "FPM"),
    ] {
        assert_eq!(written(says), (figures.to_owned(), unit), "{says:?}");
    }
    let units = Units {
        temperature: TemperatureUnit::Fahrenheit,
        north: North::True,
        ..Units::default()
    };
    let written = |says| super::written(says, units);
    assert_eq!(written(Says::Warmer(Some(-10.0))), ("-18°".to_owned(), "F"));
    assert_eq!(written(Says::Direction(Some(7))).1, "T");
}

/// Only what goes by the place is amber while that is reckoned. The widest of each ends before the next name.
///
/// [2: MAP-234] [2: MAP-243]
#[test]
fn a_reckoned_field_is_amber_beside_a_measured_one() {
    let datum = |item, says| Datum { item, says };
    let clock = Says::Clock(Some(Duration::from_secs(45_359)), TimeFormat::Utc);
    let shown = MultiFunctionDisplay {
        data: [
            Placed::Reckoned(datum(Item::TimeOfArrival, clock)),
            Placed::Measured(datum(Item::FuelOnBoard, Says::Fuel(Some(53.0)))),
            Placed::Reckoned(datum(Item::DistanceToGo, Says::Way(Some(1_234.0)))),
            Placed::Measured(datum(Item::VerticalSpeedRequired, Says::Climb)),
        ],
        ..MultiFunctionDisplay::default()
    };
    let scenes = right(&shown);
    let of = |colour| {
        let all = texts(&scenes[1], colour);
        all.into_iter().map(|(word, _)| word).collect::<Vec<_>>()
    };
    assert_eq!(of(AMBER), ["12:35", "UTC", "1234", "NM"]);
    assert_eq!(of(MAGENTA), ["53", "GAL", "_____", "FPM"]);
    assert_eq!(of(LABEL), ["ETA", "FOB", "DTG", "VSR"]);
}

#[test]
fn a_speed_without_room_has_lines() {
    let first = |speed: f64| {
        let [_, figures, _] = told(&super::tests::first(speed, None, 360, None));
        figures[0].0.clone()
    };
    assert_eq!(first(0.0), "0");
    assert_eq!(first(999.4), "999");
    assert_eq!(first(999.6), "___");
    assert_eq!(first(-1.0), "___");
}

/// [2: SYS-263, MAP-038]
#[test]
fn group_and_title_stand_under_the_fields_in_the_middle() {
    let shown = MultiFunctionDisplay {
        group: Group::Nearest,
        title: "Nearest Airports",
        ..MultiFunctionDisplay::default()
    };
    let [_, _, title] = told(&shown);
    let [(text, [x, y])] = &title[..] else {
        panic!("{title:?}");
    };
    assert_eq!(text, "NRST - Nearest Airports");
    assert!((x - 512.0).abs() < 0.1 && (y - 41.0).abs() < 0.1, "{x} {y}");
    let [_, _, none] = told(&MultiFunctionDisplay::default());
    assert!(none.is_empty());
}
