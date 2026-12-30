// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::flight_display::FlightDisplay;

use super::*;
use crate::seen::{At, Seen, areas, instrument, texts};

fn told(softkeys: Row) -> Vec<Seen> {
    let display = FlightDisplay {
        softkeys,
        ..FlightDisplay::default()
    };
    instrument(&display, 9)
}

fn key(label: &'static str, look: Look, bar: Option<bool>) -> Option<Softkey> {
    Some(Softkey {
        label,
        look,
        bar,
        choice: None,
    })
}

/// The corners of every key of this colour. The shade over it is a plain rectangle.
fn rounded(seen: &[Seen], colour: Rgba8) -> Vec<Vec<At>> {
    let mut all = areas(seen, colour);
    all.retain(|corners| corners.len() > 4);
    all
}

/// The middle of a slot, counted from 1.
fn middle(slot: u8) -> f32 {
    1.2 + 85.1 * (f32::from(slot) - 0.5)
}

/// [2: SYS-148]
#[test]
fn twelve_labels_stand_over_their_keys() {
    let names = [
        "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12",
    ];
    let seen = told(names.map(|name| key(name, Look::Plain, None)));
    let shown = texts(&seen, WHITE);
    assert_eq!(shown.len(), 12);
    for ((name, [x, y]), (slot, wanted)) in shown.iter().zip((1..).zip(names)) {
        assert_eq!(name, wanted);
        assert!((x - middle(slot)).abs() < 0.1, "{name} {x}");
        assert!((y - 751.8).abs() < 0.1);
    }
}

/// The word is of another colour than the label, and both keep within the key.
///
/// [2: SYS-150]
#[test]
fn the_choice_that_is_taken_stands_after_the_label() {
    let mut row = Row::default();
    row[9] = key("Detail", Look::Plain, None).map(|key| Softkey {
        choice: Some("All"),
        ..key
    });
    let seen = told(row);
    let [(label, [from, _])] = &texts(&seen, WHITE)[..] else {
        panic!();
    };
    let [(choice, [to, _])] = &texts(&seen, CYAN)[..] else {
        panic!();
    };
    assert_eq!((label.as_str(), choice.as_str()), ("Detail", "All"));
    assert!((from - (middle(10) - 38.3)).abs() < 1.0, "{from}");
    assert!((to - (middle(10) + 36.5)).abs() < 1.0, "{to}");
}

/// [2: SYS-153, SYS-156]
#[test]
fn each_key_is_found_where_its_label_stands() {
    for slot in 1..=12 {
        assert_eq!(softkey_at(pt(middle(slot), Y)), Some(slot));
        assert_eq!(softkey_at(pt(middle(slot), FIELD.y)), Some(slot));
        assert_eq!(softkey_at(pt(middle(slot), FIELD.y - 1.0)), None);
        assert_eq!(softkey_at(pt(middle(slot), SCREEN.h)), None);
    }
    let end = FIRST + 12.0 * PITCH;
    assert_eq!(softkey_at(pt(FIRST - 1.0, Y)), None);
    assert_eq!(softkey_at(pt(FIRST, Y)), Some(1));
    assert_eq!(softkey_at(pt(FIRST + PITCH, Y)), Some(2));
    assert_eq!(softkey_at(pt(end - 0.5, Y)), Some(12));
    assert_eq!(softkey_at(pt(end + 0.5, Y)), None);
    assert_eq!(softkey_at(pt(f32::NAN, Y)), None);
}

#[test]
fn a_label_looks_as_its_key_stands() {
    let mut row = Row::default();
    row[1] = key("Map/HSI", Look::Subdued, None);
    row[11] = key("Alerts", Look::Marked, None);
    let seen = told(row);
    let words = |colour| texts(&seen, colour).into_iter().map(|(word, _)| word);
    assert!(words(WHITE).next().is_none());
    assert!(words(IDLE).eq(["Map/HSI"]));
    assert!(words(BLACK).eq(["Alerts"]));
    // Its ground is light, and that of no other key.
    let [_, light] = MARKED;
    let grounds = rounded(&seen, light);
    let [ground] = &grounds[..] else {
        panic!("{grounds:?}");
    };
    assert!(ground.iter().all(|[x, _]| (x - middle(12)).abs() < 42.0));
}

