// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::cell::RefCell;

use avionics_scales::scales::{Mark, Marks};
use rows::ids::row_id;
use sim1000_avionics::scales::{Scale, scales};

use crate::requirements::rows;

/// The table, and which of its lines a sentence has used.
struct Book(Vec<Marks<'static, Scale>>, RefCell<Vec<bool>>);

impl Book {
    fn open() -> Self {
        let all: Vec<_> = scales().unwrap().map(Result::unwrap).collect();
        let used = RefCell::new(vec![false; all.len()]);
        Self(all, used)
    }

    /// The marks of this kind, with the widest distance first.
    fn all(&self, row: &str, scale: Scale, mark: Mark) -> Vec<Marks<'static, Scale>> {
        let mut out = Vec::new();
        for (at, marks) in self.0.iter().enumerate() {
            if (marks.scale, marks.mark) == (scale, mark) && marks.rows.split(' ').any(|r| r == row)
            {
                self.1.borrow_mut()[at] = true;
                out.push(*marks);
            }
        }
        out
    }

    /// The only marks of this kind.
    fn one(&self, row: &str, scale: Scale, mark: Mark) -> Marks<'static, Scale> {
        let all = self.all(row, scale, mark);
        let [one] = all[..] else {
            panic!("{row}: {scale:?} {mark:?}: {all:?}");
        };
        one
    }
}

/// The values above zero that have such a mark, up to its end.
fn values(marks: &Marks<'_, Scale>) -> Vec<f32> {
    let to = marks.to.unwrap();
    assert_eq!(marks.from, Some(-to), "{marks:?}");
    (1..)
        .map(|n| marks.every * n as f32)
        .take_while(|value| *value <= to)
        .collect()
}

/// `10° and 20°`, `1 and 2`.
fn joined(values: &[f32], unit: &str) -> String {
    let each: Vec<_> = values
        .iter()
        .map(|value| format!("{value}{unit}"))
        .collect();
    let (last, before) = each.split_last().unwrap();
    format!("{} and {last}", before.join(", "))
}

/// What the requirements say if the table is right, each beside the one that has to say it.
fn sentences(book: &Book) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    let every = |row, scale, mark| book.one(row, scale, mark).every;
    for (row, scale, unit) in [
        ("PFD-013", Scale::Airspeed, "kt"),
        ("PFD-032", Scale::AltitudeFeet, "ft"),
        ("PFD-033", Scale::AltitudeMeters, "m"),
    ] {
        let [label, major, minor] =
            [Mark::Label, Mark::Major, Mark::Minor].map(|mark| every(row, scale, mark));
        assert_eq!(label, major);
        let ticks = "labels and major ticks every";
        out.push((
            row,
            format!("{ticks} {major} {unit}, minor ticks every {minor} {unit}."),
        ));
    }
    let view = book.one("PFD-014", Scale::Airspeed, Mark::View);
    let (from, seen) = (view.from.unwrap(), view.every);
    let text = format!("starts at {from} kt; {seen} kt of tape are visible");
    out.push(("PFD-014", text));
    for mark in [Mark::Label, Mark::Major, Mark::Minor] {
        assert_eq!(book.one("PFD-014", Scale::Airspeed, mark).from, view.from);
    }
    let feet = every("PFD-032", Scale::AltitudeFeet, Mark::View);
    out.push(("PFD-032", format!("in feet: {feet} ft visible")));
    let meters = every("PFD-033", Scale::AltitudeMeters, Mark::View);
    out.push(("PFD-033", format!("in meters: {meters} m visible")));

    let speed = |scale, mark| book.one("PFD-055", scale, mark);
    let [feet, meters] = [Scale::VerticalSpeedFeet, Scale::VerticalSpeedMeters];
    for scale in [feet, meters] {
        let [label, major] = [Mark::Label, Mark::Major].map(|mark| speed(scale, mark));
        assert_eq!(
            (label.every, label.from, label.to),
            (major.every, major.from, major.to)
        );
    }
    let long = "Each label has a long tick; in fpm it reads";
    let thousands: Vec<_> = values(&speed(feet, Mark::Label))
        .iter()
        .map(|v| v / 1000.0)
        .collect();
    out.push((
        "PFD-055",
        format!("{long} {} or {}", thousands[0], thousands[1]),
    ));
    let labels = |scale| joined(&values(&speed(scale, Mark::Label)), "");
    let minor = |scale| {
        assert_eq!(speed(scale, Mark::Minor).to, speed(scale, Mark::Label).to);
        speed(scale, Mark::Minor).every
    };
    let labels = format!(
        "labels at {} fpm, in the other unit at {} mps",
        labels(feet),
        labels(meters)
    );
    let ticks = format!(
        "minor ticks every {} fpm ({} mps)",
        minor(feet),
        minor(meters)
    );
    out.push(("PFD-055", format!("{labels}, {ticks}")));
    out.extend(angles(book));
    out
}

