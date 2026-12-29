// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::memory::Ident;
use sim1000_avionics::flight_display::FlightDisplay;

use super::*;
use crate::seen::{At, Seen, Shape, instrument, lines, near, texts, tuned, words};

/// What the box of the radios for navigation shows.
fn nav(radios: Radios<NavRadio>) -> Vec<Seen> {
    let display = FlightDisplay {
        navigation_radios: radios,
        ..FlightDisplay::default()
    };
    instrument(&display, 6)
}

/// What the box of the radios for talking shows.
fn com(radios: Radios<ComRadio>) -> Vec<Seen> {
    let display = FlightDisplay {
        com_radios: radios,
        ..FlightDisplay::default()
    };
    instrument(&display, 8)
}

/// Two radios for navigation, each with frequencies of its own.
fn two_nav() -> Radios<NavRadio> {
    let mut radios: Radios<NavRadio> = tuned([117_000, 110_800]);
    radios.first.station = Ident::new("ESL").unwrap();
    radios.second.frequencies = Some(Frequencies {
        active: Some(114_300),
        standby: Some(117_950),
    });
    radios.second.station = Ident::new("LDN").unwrap();
    radios
}

/// Two radios for talking, each with frequencies of its own.
fn two_com() -> Radios<ComRadio> {
    let mut radios: Radios<ComRadio> = tuned([136_975, 119_800]);
    radios.second.frequencies = Some(Frequencies {
        active: Some(118_005),
        standby: Some(121_500),
    });
    radios
}

/// The words of this colour from the left in the upper and in the lower line, without the letters of the
/// name that stand beside both.
fn rows(seen: &[Seen], colour: Rgba8) -> [Vec<String>; 2] {
    ROWS.map(|row| {
        let mut all = words(seen, colour);
        all.retain(|(_, [_, y])| (y - row).abs() < 4.0);
        all.retain(|(word, _)| !["N", "C"].contains(&word.as_str()));
        all.sort_by(|(_, a), (_, b)| a[0].total_cmp(&b[0]));
        all.into_iter().map(|(word, _)| word).collect()
    })
}

/// The left upper corner of the box round a frequency, if there is one.
fn tuning(seen: &[Seen]) -> Vec<At> {
    let frames = seen.iter().filter_map(|one| match &one.shape {
        Shape::Line(points, _) if one.colour == CYAN && points.len() > 3 => Some(points[0]),
        _ => None,
    });
    frames.collect()
}

/// How many arrows stand in the line at `y`.
fn arrows(seen: &[Seen], y: f32) -> usize {
    let shafts = lines(seen, CYAN, 1.8).into_iter();
    shafts
        .filter(|[a, b]| a[1] == b[1] && (a[1] - y).abs() < 3.0 && (a[0] - b[0]).abs() > 10.0)
        .count()
}

/// [2: CNS-073, CNS-077]
#[test]
fn navigation_has_the_active_frequencies_at_the_right_and_the_station_beside_them() {
    let seen = nav(two_nav());
    assert_eq!(
        rows(&seen, WHITE),
        [
            vec!["1", "117.00", "110.80", "ESL"],
            vec!["2", "114.30", "LDN"]
        ]
    );
    assert_eq!(rows(&seen, IDLE), [vec![], vec!["117.95"]]);
}

/// The letters of a station are smaller than the figures, and both stand on one line.
#[test]
fn a_station_stands_on_the_line_of_its_frequency() {
    let seen = nav(two_nav());
    let place = |wanted: &str| {
        let found = seen.iter().find_map(|one| match &one.shape {
            Shape::Text(text, [_, y], size, _) if text == wanted => Some((*size, y + size / 2.0)),
            _ => None,
        });
        found.unwrap()
    };
    let (tall, line) = place(".");
    let (size, foot) = place("ESL");
    assert!((size - 14.5).abs() < 0.01 && size < tall, "{size} {tall}");
    assert!((foot - line).abs() < 0.1, "{foot} {line}");
}

/// [2: CNS-049, CNS-052]
#[test]
fn talking_has_the_active_frequencies_at_the_left() {
    let seen = com(two_com());
    assert_eq!(
        rows(&seen, WHITE),
        [vec!["119.800", "136.975", "1"], vec!["118.005", "2"]]
    );
    assert_eq!(rows(&seen, IDLE), [vec![], vec!["121.500"]]);
}

/// [2: CNS-074]
#[test]
fn what_is_in_use_is_green_and_without_a_choice_nothing_is() {
    let (mut one, mut other) = (two_nav(), two_com());
    assert_eq!(rows(&nav(one), GREEN), [vec![""; 0], vec![]]);
    assert_eq!(rows(&com(other), GREEN), [vec![""; 0], vec![]]);
    one.selected = [false, true];
    other.selected = [true, false];
    assert_eq!(rows(&nav(one), GREEN), [vec![], vec!["114.30", "LDN"]]);
    assert_eq!(rows(&com(other), GREEN), [vec!["119.800"], vec![]]);
    // Each pilot talks on one of them.
    other.selected = [true, true];
    assert_eq!(rows(&com(other), GREEN), [vec!["119.800"], vec!["118.005"]]);
}

/// [2: CNS-051]
#[test]
fn the_box_and_the_arrow_stand_at_the_radio_that_is_tuned() {
    for (tuned, [row, other], top) in [
        (Which::First, ROWS, 3.2),
        (Which::Second, [ROWS[1], ROWS[0]], 27.6),
    ] {
        let (mut one, mut two) = (two_nav(), two_com());
        (one.tuned, two.tuned) = (tuned, tuned);
        for (seen, left) in [(nav(one), 28.2), (com(two), 904.9)] {
            let [corner] = tuning(&seen)[..] else {
                panic!("{tuned:?}");
            };
            assert!(near(corner, [left, top]), "{corner:?}");
            assert_eq!((arrows(&seen, row), arrows(&seen, other)), (1, 0));
        }
    }
}

