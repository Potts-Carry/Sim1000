// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The altitudes at the right of the list, and the way down in figures below it.

use core::time::Duration;

use avionics_base::navdata::AltitudeLimit;
use sim1000_avionics::altitude_entry::{AltitudeEntry, CountedFrom, CrossingAltitude};
use sim1000_avionics::plan_view::AroundPlan;
use sim1000_avionics::vertical_navigation::{PointAltitude, ProfileField, Until, VerticalProfile};

use super::*;
use crate::colours::{PENCIL, PENCIL_RING};
use crate::entry::LIT;
use crate::seen::lines;

/// The page with this altitude beside one point, or with this box.
fn with(altitude: PointAltitude, way_down: Option<VerticalProfile>) -> Vec<Seen> {
    let mut lines = [None; PLAN_LINES];
    lines[0] = point("FALUR", Stands::Ahead, Some(8), Some(1.0));
    if let Some(Line::Point(point)) = &mut lines[0] {
        point.altitude = altitude;
    }
    let shown = MultiFunctionDisplay {
        plan: Some(list(lines, 1, None)),
        around_plan: AroundPlan {
            columns: None,
            way_down,
        },
        ..MultiFunctionDisplay::default()
    };
    right(&shown).pop().unwrap()
}

/// The figures of the altitude in this colour, if they are there.
fn figures(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let texts = texts(seen, colour).into_iter();
    let altitudes = texts.filter(|(_, [x, _])| *x > PLACES.distance);
    altitudes.map(|(word, _)| word).collect()
}

/// The lines above and below the altitude, as how far they are from its middle.
fn limits(seen: &[Seen]) -> Vec<f32> {
    let bars = areas(seen, WHITE).into_iter();
    let bars = bars.filter(|corners| corners.iter().all(|[x, _]| *x > PLACES.distance));
    let middle = |corners: Vec<[f32; 2]>| {
        let ys = corners.iter().map(|[_, y]| *y);
        ys.clone().fold(f32::MIN, f32::max) / 2.0 + ys.fold(f32::MAX, f32::min) / 2.0
    };
    bars.map(|corners| (middle(corners) - PLACES.first).round())
        .collect()
}

/// [2: VNV-004] [2: VNV-017] [2: VNV-018] [2: VNV-019] [2: VNV-022]
#[test]
fn lines_say_how_the_published_altitude_is_meant() {
    use AltitudeLimit::{At, AtOrAbove, AtOrBelow, Between};
    for (limit, told, bars) in [
        (AtOrAbove(5_000.0), "5000", &[12.0][..]),
        (AtOrBelow(3_000.0), "3000", &[-12.0]),
        (At(2_300.0), "2300", &[-12.0, 12.0]),
        (Between(5_000.0, 7_000.0), "5000", &[12.0]),
    ] {
        let seen = with(PointAltitude::Published(limit), None);
        assert_eq!(figures(&seen, WHITE), [told, "FT"], "{limit:?}");
        assert_eq!(limits(&seen), bars, "{limit:?}");
    }
}

/// [2: VNV-005] [2: VNV-008] [2: VNV-021] [2: VNV-023] [2: VNV-024]
#[test]
fn an_altitude_that_counts_is_cyan_and_has_no_line() {
    let counts = |is_own, is_barred| PointAltitude::Counts {
        altitude: CrossingAltitude::Feet(8_100.0),
        is_own,
        is_barred,
    };
    for (is_own, is_barred) in [(false, false), (true, false), (false, true), (true, true)] {
        let seen = with(counts(is_own, is_barred), None);
        assert_eq!(figures(&seen, CYAN), ["8100", "FT"]);
        assert_eq!(limits(&seen), [0.0; 0]);
        let through = lines(&seen, CYAN, 1.0);
        assert_eq!(through.len(), if is_barred { 2 } else { 0 });
        let pencil = [PENCIL, PENCIL_RING].map(|colour| lines(&seen, colour, 4.6).len());
        assert_eq!(pencil, if is_own { [2, 1] } else { [0, 0] });
    }
    // What is worked out is told in tens of feet: the figure has 10680 and 12200.
    let seen = with(PointAltitude::Expected(10_676.0), None);
    assert_eq!(figures(&seen, WHITE), ["10680", "FT"]);
    assert_eq!(limits(&seen), [0.0; 0]);
    for (altitude, colour) in [
        (PointAltitude::Room { is_open: true }, CYAN),
        (PointAltitude::Room { is_open: false }, WHITE),
    ] {
        assert_eq!(figures(&with(altitude, None), colour), ["_____", "FT"]);
    }
    let blank = with(PointAltitude::Blank, None);
    assert!(
        [CYAN, WHITE]
            .iter()
            .all(|colour| figures(&blank, *colour).is_empty())
    );
}

