// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the state of the satellite receivers.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-1-8, which has as many pixels as the screen has units. How
//! what is not known looks, and how many satellites there is no room for, no source shows: assumed.

use sim_glass::{Align, Canvas, FaceId, LayerId, Point, Rect, Text, pt};
use sim1000_avionics::gps_page::GpsPage;
use sim1000_avionics::integrity::augmentation::Service;

use super::named_box::{self, GROUND};
use super::utility;
use crate::colours::{BLACK, CYAN, GREEN, LABEL, WHITE};
use crate::{clock, direction, place};

mod prediction;
mod signals;
mod sky;

/// The page.
pub(super) const FIELD: Rect = utility::FIELD;

const FOUND: Rect = Rect::new(458.0, 80.0, 257.0, 333.0);
const STATUS: Rect = Rect::new(740.0, 80.0, 257.0, 154.0);
/// Where the services stand, or the prediction.
const SERVICES: Rect = Rect::new(740.0, 259.0, 257.0, 154.0);
/// From the left edge of a box to its name, to where a label begins, and to where a value ends.
const NAME_IN: f32 = 22.0;
const LABEL_IN: f32 = 8.0;
const VALUE_IN: f32 = 250.0;
/// The first line of a box, and from one to the next.
const FIRST: f32 = 104.0;
const PITCH: f32 = 30.0;
/// Between what a place is worth and what was found: the line, and what stands behind it.
const RULE: f32 = 230.0;
const PLACE: [f32; 2] = [254.0, 277.0];
const TIME: f32 = 303.5;
/// The lines of the state.
const SOLUTION: f32 = 163.5;
const CORRECTIONS: f32 = 193.5;
/// The first service, the middle of its check box, and where its name begins.
const FIRST_SERVICE: f32 = 293.5;
const CHECK_X: f32 = 773.0;
const SERVICE_X: f32 = 794.0;
/// How wide and high a check box is, and the ground of the cursor.
const CHECK: f32 = 14.0;
const LIT: f32 = 20.0;

const WORD: Text = Text::new(FaceId::Regular, 11.0, LABEL).left();
const VALUE: Text = Text::new(FaceId::Regular, 13.5, WHITE);
const UNIT: Text = VALUE.sized(10.0);
const FEET_PER_NM: f64 = 6_076.115_5;

/// Draws the page.
pub(super) fn draw(canvas: &mut Canvas<'_>, page: &GpsPage) {
    canvas.layer(LayerId::Annunciation);
    canvas.fill(FIELD, GROUND);
    sky::draw(canvas, page);
    found(canvas, page);
    status(canvas, page);
    match &page.prediction {
        Some(of) => prediction::draw(canvas, page, of),
        None => services(canvas, page),
    }
    signals::draw(canvas, page);
}

/// A label, and a value with its unit behind it, on the line at `y` of a box.
fn line(canvas: &mut Canvas<'_>, whole: Rect, y: f32, label: &str, (value, unit): (&str, &str)) {
    canvas.text(pt(whole.x + LABEL_IN, y), WORD, label);
    let runs = [(VALUE, value), (UNIT, unit)];
    canvas.runs(pt(whole.x + VALUE_IN, y), Align::Right, &runs);
}