#[test]
fn a_sign_stands_in_the_place_of_the_arrow() {
    let signs = [
        (ComSign::SquelchOff, "SQ"),
        (ComSign::Receiving, "RX"),
        (ComSign::Transmitting, "TX"),
    ];
    for (sign, word) in signs {
        let mut radios = two_com();
        radios.first.sign = Some(sign);
        let seen = com(radios);
        assert_eq!(rows(&seen, WHITE)[0], ["119.800", word, "136.975", "1"]);
        assert_eq!(arrows(&seen, ROWS[0]), 0);
        // The other radio has its own sign, although it is not tuned.
        (radios.first.sign, radios.second.sign) = (None, Some(sign));
        let seen = com(radios);
        assert_eq!(rows(&seen, WHITE)[1], ["118.005", word, "2"]);
        assert_eq!(arrows(&seen, ROWS[0]), 1);
    }
    let mut radios = two_nav();
    radios.first.heard = true;
    let seen = nav(radios);
    assert_eq!(
        rows(&seen, WHITE)[0],
        ["1", "117.00", "ID", "110.80", "ESL"]
    );
    assert_eq!(arrows(&seen, ROWS[0]), 0);
}

#[test]
fn the_volume_stands_in_the_place_of_the_frequency_on_standby() {
    let (mut one, mut two) = (two_nav(), two_com());
    (one.volume, two.volume) = (Some(42), Some(35));
    for (seen, figure, gone) in [(nav(one), "42%", "117.00"), (com(two), "35%", "136.975")] {
        assert_eq!(texts(&seen, CYAN).len(), 1);
        assert_eq!(rows(&seen, CYAN)[0], [figure]);
        let white = rows(&seen, WHITE)[0].clone();
        assert!(white.iter().any(|word| word.trim() == "VOL"), "{white:?}");
        assert!(!white.iter().any(|word| word == gone), "{white:?}");
        assert!(tuning(&seen).is_empty());
        assert_eq!(arrows(&seen, ROWS[0]), 0);
    }
}

/// [2: SYS-080, CNS-194]
#[test]
fn a_radio_that_is_lost_is_crossed_out_and_the_other_stays() {
    let mut radios = two_com();
    radios.first.frequencies = None;
    let seen = com(radios);
    let field = lines(&seen, LOST.cross, LOST.width);
    let [[from, to], _] = field[..] else {
        panic!("{field:?}");
    };
    assert!(near(from, [775.0, 3.0]) && near(to, [997.0, 27.0]));
    // Its number stays, and so does the other radio.
    assert_eq!(rows(&seen, WHITE), [vec!["1"], vec!["118.005", "2"]]);
    let mut radios = two_nav();
    radios.second.frequencies = None;
    let seen = nav(radios);
    assert_eq!(rows(&seen, WHITE)[1], ["2"]);
    assert_eq!(rows(&seen, WHITE)[0].len(), 4);
}

#[test]
fn a_frequency_for_which_there_is_no_room_is_lost() {
    for khz in [0, 99_999, 1_000_000, u32::MAX] {
        // Both out of room crosses out the whole row.
        let mut radios = two_com();
        radios.first.frequencies = Some(Frequencies {
            active: Some(khz),
            standby: Some(khz),
        });
        assert_eq!(rows(&com(radios), WHITE)[0], ["1"], "{khz}");
        // Only one out of room crosses out only that field.
        for (active, standby, kept) in [(khz, 121_500, "121.500"), (121_500, khz, "121.500")] {
            let mut radios = two_com();
            radios.first.frequencies = Some(Frequencies {
                active: Some(active),
                standby: Some(standby),
            });
            let seen = com(radios);
            assert_eq!(rows(&seen, WHITE)[0], [kept, "1"], "{khz}");
            assert_eq!(lines(&seen, LOST.cross, LOST.width).len(), 2, "{khz}");
        }
    }
    for khz in [100_000, 999_999] {
        let mut radios = two_com();
        radios.first.frequencies = Some(Frequencies {
            active: Some(khz),
            standby: Some(khz),
        });
        assert_eq!(rows(&com(radios), WHITE)[0].len(), 3, "{khz}");
    }
}

/// [2: CNS-200]
#[test]
fn only_the_unknown_frequency_field_is_crossed_out() {
    let mut radios = two_com();
    radios.first.frequencies = Some(Frequencies {
        active: Some(119_800),
        standby: None,
    });
    let seen = com(radios);
    assert_eq!(rows(&seen, WHITE)[0], ["119.800", "1"]);
    assert_eq!(arrows(&seen, ROWS[0]), 0);
    assert!(tuning(&seen).is_empty());
    let [[from, to], _] = lines(&seen, LOST.cross, LOST.width)[..] else {
        panic!("expected standby cross-out");
    };
    assert!(from[0] > 900.0 && to[0] < 995.0, "{from:?}..{to:?}");

    let mut radios = two_com();
    radios.first.frequencies = Some(Frequencies {
        active: None,
        standby: Some(136_975),
    });
    let seen = com(radios);
    assert_eq!(rows(&seen, WHITE)[0], ["136.975", "1"]);
    assert_eq!(arrows(&seen, ROWS[0]), 0);
    assert_eq!(tuning(&seen).len(), 1);
    let [[from, to], _] = lines(&seen, LOST.cross, LOST.width)[..] else {
        panic!("expected active cross-out");
    };
    assert!(from[0] > 790.0 && to[0] < 885.0, "{from:?}..{to:?}");
}
