// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
mod way_down;

use avionics_base::navdata::{FixRole, ProcedureKind};
use sim_glass::Rgba8;
use sim1000_avionics::catalogue_page::StoredPage;
use sim1000_avionics::leg_name::{LegEnd, LegName};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::plan_list::{ActiveLines, CursorOn, Line, ListCursor, Point, Stands};
use sim1000_avionics::stored_plans::PlanName;

use super::*;
use crate::colours::{BLACK, MAGENTA};
use crate::flight_display::flight_plan::tests::{heading, ident, point};
use crate::procedures::tests::window;
use crate::scroll_bar::COLOUR as BAR_COLOUR;
use crate::seen::{Seen, areas, right, texts};

fn told(lines: [Option<Line>; PLAN_LINES], all: usize, active: Option<ActiveLines>) -> Vec<Seen> {
    page(lines, all, active, None)
}

/// The same with this above the list.
fn page(
    lines: [Option<Line>; PLAN_LINES],
    all: usize,
    active: Option<ActiveLines>,
    stored: Option<StoredPage>,
) -> Vec<Seen> {
    drawn(list(lines, all, active), stored)
}

fn list(
    lines: [Option<Line>; PLAN_LINES],
    all: usize,
    active: Option<ActiveLines>,
) -> PlanList<PLAN_LINES> {
    PlanList {
        name: PlanName {
            ends: [ident("KMKC"), ident("KCOS")],
            ..PlanName::default()
        },
        lines,
        procedures: [None; 3],
        above: 0,
        all,
        active,
        on_name: None,
        cursor: None,
        window: None,
        menu: None,
    }
}

fn drawn(plan: PlanList<PLAN_LINES>, stored: Option<StoredPage>) -> Vec<Seen> {
    let shown = MultiFunctionDisplay {
        plan: Some(plan),
        stored,
        ..MultiFunctionDisplay::default()
    };
    let without = right(&MultiFunctionDisplay::default()).len();
    let mut scenes = right(&shown);
    assert_eq!(scenes.len(), without + 1);
    scenes.pop().unwrap()
}

fn all(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let texts = texts(seen, colour).into_iter();
    texts.map(|(word, _)| word).collect()
}

/// Of the active leg the altitude is not magenta, as in the figures. White is that of a leg that is flown.
///
/// [2: FPL-041] [2: FPL-046] [2: FPL-047] [2: FPL-051] [2: FPL-055]
#[test]
fn the_page_has_the_list_with_three_columns() {
    let mut lines = [None; PLAN_LINES];
    lines[0] = heading("Origin", ident("KMKC"), None);
    lines[1] = point("TIFTO", Stands::Behind, None, None);
    lines[2] = Some(Line::Enroute);
    lines[3] = point("TOP", Stands::Active, Some(148), Some(7.6));
    lines[4] = point("ULNAZ", Stands::Ahead, None, Some(13.4));
    let active = ActiveLines {
        from: Some(1),
        to: 3,
    };
    let seen = told(lines, 5, Some(active));
    assert_eq!(all(&seen, LABEL), [HINT, "DTK", "DIS", "ALT"]);
    assert_eq!(all(&seen, MAGENTA), ["TOP", "148", "\u{b0}", "7.6", "NM"]);
    let cyan = [
        "KMKC / KCOS",
        "Origin - KMKC - RW__",
        "TIFTO",
        "Enroute",
        "_____",
        "FT",
        "ULNAZ",
        "_____",
        "FT",
    ];
    assert_eq!(all(&seen, CYAN), cyan);
    let white = [
        "Active Flight Plan",
        "___",
        "\u{b0}",
        "____",
        "NM",
        "_____",
        "FT",
        "___",
        "\u{b0}",
        "13.4",
        "NM",
    ];
    assert_eq!(all(&seen, WHITE), white);
}

