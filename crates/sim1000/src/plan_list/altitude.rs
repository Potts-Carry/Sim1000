// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The altitude at the right of a point in the list of a flight plan.
//!
//! What it looks like is that of 02177-03b#tab-5-11 and #fig-5-55. Places are measured there, scaled as the page is, to
//! about half a unit. That the line above an altitude is as far away as the one below it is assumed.

use avionics_base::navdata::AltitudeLimit;
use sim_glass::{Align, Canvas, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::altitude_entry::{AltitudeEntry, CountedFrom, CrossingAltitude};
use sim1000_avionics::vertical_navigation::PointAltitude;

use crate::colours::{BLACK, CYAN, PENCIL, PENCIL_RING, WHITE};
use crate::entry::{self, LIT};

/// What stands for an altitude that is not there.
pub(crate) const ROOM: &str = "_____";

/// A line above or below the letters: how far from their middle, how thick it is, and how far it goes beyond their end.
const LIMIT: [f32; 3] = [12.3, 1.5, 1.7];
/// The two lines through an altitude that cannot be flown: how far their ends are from the middle, and how wide they are.
const BARRED: [f32; 2] = [9.9, 1.0];
/// The pencil: its tip and its other end from the right end of the letters at their middle, and how wide it is.
const PENCIL_FROM: [f32; 2] = [5.0, 12.4];
const PENCIL_TO: [f32; 2] = [22.6, -5.0];
const PENCIL_WIDTH: f32 = 4.6;
/// Its parts from the tip: each as far as this share of its length, how wide by the whole, and its colour. The dark
/// one is the ring before its other end.
const PARTS: [(f32, f32, Rgba8); 4] = [
    (0.16, 0.5, WHITE),
    (0.80, 1.0, PENCIL),
    (0.86, 1.0, PENCIL_RING),
    (1.0, 1.0, PENCIL),
];

/// The figures of an altitude with the letters before them, and its unit.
pub(crate) fn written(altitude: CrossingAltitude) -> (String, &'static str) {
    match altitude {
        // Nought added takes the sign from a nought that was a little below the sea.
        CrossingAltitude::Feet(ft) => (format!("{:.0}", ft.round() + 0.0), "FT"),
        CrossingAltitude::Level(level) => (format!("FL{level:03}"), ""),
    }
}

/// Draws it with its right end at `end`, in letters for the figures and for the unit. Under the cursor it is dark on
/// its colour, as a name is.
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    end: Point,
    letters: [Text; 2],
    altitude: PointAltitude,
    is_lit: bool,
) {
    let feet = |ft: f64| written(CrossingAltitude::Feet(ft));
    let ((figures, unit), colour) = match altitude {
        PointAltitude::Blank => return,
        PointAltitude::Room { is_open } => {
            ((ROOM.to_owned(), "FT"), if is_open { CYAN } else { WHITE })
        }
        PointAltitude::Counts { altitude, .. } => (written(altitude), CYAN),
        PointAltitude::Published(limit) => (feet(lowest(limit)), WHITE),
        PointAltitude::Expected(ft) => (feet((ft / 10.0).round() * 10.0), WHITE),
    };
    let [figure, small] = letters;
    let wide = canvas.width(figure, &figures) + canvas.width(small, unit);
    if is_lit {
        let ground = Rect::new(end.x - wide - 2.0, end.y - LIT / 2.0, wide + 4.0, LIT);
        canvas.fill(ground, colour);
    }
    let ink = if is_lit { BLACK } else { colour };
    canvas.runs(
        end,
        Align::Right,
        &[
            (figure.coloured(ink), &figures),
            (small.coloured(ink), unit),
        ],
    );
    match altitude {
        PointAltitude::Published(limit) => {
            let (above, below) = match limit {
                AltitudeLimit::At(_) => (true, true),
                // Of two altitudes the lower one is told.
                AltitudeLimit::AtOrAbove(_) | AltitudeLimit::Between(..) => (false, true),
                AltitudeLimit::AtOrBelow(_) => (true, false),
            };
            let [away, thick, beyond] = LIMIT;
            for (is_there, y) in [(above, end.y - away), (below, end.y + away)] {
                if is_there {
                    let line = Rect::new(end.x - wide, y - thick / 2.0, wide + beyond, thick);
                    canvas.fill(line, WHITE);
                }
            }
        }
        PointAltitude::Counts {
            is_own, is_barred, ..
        } => {
            if is_barred {
                barred(canvas, end, wide);
            }
            if is_own {
                pencil(canvas, end);
            }
        }
        _ => {}
    }
}

