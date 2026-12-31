// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use avionics_base::memory::{Ident, Name};
use avionics_base::navdata::{
    ApproachGuidance, EmptyNavDb, NavPoint, PlaceName, PointKind, Region,
};
use sim1000_avionics::flight_display::{FlightDisplay, Window};
use sim1000_avionics::key_window::KeyWindow;
use sim1000_avionics::minimum_altitude::{Compensated, Stage};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::plan_work::PlanFault;
use sim1000_avionics::procedure_loading::{LINES, Sequence, SequenceLine, Titled};
use sim1000_avionics::temperature_compensation::DestinationAir;
use sim1000_avionics::waypoint::{Found, Search, Waypoint};

use super::*;
use crate::colours::LABEL;
use crate::seen::{At, Seen, instrument, right, texts};

pub(crate) fn titled(title: &str, guidance: ApproachGuidance) -> Titled {
    Titled {
        title: Name::new(title).unwrap(),
        guidance,
        nth: 0,
    }
}

/// A leg with this course and this length. Of a heading the course is negative.
fn step(end: LegEnd, role: FixRole, course: i16, nm: f64) -> Option<SequenceLine> {
    Some(SequenceLine {
        name: LegName {
            end,
            is_heading: course < 0,
            role,
            along_nm: None,
            is_hold: false,
        },
        course: (course != 0).then_some(course.unsigned_abs()),
        distance_nm: (nm > 0.0).then_some(nm),
    })
}

pub(crate) fn point(name: &str) -> LegEnd {
    LegEnd::Point(Ident::new(name).unwrap())
}

fn sequence(steps: &[Option<SequenceLine>], all: usize) -> Sequence {
    let mut sequence = Sequence::default();
    for (line, step) in sequence.lines.iter_mut().zip(steps) {
        *line = *step;
    }
    sequence.begins = steps[0].map(|step| step.name.role);
    sequence.all = all;
    sequence
}

fn airport(ident: &str) -> Found {
    let ident = Ident::new(ident).unwrap();
    let point = NavPoint {
        name: PlaceName::new("CITY MUNI").unwrap(),
        region: Region::new("CO").unwrap(),
        ..NavPoint::new(ident, PointKind::Airport, LatLon::new(1.0, 0.0))
    };
    let mut waypoint = Waypoint::of_the_database(&point, &EmptyNavDb);
    waypoint.city = PlaceName::new("SPRINGS").unwrap();
    Found {
        waypoint,
        has_others: false,
    }
}

/// The page with a departure, as 02177-03b#fig-5-68 has it, with made-up names.
pub(crate) fn departure() -> LoadingPage {
    let enroute = FixRole::Enroute;
    let steps = [
        step(point("RW01"), enroute, 0, 0.0),
        step(LegEnd::Altitude(2000), enroute, -8, 0.0),
        step(LegEnd::ByHand, enroute, -8, 0.0),
        step(point("AWAYS"), enroute, 0, 0.0),
    ];
    LoadingPage {
        kind: ProcedureKind::Departure,
        is_viewed: false,
        has_cursor: true,
        cursor: Cursor::Load,
        is_dark: false,
        search: Search::whole(Some(Ident::new("KAAA").unwrap())),
        airport: Some(airport("KAAA")),
        selection: Some(Selection {
            titled: titled("AWAY4", ApproachGuidance::Visual),
            runway: Some(Ident::new("01").unwrap()),
            transition: Some(Name::new("AWAYS").unwrap()),
        }),
        has_none: false,
        list: None,
        minimum: None,
        frequency: None,
        sequence: sequence(&steps, 4),
        over: None,
        has_menu: false,
    }
}

/// The page with an approach, as 02177-03b#fig-5-74 has it, with made-up names and more legs than have room.
pub(crate) fn approach() -> LoadingPage {
    let steps = [
        step(point("BEGIN"), FixRole::Initial, 0, 0.0),
        step(point("TURNS"), FixRole::Enroute, 259, 6.0),
        step(point("FINAL"), FixRole::Final, 349, 7.6),
        step(point("RW35R"), FixRole::MissedApproachPoint, 349, 5.1),
        step(LegEnd::Altitude(6370), FixRole::Missed, 349, 0.0),
        step(point("HOLDS"), FixRole::MissedHold, 0, 0.0),
    ];
    let ident = Ident::new("KBBB").unwrap();
    LoadingPage {
        kind: ProcedureKind::Approach,
        cursor: Cursor::Activate,
        search: Search::whole(Some(ident)),
        airport: Some(airport("KBBB")),
        selection: Some(Selection {
            titled: titled("RNAV Y 35R", ApproachGuidance::Lpv),
            runway: Some(Ident::new("35R").unwrap()),
            transition: Some(Name::new("BEGIN").unwrap()),
        }),
        minimum: Some(PageMinimum {
            set: None,
            air: Some(DestinationAir {
                airport: ident,
                elevation_ft: Some(6187.0),
                celsius: None,
            }),
        }),
        sequence: sequence(&steps, 6),
        ..departure()
    }
}