/// The page with the cursor on the altitude of its one point.
fn under_the_cursor(
    altitude: PointAltitude,
    entry: Option<AltitudeEntry>,
    is_dark: bool,
) -> Vec<Seen> {
    let mut lines = [None; PLAN_LINES];
    lines[0] = point("FALUR", Stands::Ahead, Some(8), Some(1.0));
    if let Some(Line::Point(point)) = &mut lines[0] {
        point.altitude = altitude;
    }
    let cursor = Some(ListCursor {
        line: 0,
        on: CursorOn::Altitude(entry),
        is_dark,
    });
    let plan = PlanList {
        cursor,
        ..list(lines, 1, None)
    };
    drawn(plan, None)
}

/// The name keeps its colour, and no triangle says that a waypoint is put in before it.
///
/// [2: VNV-006 normal]
#[test]
fn an_altitude_under_the_cursor_is_dark_on_its_colour() {
    let counts = PointAltitude::Counts {
        altitude: CrossingAltitude::Level(80),
        is_own: false,
        is_barred: false,
    };
    let published = PointAltitude::Published(AltitudeLimit::At(5_000.0));
    for (altitude, colour, told) in [
        (counts, CYAN, &["FL080"][..]),
        (
            PointAltitude::Room { is_open: true },
            CYAN,
            &["_____", "FT"],
        ),
        (published, WHITE, &["5000", "FT"]),
    ] {
        for (is_dark, ink) in [(false, BLACK), (true, colour)] {
            let seen = under_the_cursor(altitude, None, is_dark);
            assert_eq!(figures(&seen, ink), told, "{altitude:?}");
            let grounds = areas(&seen, colour).into_iter();
            let is_there = |corners: &Vec<[f32; 2]>| {
                corners.iter().all(|[x, _]| *x > PLACES.distance)
                    && corners
                        .iter()
                        .any(|[_, y]| (y - PLACES.first).abs() == LIT / 2.0)
            };
            let count = grounds.filter(is_there).count();
            assert_eq!(count, usize::from(!is_dark));
            assert!(!is_dark || !figures(&seen, BLACK).contains(&told[0].to_owned()));
        }
    }
}

/// [2: VNV-013 normal]
/// [2: VNV-025 normal]
/// [2: VNV-026 normal]
#[test]
fn what_is_entered_stands_in_the_place_of_the_altitude() {
    let feet = AltitudeEntry::of(Some(CrossingAltitude::Feet(3_000.0)));
    let level = AltitudeEntry::of(Some(CrossingAltitude::Level(180)));
    let further = |mut entry: AltitudeEntry, places| {
        entry.go(places);
        entry
    };
    for (entry, cyan, black) in [
        (feet, "FT0003", "0"),
        (further(feet, 1), "FT0000", "3"),
        (level, "081", "FL"),
        (further(level, 2), "01FL", "8"),
        (AltitudeEntry::From(1_500, CountedFrom::Sea), "1500", "MSL"),
        (
            AltitudeEntry::From(1_500, CountedFrom::Field),
            "1500",
            "AGL",
        ),
    ] {
        // What stood there does not shine through.
        let below = PointAltitude::Published(AltitudeLimit::At(7_000.0));
        let seen = under_the_cursor(below, Some(entry), false);
        assert_eq!(figures(&seen, CYAN).concat(), cyan, "{entry:?}");
        assert_eq!(figures(&seen, BLACK), [black], "{entry:?}");
        assert!(!figures(&seen, WHITE).contains(&"7000".to_owned()));
        let dark = under_the_cursor(below, Some(entry), true);
        assert_eq!(figures(&dark, BLACK), [""; 0]);
        assert_eq!(
            figures(&dark, CYAN).concat().len(),
            cyan.len() + black.len()
        );
    }
}

/// What stands in the box: the words of this colour below the list.
fn below(way: VerticalProfile, colour: Rgba8) -> Vec<String> {
    let seen = with(PointAltitude::Blank, Some(way));
    let texts = texts(&seen, colour).into_iter();
    let foot = BOX.y + BOX.h;
    let below = texts.filter(|(word, [_, y])| *y > foot && word != HINT);
    below.map(|(word, _)| word).collect()
}