fn found(canvas: &mut Canvas<'_>, page: &GpsPage) {
    let of = &page.found;
    named_box::draw(canvas, "Satellite Status", FOUND.x + NAME_IN, FOUND);
    let or = |value: Option<String>, lines: &str| value.unwrap_or_else(|| lines.to_owned());
    let miles = of
        .accuracy_ft
        .map(|feet| format!("{:.2}", feet / FEET_PER_NM));
    let whole = |feet: Option<f64>| or(feet.map(|feet| format!("{feet:.0}")), "____");
    let dilution = of.dilution.map(|dilution| format!("{dilution:.1}"));
    let worth = [
        ("EPU", or(miles, "_.__"), "NM"),
        ("HDOP", or(dilution, "_._"), ""),
        ("HFOM", whole(of.accuracy_ft), "FT"),
        ("VFOM", whole(of.height_accuracy_ft), "FT"),
    ];
    for (number, (label, value, unit)) in worth.iter().enumerate() {
        let y = FIRST + PITCH * number as f32;
        line(canvas, FOUND, y, label, (value, unit));
    }
    let [left, right] = [FOUND.x + LABEL_IN, FOUND.x + VALUE_IN];
    canvas.line(pt(left, RULE), pt(right, RULE), 1.0, WHITE);
    canvas.text(pt(left, PLACE[0]), WORD, "Position");
    let format = page.units.position;
    let begins = right - place::width(canvas, VALUE, format);
    let ends = PLACE.map(|y| pt(begins, y));
    place::draw(canvas, ends, VALUE, (of.at, format));
    let written = of.time.map(|time| clock::written(time, page.format));
    let (time, half) = written.unwrap_or_else(|| ("__:__:__".to_owned(), ""));
    let of_day = format!("{half}{}", clock::name(page.format));
    let height = of.height_ft.map(|feet| format!("{feet:.0}"));
    let speed = of.ground_kt.map(|speed| format!("{speed:.1}"));
    let is = [
        ("Time", time, of_day.as_str()),
        ("ALT GSL", or(height, "_____"), "FT"),
        ("Ground Speed", or(speed, "___._"), "KT"),
        (
            "Track",
            direction::figures(of.track),
            direction::letter(page.units.north),
        ),
    ];
    for (number, (label, value, unit)) in is.iter().enumerate() {
        let y = TIME + PITCH * number as f32;
        line(canvas, FOUND, y, label, (value, unit));
    }
}

fn status(canvas: &mut Canvas<'_>, page: &GpsPage) {
    named_box::draw(canvas, "GPS Status", STATUS.x + NAME_IN, STATUS);
    let active = format!("GPS{}", page.active);
    line(canvas, STATUS, FIRST, "Active GPS", (&active, ""));
    let solution = page.solution.name();
    line(canvas, STATUS, SOLUTION, "GPS Solution", (solution, ""));
    line(
        canvas,
        STATUS,
        CORRECTIONS,
        "SBAS",
        (page.status.name(), ""),
    );
}

fn services(canvas: &mut Canvas<'_>, page: &GpsPage) {
    named_box::draw(canvas, "SBAS Selection", SERVICES.x + NAME_IN, SERVICES);
    for (number, service) in Service::ALL.into_iter().enumerate() {
        let y = FIRST_SERVICE + PITCH * number as f32;
        check_box(canvas, pt(CHECK_X, y), page.services.has(service));
        let is_lit = page.cursor == Some(service) && !page.is_dark;
        let (at, style, name) = (pt(SERVICE_X, y), VALUE.left(), service.name());
        if is_lit {
            let wide = canvas.width(style, name);
            let ground = Rect::new(at.x - 2.0, y - LIT / 2.0, wide + 4.0, LIT);
            canvas.fill(ground, CYAN);
        }
        let colour = if is_lit { BLACK } else { CYAN };
        canvas.text(at, style.coloured(colour), name);
    }
}

fn check_box(canvas: &mut Canvas<'_>, middle: Point, is_checked: bool) {
    let half = CHECK / 2.0;
    let whole = Rect::new(middle.x - half, middle.y - half, CHECK, CHECK);
    canvas.frame(whole, 1.0, WHITE);
    if is_checked {
        let foot = pt(middle.x - 1.0, middle.y + 5.0);
        canvas.line(pt(middle.x - 5.0, middle.y), foot, 2.5, GREEN);
        canvas.line(foot, pt(middle.x + 7.0, middle.y - 6.0), 2.5, GREEN);
    }
}

#[cfg(test)]
mod tests;