/// The same with the minimum altitude and the radio aid of an approach by radio.
pub(crate) fn by_radio() -> LoadingPage {
    let mut page = approach();
    let its = page.minimum.as_mut().unwrap();
    let air = its.air.as_mut().unwrap();
    air.celsius = Some(-15);
    its.set = Some(MinimumAltitude {
        feet: 6390,
        compensated: Some(Compensated {
            air: Some(*air),
            feet: Some(6410),
        }),
        stage: Stage::Set,
    });
    page.selection.as_mut().unwrap().titled = titled("ILS 35R", ApproachGuidance::Ils);
    page.frequency = Some((Name::new("I-ABC").unwrap(), 110_900));
    page
}

/// The page with the list of the approaches open, as in 02177-03b#fig-5-72.
pub(crate) fn listing() -> LoadingPage {
    let titles = [
        ("VISUAL 17L", ApproachGuidance::Visual),
        ("ILS 17L", ApproachGuidance::Ils),
        ("ILS 35L", ApproachGuidance::Ils),
        ("RNAV X 35R", ApproachGuidance::LnavPlusV),
        ("RNAV Y 17L", ApproachGuidance::Lpv),
        ("RNAV Y 35R", ApproachGuidance::Lpv),
        ("RNAV 17R", ApproachGuidance::Lnav),
        ("NDB 35L", ApproachGuidance::Ndb),
        ("VOR 17R", ApproachGuidance::Vor),
        ("VOR 35L", ApproachGuidance::Vor),
    ];
    let lines = titles.map(|(title, guidance)| Some(Item::Title(titled(title, guidance))));
    assert_eq!(lines.len(), LINES);
    LoadingPage {
        cursor: Cursor::Title,
        list: Some(Choice {
            lines,
            above: 2,
            all: 14,
            selected: 7,
        }),
        ..approach()
    }
}

/// The number of the window among the scenes of the flight display.
const SCENE: usize = 12;

/// What the multi-function display shows with this page.
pub(crate) fn on_the_right(page: LoadingPage) -> Vec<Seen> {
    let display = MultiFunctionDisplay {
        key: Some(KeyWindow::Loading(page)),
        ..MultiFunctionDisplay::default()
    };
    right(&display).into_iter().flatten().collect()
}

/// What each display shows of it.
pub(crate) fn both(page: LoadingPage) -> [Vec<Seen>; 2] {
    let flight = FlightDisplay {
        window: Some(Window::Loading(page)),
        ..FlightDisplay::default()
    };
    [instrument(&flight, SCENE), on_the_right(page)]
}

/// The words in these colours of the page, each with its place.
pub(crate) fn written(seen: &[Seen]) -> Vec<(String, At)> {
    let colours = [WHITE, CYAN, LABEL, BLACK].into_iter();
    colours.flat_map(|colour| texts(seen, colour)).collect()
}

#[track_caller]
pub(crate) fn has(seen: &[Seen], words: &[&str]) {
    let written = written(seen);
    for word in words {
        let is_there = written.iter().any(|(it, _)| it == word);
        assert!(is_there, "{word:?} in {written:?}");
    }
}

pub(crate) fn lit(seen: &[Seen]) -> String {
    let words = texts(seen, BLACK).into_iter();
    words.map(|(word, _)| word).collect()
}

#[test]
fn a_box_has_what_is_chosen_and_the_one_with_the_cursor_is_lit() {
    for seen in both(departure()) {
        has(&seen, &["KAAA", "AWAY4", "RW01", "AWAYS", "Load?"]);
        assert_eq!(lit(&seen), "Load?");
    }
    for seen in both(approach()) {
        let words = [
            "RNAV",
            "GPS",
            " Y 35R LPV",
            "BEGIN",
            " iaf",
            "Off",
            "Activate?",
        ];
        has(&seen, &words);
        assert_eq!(lit(&seen), "Activate?");
    }
    let mut page = approach();
    // The first leg of all counts, and not the first one in sight.
    let first = page.sequence.lines[0].as_mut().unwrap();
    first.name.role = FixRole::Enroute;
    for (begins, wanted) in [(FixRole::Initial, 1), (FixRole::Enroute, 0)] {
        page.sequence.begins = Some(begins);
        for seen in both(page) {
            let written = written(&seen);
            let words = written.iter().filter(|(word, _)| word == " iaf");
            assert_eq!(words.count(), wanted);
        }
    }
    page.selection.as_mut().unwrap().transition = None;
    page.sequence = Sequence::default();
    page.cursor = Cursor::Transition;
    for seen in both(page) {
        assert_eq!(lit(&seen), "VECTORS");
    }
    (page.kind, page.cursor) = (ProcedureKind::Departure, Cursor::Load);
    let own = page.selection.as_mut().unwrap();
    (own.titled, own.runway) = (departure().selection.unwrap().titled, None);
    for seen in both(page) {
        has(&seen, &["ALL", NOTHING]);
    }
    page.selection = None;
    for seen in both(page) {
        let lines = written(&seen);
        let lines = lines.iter().filter(|(word, _)| word == NOTHING);
        assert!(lines.count() >= 3);
    }
    page.has_none = true;
    for seen in both(page) {
        has(&seen, &["NONE", NOTHING]);
    }
}

