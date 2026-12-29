// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::navdata::PointKind;
use sim_glass::Faces;
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::plan_work::PlanWindow;
use sim1000_avionics::setup::Units;
use sim1000_avionics::user_points::{Comment, Reference, UserPoint};
use sim1000_avionics::waypoint::Search;

use super::super::tests::{all, told};
use super::*;
use crate::colours::{BLACK, LABEL, WHITE};
use crate::seen::{Seen, Shape, right, texts};

fn radial(name: &str, tenths: u16) -> Radial {
    Radial {
        ident: Ident::new(name).unwrap(),
        kind: PointKind::Vor,
        at: LatLon::new(39.3, -94.7),
        tenths,
    }
}

/// The page with a waypoint of this reference, and the cursor on a field.
fn page(reference: Reference, field: Option<Field>) -> UserPage {
    let point = UserPoint {
        ident: Ident::new("USR").unwrap(),
        at: LatLon::new(-37.822, 97.413_333),
        reference,
        comment: Comment::EMPTY,
        is_temporary: false,
    };
    UserPage {
        point: Some(point),
        form: Some(Form::of(&point)),
        cursor: field.map(|field| Cursor {
            field,
            ..Cursor::default()
        }),
        ..UserPage::default()
    }
}

fn of_the_figure(field: Option<Field>) -> UserPage {
    let from = (radial("MCI", 1_827), 261);
    page(Reference::Distance(Some(from)), field)
}

fn seen(page: UserPage) -> Vec<Seen> {
    told(page).remove(0)
}

/// Where this word was put.
fn place(seen: &[Seen], word: &str, colour: sim_glass::Rgba8) -> [f32; 2] {
    let words = texts(seen, colour);
    let found = words.iter().find(|(it, _)| it == word);
    found.unwrap_or_else(|| panic!("{word} in {words:?}")).1
}

/// Places in 02177-03b#fig-5-34, where one unit is a little more than one pixel.
///
/// [2: WPT-068] [2: WPT-097]
#[test]
fn a_radial_and_a_distance_stand_where_they_do_in_the_figure() {
    let seen = seen(of_the_figure(None));
    for (word, colour, at) in [("RAD", LABEL, HEADS_X[0]), ("DIS", LABEL, HEADS_X[1])] {
        let [x, y] = place(&seen, word, colour);
        assert!(
            (x - at).abs() < 0.1 && (y - HEADS_Y).abs() < 1.0,
            "{word} {x} {y}"
        );
    }
    for word in ["MCI", "182.7", "\u{b0}", "26.1", "NM", "RAD/DIS"] {
        let [_, y] = place(&seen, word, CYAN);
        let line = if word == "RAD/DIS" {
            TYPE_Y
        } else {
            LINES_Y[0]
        };
        assert!((y - line).abs() < 2.5, "{word} {y}");
    }
    let words = all(&seen, WHITE);
    assert!(
        words.iter().any(|word| word == "Reference Waypoints"),
        "{words:?}"
    );
    assert!(!words.iter().any(|word| word == "Information"));
}

/// The middle of a value stays below its head, and a long distance ends before the edge of the box: 02177-03b#fig-5-34
/// and 02177-00b#fig-5-40.
#[test]
fn the_figures_stand_in_the_middle_below_the_heads() {
    let faces = Faces::load().unwrap();
    let wide = |style: Text, word: &str| faces.width(style.face, style.size, word).unwrap();
    for (tenths, words) in [(261, "26.1"), (1_148, "114.8"), (5, "0.5")] {
        let from = Reference::Distance(Some((radial("MCI", 1_827), tenths)));
        let seen = seen(page(from, None));
        let [left, _] = place(&seen, words, CYAN);
        let long = wide(VALUE, words) + wide(UNIT, "NM");
        let end = (HEADS_X[1] + long / 2.0).min(FIGURES_END);
        assert!((left + long - end).abs() < 0.5, "{words} {left} {long}");
        let [left, _] = place(&seen, "182.7", CYAN);
        let middle = left + wide(VALUE, "182.7\u{b0}") / 2.0;
        assert!((middle - HEADS_X[0]).abs() < 0.5, "{middle}");
    }
}

