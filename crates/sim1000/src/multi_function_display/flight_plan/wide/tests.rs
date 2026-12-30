// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use core::time::Duration;

use sim_glass::Rgba8;
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::plan_view::AroundPlan;
use sim1000_avionics::setup::TimeFormat;
use sim1000_avionics::stored_plans::PlanName;

use super::*;
use crate::colours::{AMBER, CYAN, LABEL};
use crate::flight_display::flight_plan::tests::{ident, point};
use crate::seen::{Seen, areas, right, texts};

const FUEL: Coming = Coming {
    fuel_gal: Some(49.4),
    endurance: Some(Duration::from_secs(5 * 3_600 + 60)),
    enroute: Some(Duration::from_secs(12 * 60 + 34)),
    at: Some(Duration::from_secs(15 * 3_600 + 9 * 60)),
    format: TimeFormat::Utc,
    bearing: Some(77),
};

/// The page with a point behind the aircraft, the active one and one ahead of it, of which nothing is known.
fn told(of: impl Fn(Coming) -> Placed<Coming>) -> Vec<Seen> {
    let mut lines = [None; PLAN_LINES];
    lines[0] = point("TIFTO", Stands::Behind, Some(90), Some(12.0));
    lines[1] = point("TOP", Stands::Active, Some(148), Some(7.6));
    lines[2] = point("ULNAZ", Stands::Ahead, None, None);
    let mut columns = Columns::default();
    columns[1] = Some(of(FUEL));
    columns[2] = Some(of(Coming::default()));
    let plan = PlanList {
        name: PlanName {
            ends: [ident("KMKC"), ident("KCOS")],
            ..PlanName::default()
        },
        lines,
        procedures: [None; 3],
        above: 0,
        all: 3,
        active: None,
        on_name: None,
        cursor: None,
        window: None,
        menu: None,
    };
    let shown = MultiFunctionDisplay {
        plan: Some(plan),
        around_plan: AroundPlan {
            columns: Some(columns),
            way_down: None,
        },
        ..MultiFunctionDisplay::default()
    };
    right(&shown).pop().unwrap()
}

/// The words in this colour from `left` on, line by line.
fn from(seen: &[Seen], colour: Rgba8, left: f32) -> Vec<String> {
    let mut texts = texts(seen, colour);
    texts.retain(|(_, [x, y])| *x > left && *y > PLACES.first - 5.0);
    texts.into_iter().map(|(word, _)| word).collect()
}

/// [2: FPL-061] [2: FPL-231]
#[test]
fn the_wide_view_adds_four_columns() {
    let seen = told(Placed::Measured);
    let heads = texts(&seen, LABEL).into_iter().map(|(word, _)| word);
    // The first is the hint.
    let heads: Vec<_> = heads.skip(1).take(8).collect();
    assert_eq!(
        heads,
        ["DTK", "DIS", "ALT", "REM", "ETE", "ETA", "BRG", "Fuel"]
    );
    let after_altitude = WIDE.altitude.unwrap() + 1.0;
    let active = ["49", "GAL", "/05+01", "12:34", "15:09", "UTC", "077°"];
    assert_eq!(from(&seen, MAGENTA, after_altitude), active);
    let unknown = ["___", "GAL", "/__:__", "__:__", "__:__", "UTC", "___°"];
    assert_eq!(from(&seen, WHITE, after_altitude), unknown);
}

/// [2: FPL-231]
#[test]
fn reckoned_columns_are_amber() {
    let seen = told(Placed::Reckoned);
    let after_altitude = WIDE.altitude.unwrap() + 1.0;
    assert_eq!(from(&seen, AMBER, after_altitude).len(), 14);
    for colour in [MAGENTA, WHITE] {
        assert!(from(&seen, colour, after_altitude).is_empty());
    }
}

/// It takes the page from the engine strip to the right edge, and the names begin at its left.
///
/// [2: FPL-060]
#[test]
fn it_takes_the_whole_page() {
    let seen = told(Placed::Measured);
    let [left, right] =
        areas(&seen, WHITE)
            .into_iter()
            .fold([f32::MAX, f32::MIN], |[left, right], corners| {
                let xs = corners.iter().map(|[x, _]| *x);
                xs.fold([left, right], |[left, right], x| {
                    [left.min(x), right.max(x)]
                })
            });
    assert!(left < utility::FIELD.x + 20.0, "{left}");
    assert!(right > utility::FIELD.right() - 20.0, "{right}");
    let names = texts(&seen, CYAN);
    let (_, [x, _]) = names.iter().find(|(word, _)| word == "ULNAZ").unwrap();
    assert!(*x < 260.0, "{x}");
}

/// What one column says ends before the next begins.
#[test]
fn the_columns_lie_beside_each_other() {
    let edges = [WIDE.course, WIDE.distance, WIDE.altitude.unwrap()];
    let edges: Vec<_> = edges.into_iter().chain(RIGHT).collect();
    assert!(edges.is_sorted_by(|a, b| *b > a + 40.0), "{edges:?}");
    assert!(RIGHT[3] < WHOLE.right());
}