/// So many lines are in sight, and a bar says that there are more.
#[test]
fn an_open_list_has_its_lines_one_below_the_other() {
    for seen in both(listing()) {
        let all = written(&seen);
        let place = |word: &str| all.iter().rev().find(|(it, _)| it == word).unwrap().1;
        let [first, second, last] = ["VISUAL 17L", "ILS 17L", "VOR 35L"].map(place);
        let pitch = second[1] - first[1];
        assert!((last[1] - first[1] - 9.0 * pitch).abs() < 0.1);
        assert!(first[0] == second[0] && first[0] == last[0]);
        let lit: String = lit(&seen);
        assert!(lit.contains("RNAVGPS Y 35R LPV"), "{lit}");
    }
}

#[test]
fn what_is_asked_or_said_stands_over_the_page() {
    let over = |over| LoadingPage {
        over: Some(over),
        ..approach()
    };
    let (is_yes, flies) = (true, false);
    for seen in both(over(Over::Monitoring { is_yes, flies })) {
        has(
            &seen,
            &["NOT APPROVED FOR GPS - GPS guidance is", "Yes", "No"],
        );
        assert!(lit(&seen).contains("Yes"));
    }
    for seen in both(over(Over::Obstacles { is_yes, flies })) {
        has(&seen, &["Obstacle clearance is not", "OK", "or", "Cancel"]);
        assert!(lit(&seen).contains("OK"));
    }
    for (trouble, words) in [
        (Trouble::NoneThere, "No procedures of this kind"),
        (Trouble::Unreadable, "Navigation database cannot be read."),
        (Trouble::TooMany, "Procedure is too long to be shown."),
        (Trouble::Changed, "Navigation database has changed."),
        (
            Trouble::Elsewhere(ProcedureKind::Arrival),
            "Remove arrival first.",
        ),
        (
            Trouble::Elsewhere(ProcedureKind::Approach),
            "Remove approach first.",
        ),
        (Trouble::Plan(PlanFault::Full), "Flight plan is full."),
    ] {
        for seen in both(over(Over::Trouble(trouble))) {
            has(&seen, &[words]);
        }
    }
}

/// The question about the obstacles is drawn as in the figure, whose places are those behind the words, in its pixels
/// from the corner of the question. Its buttons answer it, and the one with the cursor is lit as a whole.
#[test]
fn the_question_about_the_obstacles_is_as_in_figure_5_73() {
    // So many pixels of the figure are one unit.
    const SCALE: f32 = 2.21;
    let figure = [
        ("Obstacle clearance is not", 318.0, 55.0),
        ("provided for visual", 318.0, 112.0),
        ("approaches", 327.0, 170.0),
        ("OK", 161.0, 255.0),
        ("or", 326.0, 255.0),
        ("Cancel", 494.0, 255.0),
    ];
    let page = |is_yes| LoadingPage {
        over: Some(Over::Obstacles {
            is_yes,
            flies: false,
        }),
        ..approach()
    };
    for seen in both(page(true)) {
        let all = written(&seen);
        let place = |word: &str| all.iter().find(|(it, _)| it == word).unwrap().1;
        let corner = {
            let [x, y] = place("OK");
            [x - 161.0 / SCALE, y - 255.0 / SCALE]
        };
        for (word, x, y) in figure {
            let [is_x, is_y] = place(word);
            let away = [is_x - corner[0] - x / SCALE, is_y - corner[1] - y / SCALE];
            assert!(away.iter().all(|away| away.abs() < 5.0), "{word}: {away:?}");
        }
        assert!(lit(&seen).contains("OK") && !lit(&seen).contains("Cancel"));
    }
    for seen in both(page(false)) {
        assert!(lit(&seen).contains("Cancel") && !lit(&seen).contains("OK"));
    }
}

#[test]
fn the_menu_offers_to_load_and_to_fly_the_approach() {
    let page = LoadingPage {
        has_menu: true,
        ..approach()
    };
    for seen in both(page) {
        assert!(lit(&seen).contains("Load & Activate Approach"));
    }
}