/// [2: ANN-025]
#[test]
fn a_warning_and_a_caution_have_their_colours_in_the_last_cell() {
    for (label, look, letters, ground) in [
        ("WARNING", Look::Warning, WHITE, WARNING),
        ("CAUTION", Look::Caution, BLACK, CAUTION),
    ] {
        let mut row = Row::default();
        row[11] = key(label, look, None);
        let seen = told(row);
        let all = texts(&seen, letters);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].0, label);
        let grounds = rounded(&seen, ground);
        let [ground] = &grounds[..] else {
            panic!("{grounds:?}");
        };
        assert!(ground.iter().all(|[x, _]| (x - middle(12)).abs() < 42.0));
    }
}

/// Dark letters on a light ground look thinner than light ones, so they are heavier.
#[test]
fn a_marked_label_has_heavier_letters() {
    let mut row = Row::default();
    row[0] = key("CAS", Look::Plain, None);
    row[11] = key("Alerts", Look::Marked, None);
    let seen = told(row);
    let face = |colour| {
        let mut letters = seen.iter().filter(|one| {
            one.colour == colour && matches!(&one.shape, crate::seen::Shape::Text(..))
        });
        letters.next().and_then(|one| one.face)
    };
    assert_eq!(face(WHITE), Some(FaceId::Regular.slot()));
    assert_eq!(face(BLACK), Some(FaceId::Bold.slot()));
}

/// [2: SYS-149]
#[test]
fn the_bar_is_green_when_on_and_gray_when_off() {
    let mut row = Row::default();
    row[2] = key("TFC Map", Look::Plain, Some(true));
    row[4] = key("OBS", Look::Plain, Some(false));
    row[5] = key("CDI", Look::Plain, None);
    let seen = told(row);
    for (colour, slot) in [(KEY_ON, 3), (OFF, 5)] {
        let bars = areas(&seen, colour);
        let [bar] = &bars[..] else {
            panic!("{colour:?}: {bars:?}");
        };
        let middle = middle(slot);
        assert!(bar.iter().all(|[x, y]| {
            ((x - middle).abs() - 16.0).abs() < 0.1 && (763.7..=768.0).contains(y)
        }));
    }
}

#[test]
fn a_slot_without_a_key_is_blank() {
    let seen = told(Row::default());
    for colour in [WHITE, IDLE, BLACK] {
        assert!(texts(&seen, colour).is_empty());
    }
    let [_, low] = KEY;
    assert_eq!(rounded(&seen, low).len(), 12);
}

/// The word and the sign stand in the middle of the key together: 02177-03b#fig-5-57.
///
/// [2: VNV-088] [2: FPL-050]
#[test]
fn the_sign_of_the_direct_to_stands_beside_its_word() {
    for (look, colour) in [(Look::Plain, WHITE), (Look::Subdued, IDLE)] {
        let mut row = Row::default();
        row[7] = key("VNV", look, None);
        let seen = told(row);
        let words = texts(&seen, colour);
        let at = |word: &str| words.iter().find(|(one, _)| one == word).unwrap().1;
        let ([name, name_y], [sign, sign_y]) = (at("VNV"), at("D"));
        assert_eq!((name_y, sign_y), (Y, Y));
        let arrows = areas(&seen, colour);
        let arrow = arrows.iter().find(|corners| corners.len() == 7).unwrap();
        let ends = |least: f32, corner: &At| least.min(corner[0]);
        let from = arrow.iter().fold(f32::MAX, ends);
        let to = arrow
            .iter()
            .fold(f32::MIN, |most, corner| most.max(corner[0]));
        assert!(name < from && from < sign && sign < to);
        assert!((to - from - 25.0).abs() < 0.01);
        let edges = [
            name - (middle(8) - PITCH / 2.0),
            middle(8) + PITCH / 2.0 - to,
        ];
        assert!((edges[0] - edges[1]).abs() < 1.7, "{edges:?}");
    }
}