#[test]
fn the_widest_name_ends_before_its_radial() {
    let faces = Faces::load().unwrap();
    let right_end = |seen: &Seen| match &seen.shape {
        Shape::Text(word, [left, _], size, _) if word == "WWWWWW" && *left == IDENT_X => {
            Some(left + faces.width(VALUE.face, *size, word).unwrap())
        }
        Shape::Area(corners) if seen.colour == CYAN => {
            Some(corners.iter().map(|at| at[0]).fold(0.0, f32::max))
        }
        _ => None,
    };
    let both = [radial("WWWWWW", 3_600), radial("WWWWWW", 0)];
    for field in [None, Some(Field::Station(0)), Some(Field::Station(1))] {
        let seen = seen(page(Reference::Radials(both), field));
        let [radial, _] = place(&seen, "360.0", CYAN);
        let ends: Vec<_> = seen.iter().filter_map(right_end).collect();
        assert_eq!(ends.len(), 2 + usize::from(field.is_some()));
        assert!(ends.iter().all(|end| *end < radial), "{ends:?} {radial}");
    }
}

/// [2: WPT-097]
#[test]
fn two_radials_have_a_line_each() {
    let both = [radial("MCI", 0), radial("TOP", 53)];
    let seen = seen(page(Reference::Radials(both), None));
    let words = all(&seen, CYAN);
    for word in ["RAD/RAD", "MCI", "360.0", "TOP", "005.3"] {
        assert!(words.iter().any(|one| one == word), "{word} {words:?}");
    }
    let [_, first] = place(&seen, "MCI", CYAN);
    let [_, second] = place(&seen, "TOP", CYAN);
    assert!((second - first - (LINES_Y[1] - LINES_Y[0])).abs() < 0.1);
    assert!(!all(&seen, LABEL).iter().any(|word| word == "DIS"));
    // The second one does not reach the foot of the box.
    assert!(second + 10.0 < 388.1);
}

/// [2: WPT-118 invalid]
#[test]
fn an_empty_reference_has_dashes() {
    let seen = seen(page(Reference::Distance(None), None));
    let words = all(&seen, CYAN);
    for word in ["______", "___._"] {
        assert!(words.iter().any(|one| one == word), "{word} {words:?}");
    }
    assert_eq!(words.iter().filter(|one| *one == "___._").count(), 2);
}

/// [2: WPT-097]
#[test]
fn a_latitude_and_a_longitude_stand_in_the_other_box() {
    let seen = seen(page(Reference::Place, None));
    let words = all(&seen, CYAN);
    for word in ["LAT/LON", "S", "37\u{b0}49.32'", "E", "097\u{b0}24.80'"] {
        assert!(words.iter().any(|one| one == word), "{word} {words:?}");
    }
    assert!(all(&seen, WHITE).iter().any(|word| word == "Information"));
    assert!(!all(&seen, LABEL).iter().any(|word| word == "RAD"));
}

#[test]
fn the_field_at_the_cursor_is_dark_on_cyan() {
    let lit = |page| all(&seen(page), BLACK).join(" ");
    for (field, word) in [
        (Field::Kind, "RAD/DIS"),
        (Field::Station(0), "MCI"),
        (Field::Radial(0), "182.7"),
        (Field::Distance, "26.1"),
    ] {
        assert_eq!(lit(of_the_figure(Some(field))), word);
        let mut dark = of_the_figure(Some(field));
        dark.cursor.as_mut().unwrap().is_dark = true;
        assert_eq!(lit(dark), "");
    }
    let both = Reference::Radials([radial("MCI", 0), radial("TOP", 53)]);
    for (field, word) in [(Field::Station(1), "TOP"), (Field::Radial(1), "005.3")] {
        assert_eq!(lit(page(both, Some(field))), word);
    }
    for (field, word) in [
        (Field::Latitude, "S 37\u{b0}49.32'"),
        (Field::Longitude, "E 097\u{b0}24.80'"),
    ] {
        assert_eq!(lit(page(Reference::Place, Some(field))), word);
    }
}