/// Draws what is being entered in its place. The figure, the letters or the word at the cursor are dark on cyan,
/// unless the cursor `is_dark`. How that looks is assumed, as no figure shows it.
pub(crate) fn entered(
    canvas: &mut Canvas<'_>,
    end: Point,
    letters: [Text; 2],
    entry: &AltitudeEntry,
    is_dark: bool,
) {
    let [figure, _] = letters;
    match entry {
        AltitudeEntry::Feet(figures) => {
            let left = word(canvas, end, letters, "FT", false);
            entry::draw_number(
                canvas,
                [left, end.y],
                (figure, LIT),
                (figures, is_dark),
                None,
            );
        }
        AltitudeEntry::Level {
            figures,
            is_on_letters,
        } => {
            let is_elsewhere = is_dark || *is_on_letters;
            let number = (figures, is_elsewhere);
            let left = entry::draw_number(canvas, [end.x, end.y], (figure, LIT), number, None);
            let is_lit = *is_on_letters && !is_dark;
            word(canvas, pt(left, end.y), [figure; 2], "FL", is_lit);
        }
        AltitudeEntry::From(ft, from) => {
            let left = word(canvas, end, letters, name(*from), !is_dark);
            word(canvas, pt(left, end.y), [figure; 2], &ft.to_string(), false);
        }
    }
}

/// How wide what is being entered is in these letters.
pub(crate) fn wide(
    canvas: &mut Canvas<'_>,
    [figure, unit]: [Text; 2],
    entry: &AltitudeEntry,
) -> f32 {
    let (letters, word) = match entry {
        AltitudeEntry::Feet(figures) => (entry::letters(figures, true), (unit, "FT")),
        AltitudeEntry::Level { figures, .. } => (entry::letters(figures, true), (figure, "FL")),
        AltitudeEntry::From(ft, from) => {
            let figures = ft.to_string();
            let letters = figures.chars().map(|letter| (letter, false));
            (letters.collect(), (unit, name(*from)))
        }
    };
    entry::wide(canvas, figure, &letters) + canvas.width(word.0, word.1)
}

/// The word for what the feet are counted from.
const fn name(from: CountedFrom) -> &'static str {
    match from {
        CountedFrom::Sea => "MSL",
        CountedFrom::Field => "AGL",
    }
}

/// Writes a word that ends at `end`, dark on cyan if it is lit, and hands back where it begins.
fn word(
    canvas: &mut Canvas<'_>,
    end: Point,
    [figure, style]: [Text; 2],
    word: &str,
    is_lit: bool,
) -> f32 {
    let left = end.x - canvas.width(style, word);
    if is_lit {
        canvas.fill(Rect::new(left, end.y - LIT / 2.0, end.x - left, LIT), CYAN);
    }
    let ink = if is_lit { BLACK } else { CYAN };
    entry::beside(canvas, pt(left, end.y), [figure, style.coloured(ink)], word);
    left
}

/// The altitude of a limit that is told: feet.
const fn lowest(limit: AltitudeLimit) -> f64 {
    match limit {
        AltitudeLimit::At(ft)
        | AltitudeLimit::AtOrAbove(ft)
        | AltitudeLimit::AtOrBelow(ft)
        | AltitudeLimit::Between(ft, _) => ft,
    }
}

/// Draws two lines from corner to corner of letters that are so wide.
pub(crate) fn barred(canvas: &mut Canvas<'_>, end: Point, wide: f32) {
    let [away, width] = BARRED;
    let left = end.x - wide;
    for up in [away, -away] {
        canvas.line(
            pt(left, end.y - up),
            pt(end.x + LIMIT[2], end.y + up),
            width,
            CYAN,
        );
    }
}

/// Draws the pencil that says that the crew has given the altitude.
fn pencil(canvas: &mut Canvas<'_>, end: Point) {
    let [from, to] = [PENCIL_FROM, PENCIL_TO];
    let at = |share: f32| {
        pt(
            end.x + from[0] + (to[0] - from[0]) * share,
            end.y + from[1] + (to[1] - from[1]) * share,
        )
    };
    let mut behind = 0.0;
    for (share, width, colour) in PARTS {
        canvas.line(at(behind), at(share), PENCIL_WIDTH * width, colour);
        behind = share;
    }
}