fn angles(book: &Book) -> Vec<(&'static str, String)> {
    let [label, major] = [Mark::Label, Mark::Major].map(|m| book.one("PFD-005", Scale::Pitch, m));
    assert_eq!(
        (label.every, label.from, label.to),
        (major.every, major.from, major.to)
    );
    assert_eq!(major.from, major.to.map(|to| -to));
    let (every, to) = (major.every, major.to.unwrap());
    let pitch = format!("Major pitch marks with figures at both ends every {every}°, up to {to}°.");
    let ends = |row| {
        let marks = book.one(row, Scale::Pitch, Mark::Minor);
        (marks.every, -marks.from.unwrap(), marks.to.unwrap())
    };
    let (every, below, above) = ends("PFD-006");
    let wide = format!("every {every}° from {below}° below the horizon to {above}° above it");
    let (every, below, above) = ends("PFD-007");
    let narrow = format!("every {every}° between {below}° below and {above}° above the horizon");

    let major = values(&book.one("PFD-009", Scale::Roll, Mark::Major));
    let minor = book.all("PFD-009", Scale::Roll, Mark::Minor);
    let mut minor: Vec<_> = minor.iter().flat_map(values).collect();
    minor.sort_by(f32::total_cmp);
    let (major, minor) = (joined(&major, "°"), joined(&minor, "°"));
    let roll = format!("major marks at {major}, minor marks at {minor}, both sides");

    let [label, long, short] = [Mark::Label, Mark::Major, Mark::Minor]
        .map(|mark| book.one("PFD-085", Scale::Compass, mark).every);
    let compass =
        format!("figures every {label}°, long ticks every {long}°, short ticks every {short}°");
    let tens = format!("The figures are in tens, {} for {label}°", label / 10.0);
    let turn = values(&book.one("PFD-101", Scale::Turn, Mark::Major));
    let turn = format!(
        "half standard ({}°) and standard rate ({}°)",
        turn[0], turn[1]
    );
    vec![
        ("PFD-005", pitch),
        ("PFD-006", wide),
        ("PFD-007", narrow),
        ("PFD-009", roll),
        ("PFD-085", compass),
        ("PFD-085", tens),
        ("PFD-101", turn),
    ]
}

#[test]
fn the_requirements_say_the_sentences_that_the_table_gives() {
    let book = Book::open();
    let table = rows();
    for (row, sentence) in sentences(&book) {
        let text = &table[&row_id("2", row).unwrap()].text;
        assert!(
            text.contains(&sentence),
            "{row}: no {sentence:?} in {text:?}"
        );
    }
    let used = book.1.borrow();
    let left: Vec<_> = book
        .0
        .iter()
        .zip(used.iter())
        .filter(|(_, used)| !**used)
        .collect();
    assert!(left.is_empty(), "{left:#?}");
}

/// What the requirements put at zero of a scale that has no mark there.
#[test]
fn a_scale_with_both_signs_has_something_else_at_zero() {
    let table = rows();
    let book = Book::open();
    let mut both: Vec<_> = book
        .0
        .iter()
        .filter(|marks| marks.from.is_some_and(|from| from < 0.0))
        .map(|marks| marks.scale)
        .collect();
    both.dedup();
    let instead = [
        (Scale::VerticalSpeedFeet, "PFD-055", "zero has no mark"),
        (Scale::VerticalSpeedMeters, "PFD-055", "zero has no mark"),
        (Scale::Pitch, "PFD-004", "white horizon line"),
        (Scale::Roll, "PFD-009", "white triangle at zero"),
        (Scale::Turn, "PFD-101", "left and right of the lubber line"),
    ];
    assert_eq!(both, instead.map(|(scale, _, _)| scale));
    for (_, row, words) in instead {
        let text = &table[&row_id("2", row).unwrap()].text;
        assert!(text.contains(words), "{row}: no {words:?} in {text:?}");
    }
}

#[test]
fn figures_below_zero_have_no_sign() {
    let table = rows();
    for (row, words) in [
        ("PFD-005", "Below the horizon the figures have no sign"),
        ("PFD-055", "below zero too without a sign"),
    ] {
        let text = &table[&row_id("2", row).unwrap()].text;
        assert!(text.contains(words), "{row}: no {words:?} in {text:?}");
    }
}