/// The page while a number is entered in this field, with the cursor on this figure.
fn entering(reference: Reference, field: Field, place: usize, units: Units) -> Vec<Seen> {
    let mut page = page(reference, Some(field));
    let mut number = page.form.unwrap().entry(field, units.position).unwrap();
    number.place = place;
    page.cursor.as_mut().unwrap().number = Some(number);
    let shown = MultiFunctionDisplay {
        user: Some(page),
        units,
        ..MultiFunctionDisplay::default()
    };
    right(&shown).pop().unwrap()
}

/// The figures of an entry in their order from the left, and the one at the cursor.
fn entered(reference: Reference, field: Field, place: usize, units: Units) -> (String, String) {
    let seen = entering(reference, field, place, units);
    let line = match field {
        Field::Latitude => PLACE_Y[0],
        Field::Longitude => PLACE_Y[1],
        _ => LINES_Y[0],
    };
    let mut letters: Vec<_> = [CYAN, BLACK]
        .into_iter()
        .flat_map(|colour| texts(&seen, colour))
        .filter(|(word, [_, y])| word.chars().count() == 1 && (y - line).abs() < 2.0)
        .collect();
    letters.sort_by(|(_, one), (_, other)| one[0].total_cmp(&other[0]));
    let words = letters.into_iter().map(|(word, _)| word).collect();
    (words, all(&seen, BLACK).concat())
}

/// The points and the signs of the units stand among the figures and are not entered.
///
/// [2: WPT-122]
#[test]
fn what_is_entered_stands_figure_by_figure() {
    let minutes = Units::default();
    let seconds = Units {
        position: PositionFormat::Seconds,
        ..minutes
    };
    let told = Reference::Distance(Some((radial("MCI", 1_827), 261)));
    let is = |all: (String, String), words: &str, lit: &str| {
        assert_eq!((all.0.as_str(), all.1.as_str()), (words, lit));
    };
    is(
        entered(told, Field::Radial(0), 3, minutes),
        "182.7\u{b0}",
        "7",
    );
    // The sign of the radial stands before the distance.
    is(
        entered(told, Field::Distance, 1, minutes),
        "\u{b0}026.1",
        "2",
    );
    let at = Reference::Place;
    is(
        entered(at, Field::Latitude, 0, minutes),
        "S37\u{b0}49.32'",
        "S",
    );
    is(
        entered(at, Field::Longitude, 3, minutes),
        "E097\u{b0}24.80'",
        "7",
    );
    is(
        entered(at, Field::Latitude, 7, seconds),
        "S37\u{b0}49'19.2\"",
        "2",
    );
    is(
        entered(at, Field::Longitude, 4, seconds),
        "E097\u{b0}24'48.0\"",
        "2",
    );
}

/// A distance has all its figures while it is entered, and ends where the longest one does.
#[test]
fn what_is_entered_stands_below_its_head() {
    let told = Reference::Distance(Some((radial("MCI", 1_827), 261)));
    let end = |field, unit| place(&entering(told, field, 0, Units::default()), unit, CYAN)[0];
    let far = end(Field::Distance, "NM");
    assert!((far - FIGURES_END).abs() < 0.1, "{far}");
    let faces = Faces::load().unwrap();
    let wide = faces.width(VALUE.face, VALUE.size, "182.7\u{b0}").unwrap();
    let radial = end(Field::Radial(0), "\u{b0}");
    assert!((radial - wide / 2.0 - HEADS_X[0]).abs() < 0.5, "{radial}");
}

/// The window lies over the page, as over the flight plan.
///
/// [2: WPT-123]
#[test]
fn the_window_for_an_identifier_lies_over_the_page() {
    let mut page = of_the_figure(Some(Field::Station(0)));
    page.window = Some(PlanWindow::Entry {
        search: Search::whole(Some(Ident::new("TOP").unwrap())),
        is_dark: false,
        found: None,
        way: Default::default(),
        lists: None,
    });
    let shown = MultiFunctionDisplay {
        user: Some(page),
        ..MultiFunctionDisplay::default()
    };
    let scenes = right(&shown).len();
    let without = MultiFunctionDisplay {
        user: Some(of_the_figure(Some(Field::Station(0)))),
        ..MultiFunctionDisplay::default()
    };
    assert_eq!(scenes, right(&without).len() + 1);
}