/// As in 02177-03b#fig-5-69: a heading and not a course, an altitude and the crew at the end of a leg. What the waypoint
/// of an approach is for stands behind it in white: #fig-5-75.
#[test]
fn a_procedure_has_its_name_above_and_its_legs_say_how_they_end() {
    let leg = |end, role, is_heading| {
        let line = point("ANY", Stands::Ahead, Some(8), None);
        line.map(|line| match line {
            Line::Point(point) => Line::Point(Point {
                name: LegName {
                    end,
                    is_heading,
                    role,
                    along_nm: None,
                    is_hold: false,
                },
                ..point
            }),
            line => line,
        })
    };
    let mut lines = [None; PLAN_LINES];
    lines[0] = Some(Line::Procedure(ProcedureKind::Departure));
    lines[1] = leg(LegEnd::Altitude(2000), FixRole::Enroute, true);
    lines[2] = leg(LegEnd::ByHand, FixRole::Enroute, true);
    lines[3] = leg(LegEnd::Point(ident("FIX").unwrap()), FixRole::Final, false);
    lines[4] = leg(LegEnd::Nameless, FixRole::Enroute, false);
    let mut plan = list(lines, 5, None);
    let seen = drawn(plan, None);
    let cyan = all(&seen, CYAN);
    let names = ["2000", "FT", "MANSEQ", "FIX"];
    assert_eq!(
        cyan.iter()
            .filter(|word| names.contains(&word.as_str()))
            .count(),
        3 + 5
    );
    assert!(!cyan.iter().any(|word| word.starts_with("Departure")));
    let white = all(&seen, WHITE);
    assert_eq!(white.iter().filter(|word| *word == "hdg ").count(), 2);
    assert_eq!(white.iter().filter(|word| *word == " faf").count(), 1);
    // The name of the procedure is there with the procedure.
    plan.procedures = window().loaded;
    let above = "Departure - KAAA-RW01.AWAY4.AWAYS".to_owned();
    assert!(all(&drawn(plan, None), CYAN).contains(&above));
}

/// As in 02177-03b#fig-5-60, where the ground of the cursor reaches to the end of the unit.
///
/// [2: FPL-247]
#[test]
fn a_point_on_the_way_has_its_distance_behind_its_name() {
    let line = |along_nm| {
        let line = point("ICT", Stands::Ahead, None, None);
        line.map(|line| match line {
            Line::Point(point) => Line::Point(Point {
                name: LegName {
                    along_nm,
                    ..point.name
                },
                ..point
            }),
            line => line,
        })
    };
    let mut lines = [None; PLAN_LINES];
    for (place, nm) in [Some(-12), Some(5), None].into_iter().enumerate() {
        lines[place] = line(nm);
    }
    let on = |line, is_dark| {
        let on = CursorOn::Name;
        let cursor = Some(ListCursor { line, on, is_dark });
        let plan = list(lines, 3, None);
        drawn(PlanList { cursor, ..plan }, None)
    };
    let cyan = all(&on(0, true), CYAN);
    for name in ["ICT -12", "ICT +5", "ICT"] {
        assert!(cyan.contains(&name.to_owned()), "{cyan:?}");
    }
    let mut wide = [0, 2].map(|line| {
        let seen = on(line, false);
        let written: &[&str] = if line == 0 {
            &["ICT -12", "NM"]
        } else {
            &["ICT"]
        };
        assert_eq!(all(&seen, BLACK), written);
        let near = PLACES.first + PLACES.pitch * line as f32;
        let lit = areas(&seen, CYAN)
            .into_iter()
            .filter(|area| area.len() == 4 && (area[0][1] + area[2][1] - 2.0 * near).abs() < 1.0);
        let widths = lit.map(|area| area[1][0] - area[0][0]);
        widths.fold(0.0, f32::max)
    });
    wide[0] -= wide[1];
    // Four letters and a smaller unit.
    assert!(wide[0] > 40.0, "{wide:?}");
}

