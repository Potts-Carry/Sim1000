// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::memory::Ident;
use sim_glass::{Faces, Rgba8};
use sim1000_avionics::catalogue_page::LINES;
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::stored_plans::{PlanComment, PlanInfo, PlanName};

use super::*;
use crate::multi_function_display::named_box::tests::boxes;
use crate::seen::{Seen, areas, right, texts};

const NOBODY: &str = "______ / ______";

fn named(comment: &str, ends: [&str; 2]) -> PlanName {
    PlanName {
        comment: PlanComment::new(comment).unwrap(),
        ends: ends.map(|end| Ident::new(end).ok()),
    }
}

/// The page of the figure, with the cursor on the third plan.
fn three() -> CataloguePage {
    let mut lines = [None; LINES];
    lines[0] = Some(named("", ["KMKC", "KCOS"]));
    lines[1] = Some(named("WEEKEND", ["KMKC", "KCOS"]));
    lines[2] = Some(named("", ["KMCI", "KEND"]));
    CataloguePage {
        used: 3,
        free: 96,
        lines,
        cursor: Some(2),
        info: Some(PlanInfo {
            ends: named("", ["KMCI", "KEND"]).ends,
            nm: Some(293.2),
        }),
        ..CataloguePage::default()
    }
}

/// The scenes that the page adds to those of every page.
fn told(page: CataloguePage) -> Vec<Vec<Seen>> {
    let shown = MultiFunctionDisplay {
        catalogue: Some(page),
        ..MultiFunctionDisplay::default()
    };
    let without = right(&MultiFunctionDisplay::default()).len();
    right(&shown).split_off(without)
}

fn all(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let texts = texts(seen, colour).into_iter();
    texts.map(|(word, _)| word).collect()
}

/// [2: FPL-056] [2: FPL-232]
#[test]
fn the_page_has_the_counts_the_list_and_the_chosen_plan() {
    let [seen] = &told(three())[..] else {
        panic!("one scene for the page");
    };
    let mut cyan = vec!["KMKC / KCOS", "WEEKEND"];
    cyan.resize(LINES - 1, NOBODY);
    assert_eq!(all(seen, CYAN), cyan);
    assert_eq!(all(seen, BLACK), ["KMCI / KEND"]);
    let white = all(seen, WHITE);
    for word in ["3", "96", "12", "KMCI", "KEND", "293", "NM", "_____", "FT"] {
        assert!(white.iter().any(|it| it == word), "{word}: {white:?}");
    }
    let labels = [
        "Used",
        "Empty",
        "Departure",
        "Destination",
        "Total Distance",
        "Enroute Safe Altitude",
    ];
    assert_eq!(all(seen, LABEL), labels);
}

/// In the dark half of its flashing the cursor is not seen, and without a plan there are lines.
///
/// [2: FPL-232 limit]
#[test]
fn what_is_not_there_has_lines() {
    let dark = CataloguePage {
        is_dark: true,
        info: None,
        ..three()
    };
    let seen = &told(dark)[0];
    assert!(all(seen, BLACK).is_empty());
    let white = all(seen, WHITE);
    assert_eq!(white.iter().filter(|it| *it == ROOM).count(), 2);
    assert!(white.iter().any(|it| it == "____"), "{white:?}");
    // The list goes on below, which the bar says.
    let below = CataloguePage {
        above: 87,
        ..three()
    };
    let numbers = all(&told(below)[0], WHITE);
    assert!(numbers.contains(&"99".to_owned()));
    assert!(!numbers.contains(&"100".to_owned()));
}

/// Places in 02177-03b#fig-5-43, each with the size of its pixels.
#[test]
fn the_page_is_as_large_as_in_the_figure() {
    let seen = &told(three())[0];
    let near = |is: f32, to: f32| assert!((is - to).abs() < 2.0, "{is} {to}");
    let measured = [[80.5, 122.9], [148.5, 522.1], [547.6, 680.1]];
    assert_eq!(boxes(seen).count(), measured.len());
    for ([left, top, _, foot], to) in boxes(seen).zip(measured) {
        near(left, 598.0);
        near(top, to[0]);
        near(foot, to[1]);
    }
    let ground = &areas(seen, CYAN)[0];
    near(ground[0][0], 656.1);
    near(ground[2][0], 898.5);
    let place = |word: &str, colour| {
        let texts = texts(seen, colour);
        let (_, at) = texts.iter().find(|(it, _)| it == word).unwrap();
        *at
    };
    near(place("KMKC / KCOS", CYAN)[1], 170.6);
    near(place("12", WHITE)[1], 501.7);
    near(place("Enroute Safe Altitude", LABEL)[1], 661.2);
    // The longest comment stays in the box.
    let faces = Faces::load().unwrap();
    let widest = faces
        .width(VALUE.face, VALUE.size, &"W".repeat(25))
        .unwrap();
    assert!(widest > NAMED[1], "{widest}: it is made to fit");
}

/// [2: FPL-201] [2: FPL-215] [2: FPL-216] [2: FPL-217] [2: FPL-218]
#[test]
fn a_question_stands_over_the_page_with_its_answers() {
    for (question, words) in [
        (CatalogueQuestion::Activate, "Activate stored flight plan?"),
        (
            CatalogueQuestion::Invert,
            "Invert and activate stored flight plan?",
        ),
        (CatalogueQuestion::Copy(4), "Copy to flight plan 4?"),
        (CatalogueQuestion::Delete(3), "Delete flight plan 3?"),
        (CatalogueQuestion::DeleteAll, "Delete all flight plans?"),
    ] {
        for (answer, lit) in [(Answer::Ok, "OK"), (Answer::Cancel, "Cancel")] {
            let page = CataloguePage {
                question: Some((question, answer)),
                ..three()
            };
            let scenes = told(page);
            assert_eq!(scenes.len(), 2);
            let white = all(&scenes[1], WHITE);
            assert_eq!(white.join(" ").trim(), words);
            assert_eq!(all(&scenes[1], BLACK), [lit]);
        }
    }
    // The key that confirms asks the same with a third answer.
    let page = CataloguePage {
        question: Some((CatalogueQuestion::ActivateOrEdit, Answer::Edit)),
        ..three()
    };
    let scenes = told(page);
    assert_eq!(all(&scenes[1], WHITE)[0], "Activate stored flight plan?");
    assert_eq!(all(&scenes[1], CYAN), ["OK", "Cancel"]);
    assert_eq!(all(&scenes[1], BLACK), ["Edit"]);
    for (fault, words) in [
        (StoredFault::Full, "Flight plan memory is full."),
        (
            StoredFault::Unreadable,
            "Navigation database cannot be read.",
        ),
        (
            StoredFault::NoProcedure,
            "Procedure is no longer available. Edit stored flight plan.",
        ),
        (
            StoredFault::NoWaypoint,
            "User waypoint was moved or deleted. Remove it from flight plan.",
        ),
        (
            StoredFault::NoRoom,
            "Procedures no longer fit in flight plan. Create a new flight plan.",
        ),
    ] {
        let page = CataloguePage {
            fault: Some(fault),
            ..three()
        };
        let scenes = told(page);
        let white = all(&scenes[1], WHITE).join(" ");
        assert!(white.starts_with(words), "{white:?}");
        assert!(all(&scenes[1], BLACK).is_empty());
    }
}