const LABELS: [&str; 6] = ["WPT", "TOD", "VS TGT", "FPA", "VS REQ", "V DEV"];
const NAMES: [&str; 2] = ["Active VNV Profile", "Selected Waypoint Weather"];

/// Both halves of 02177-03b#fig-5-57.
///
/// [2: FPL-048] [2: VNV-039] [2: VNV-046]
#[test]
fn the_box_has_dashes_until_there_is_a_way_down() {
    let nothing = VerticalProfile::default();
    assert_eq!(below(nothing, LABEL), LABELS);
    let dashes = [
        "__________",
        "_____",
        "FT",
        "__:__",
        "_____",
        "FPM",
        "____",
        "\u{b0}",
        "_____",
        "FPM",
        "_____",
        "FT",
    ];
    assert_eq!(below(nothing, WHITE)[..2], NAMES);
    assert_eq!(below(nothing, WHITE)[2..], dashes);
    assert_eq!(below(nothing, CYAN), [""; 0]);

    let name = LegName {
        end: LegEnd::Point(ident("FALUR").unwrap()),
        ..LegName::default()
    };
    let far = VerticalProfile {
        target: Some((name, CrossingAltitude::Feet(8_100.0))),
        until: Until::Top(Some(Duration::from_secs(4 * 3_600 + 8 * 60))),
        path_fpm: Some(-743.6),
        angle_deg: Some(-3.0),
        ..nothing
    };
    let told = ["FALUR", "8100", "FT", "4+08", "_____", "FPM", "_____", "FT"];
    assert_eq!(below(far, WHITE)[2..], told);
    assert_eq!(below(far, CYAN), ["-744", "FPM", "-3.0", "\u{b0}"]);

    let begun = VerticalProfile {
        until: Until::Bottom(Some(Duration::from_secs(125))),
        required_fpm: Some(-690.2),
        above_ft: Some(41.7),
        ..far
    };
    assert_eq!(below(begun, LABEL)[1], "BOD");
    let told = ["FALUR", "8100", "FT", "02:05", "-690", "FPM", "42", "FT"];
    assert_eq!(below(begun, WHITE)[2..], told);
}

/// A flight level has no unit behind it.
#[test]
fn the_box_tells_a_flight_level_as_the_list_does() {
    let target = |altitude| VerticalProfile {
        target: Some((LegName::default(), altitude)),
        ..VerticalProfile::default()
    };
    let units = |altitude| {
        let told = below(target(altitude), WHITE);
        let feet = told.iter().filter(|word| *word == "FT").count();
        (told.contains(&"FL180".to_owned()), feet)
    };
    // The distance to the path keeps its own.
    assert_eq!(units(CrossingAltitude::Level(180)), (true, 1));
    assert_eq!(units(CrossingAltitude::Feet(8_100.0)), (false, 2));
}

/// Dark on cyan with its unit, and the other one as before.
///
/// [2: VNV-049] [2: VNV-104]
#[test]
fn the_cursor_stands_on_the_rate_or_on_the_angle() {
    let way = VerticalProfile {
        path_fpm: Some(-743.6),
        angle_deg: Some(-3.0),
        ..VerticalProfile::default()
    };
    let (rate, angle) = (["-744", "FPM"], ["-3.0", "\u{b0}"]);
    for (lit, black, cyan) in [
        (ProfileField::Rate, rate, angle),
        (ProfileField::Angle, angle, rate),
    ] {
        let lit = VerticalProfile {
            lit: Some(lit),
            ..way
        };
        assert_eq!(below(lit, BLACK), black);
        assert_eq!(below(lit, CYAN), cyan);
        let seen = with(PointAltitude::Blank, Some(lit));
        let foot = BOX.y + BOX.h;
        let grounds = areas(&seen, CYAN);
        let ground = grounds.iter().find(|ground| ground[0][1] > foot).unwrap();
        for (_, [x, y]) in texts(&seen, BLACK) {
            let within = |axis: usize, at: f32| {
                let least = ground
                    .iter()
                    .fold(f32::MAX, |least, one| least.min(one[axis]));
                let most = ground
                    .iter()
                    .fold(f32::MIN, |most, one| most.max(one[axis]));
                least < at && at < most
            };
            assert!(within(0, x) && within(1, y), "{x} {y}: {ground:?}");
        }
    }
}