/// The line of a procedure is lit over its whole width, and dark for the other half of the second: 02177-03b#fig-5-71
/// and #fig-5-75. The triangle stands before it.
///
/// [2: PRC-114]
#[test]
fn the_line_of_a_procedure_is_lit_from_side_to_side() {
    let mut lines = [None; PLAN_LINES];
    lines[0] = point("ANY", Stands::Ahead, None, None);
    lines[1] = Some(Line::Procedure(ProcedureKind::Departure));
    for is_dark in [false, true] {
        let cursor = Some(ListCursor {
            line: 1,
            on: CursorOn::Name,
            is_dark,
        });
        let plan = PlanList {
            cursor,
            procedures: window().loaded,
            ..list(lines, 5, None)
        };
        let seen = drawn(plan, None);
        let [x, width] = PLACES.heading;
        let middle = PLACES.first + PLACES.pitch;
        let wide = |area: &Vec<[f32; 2]>| area.len() == 4 && area[1][0] - area[0][0] == width;
        let lit: Vec<_> = areas(&seen, CYAN).into_iter().filter(wide).collect();
        let name = "Departure - KAAA-RW01.AWAY4.AWAYS";
        let has = |colour| all(&seen, colour).iter().any(|word| word == name);
        assert_eq!([has(BLACK), has(CYAN)], [!is_dark, is_dark]);
        assert_eq!(lit.len(), usize::from(!is_dark));
        for area in lit {
            assert!(area[0][0] < x);
            assert!(
                area[0][1] > middle - PLACES.pitch / 2.0
                    && area[2][1] < middle + PLACES.pitch / 2.0
            );
        }
        let mut triangles = areas(&seen, CYAN)
            .into_iter()
            .filter(|area| area.len() == 3);
        let tip = triangles.next().unwrap()[1];
        assert!(tip[0] < x && tip[1] < middle && tip[1] > middle - PLACES.pitch / 2.0);
        assert_eq!(triangles.count(), 0);
    }
}

#[test]
fn ten_lines_end_inside_the_box() {
    let last = PLACES.first + PLACES.pitch * (PLAN_LINES as f32 - 1.0);
    assert!(last + PLACES.names.size / 2.0 < BOX.y + BOX.h);
}

/// [2: FPL-051]
#[test]
fn the_scroll_bar_is_there_for_the_eleventh_line() {
    let lines = [Some(Line::Room); PLAN_LINES];
    let has_bar = |count| {
        let seen = told(lines, count, None);
        // A place that is no number would take everything away.
        assert_eq!(all(&seen, CYAN).len(), PLAN_LINES + 1);
        !areas(&seen, BAR_COLOUR).is_empty()
    };
    assert_eq!([PLAN_LINES, PLAN_LINES + 1].map(has_bar), [false, true]);
}

/// Of the row for this page the procedures and airways are missing.
#[test]
fn the_page_of_a_stored_plan_has_its_number_before_its_name() {
    let mut lines = [None; PLAN_LINES];
    lines[0] = heading("Origin", ident("KMKC"), None);
    lines[1] = point("TOP", Stands::Ahead, Some(148), Some(7.6));
    let stored = |is_lit| StoredPage {
        number: 12,
        is_lit,
        question: None,
        fault: None,
    };
    for is_lit in [true, false] {
        let seen = page(lines, 2, None, Some(stored(is_lit)));
        assert_eq!(all(&seen, WHITE)[0], "Stored Flight Plan");
        assert_eq!(all(&seen, LABEL), [HINT, "DTK", "DIS", "ALT"]);
        let cyan = all(&seen, CYAN);
        assert!(cyan.contains(&"KMKC / KCOS".to_owned()));
        assert_eq!(cyan.contains(&"12".to_owned()), !is_lit);
        assert_eq!(all(&seen, BLACK).contains(&"12".to_owned()), is_lit);
    }
    // The number and its ground end before the name begins.
    const { assert!(NUMBER.x + NUMBER.w < PLACES.name[0] && NUMBER.x > BOX.x) };
}
