// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What stands on the page of an airport below its name.

use avionics_base::navdata::{FuelKind, RunwayLights};
use sim_glass::{Align, Canvas, Rect, Rgba8, Text, pt};
use sim1000_avionics::waypoint::Waypoint;
use sim1000_avionics::waypoint_page::{
    Cursor, Facts, Kind, LINES, ShownFrequency, ShownRunway, WaypointPage,
};

use super::{BEHIND_X, FREQUENCY, RIGHT_END, TEXT_X, UNIT, VALUE, boxed, framed, lies};
use crate::colours::{BLACK, CYAN, WHITE};
use crate::scroll_bar::{self, Bar};

pub(super) const FIRST_FOOT: f32 = 295.6;
const ZONE_Y: f32 = 274.2;
/// The middle of the kinds of fuel and the line of each. A third one has the line of the time zone, which is
/// assumed.
const FUEL_X: f32 = 966.5;
const FUEL_Y: [f32; 3] = [221.0, 240.0, 259.0];
/// The lines of the box of the runway, and where they begin.
const RUNWAY_Y: [f32; 4] = [338.6, 369.3, 398.4, 430.6];
const RUNWAY_X: f32 = 766.0;
const INSET_X: f32 = 773.5;
/// The arrows beside the designation: the left edge of each one, and how wide and how high it is.
const BEFORE_X: f32 = 753.5;
const ARROW: [f32; 2] = [6.0, 11.0];
/// The lines of the frequencies.
const FIRST: f32 = 498.9;
const PITCH: f32 = 29.76;
/// The frame of a frequency.
const FRAME_X: f32 = 922.8;
const FRAME: [f32; 2] = [81.5, 22.0];
/// The right end of what is said on its use, and the gap between two of these.
const USE_END: f32 = 915.5;
const GAP: f32 = 4.0;
/// The middle of the sign that there is more to say, and half its width. It keeps its place where nothing is said on
/// the use, as in 02177-03b#fig-4-7. More words push it to the left, which is assumed.
const NOTES_X: f32 = 882.5;
const NOTES: f32 = 9.2;
const BAR: Bar = Bar {
    x: 1011.0,
    ends: [486.0, 720.0],
    thumb: [5.0, 13.0],
};

pub(super) const GREEN: Rgba8 = Rgba8::rgb(98, 209, 53);
const GREY: Rgba8 = Rgba8::rgb(74, 80, 84);
/// The sign that there is more to say: its disc, and the letter on that.
const DISC: Rgba8 = Rgba8::rgb(210, 216, 224);
pub(super) const LETTER: Rgba8 = Rgba8::rgb(42, 74, 140);
/// The room of the name of a frequency without signs before it.
const NAME_ROOM: f32 = USE_END - TEXT_X;

pub(super) fn draw(canvas: &mut Canvas<'_>, page: &WaypointPage) {
    let shown = page.waypoint.as_ref();
    let lit = page.cursor.filter(|_| !page.is_dark);
    let facts = match &page.facts {
        Some(Facts::Airport(facts)) => Some(facts),
        _ => None,
    };
    lies(canvas, shown, [192.1, 221.2, 245.0]);
    if let Some(elevation) = shown.and_then(Waypoint::elevation_ft) {
        let feet = format!("{elevation:.0}");
        let runs = [(VALUE, feet.as_str()), (UNIT, "FT")];
        canvas.runs(pt(RIGHT_END, 192.1), Align::Right, &runs);
    }
    if let Some(facts) = facts {
        let kind = facts.kind.map_or("_______", |kind| match kind {
            Kind::Public => "Public",
            Kind::Military => "Military",
            Kind::Private => "Private",
            Kind::Heliport => "Heliport",
        });
        canvas.text(pt(BEHIND_X, 102.3), VALUE.left(), kind);
        fuel(canvas, facts.fuels, facts.has_fuel);
        let zone = page.offset.as_ref();
        let zone = zone.map_or("UTC___", |offset| offset.as_str());
        canvas.text(pt(TEXT_X, ZONE_Y), VALUE.left(), zone);
    }
    boxed(canvas, "Runways", [315.6, 450.6]);
    if let Some(runway) = facts.and_then(|facts| facts.runway.as_ref()) {
        draw_runway(canvas, runway, lit);
    }
    boxed(canvas, "Frequencies", [469.8, 732.0]);
    let Some(facts) = facts else {
        return;
    };
    let mut y = FIRST;
    for (line, frequency) in facts.frequencies.iter().flatten().enumerate() {
        let is_lit = lit == Some(Cursor::Frequency(facts.above.saturating_add(line)));
        draw_frequency(canvas, y, frequency, is_lit);
        y += PITCH;
    }
    scroll_bar::draw(canvas, &BAR, [facts.above, LINES, facts.all]);
}

/// The kinds of fuel. Of one that is sold without saying which there is the word alone, which is assumed, as is
/// what stands where there is none.
fn fuel(canvas: &mut Canvas<'_>, fuels: [Option<FuelKind>; 3], has_fuel: Option<bool>) {
    let [first, ..] = FUEL_Y;
    if fuels.iter().all(Option::is_none) {
        let word = match has_fuel {
            Some(true) => "FUEL",
            Some(false) => "NO FUEL",
            None => "_____",
        };
        canvas.text(pt(FUEL_X, first), VALUE, word);
    }
    for (y, kind) in FUEL_Y.into_iter().zip(fuels.iter().flatten()) {
        let word = match kind {
            FuelKind::Avgas => "AVGAS",
            FuelKind::Jet => "JET",
            FuelKind::Mogas => "MOGAS",
        };
        canvas.text(pt(FUEL_X, y), VALUE, word);
    }
}

fn draw_runway(canvas: &mut Canvas<'_>, runway: &ShownRunway, lit: Option<Cursor>) {
    let [name_y, size_y, surface_y, lights_y] = RUNWAY_Y;
    let [one, other] = runway.ends.each_ref().map(|end| end.as_str());
    let ends = [one, other].map(|end| end.trim_start_matches("RW"));
    let name = if ends.iter().any(|end| end.is_empty()) {
        ends.concat()
    } else {
        ends.join("-")
    };
    let wide = canvas.width(VALUE, &name);
    let is_lit = lit == Some(Cursor::Runway);
    if is_lit {
        canvas.fill(
            Rect::new(RUNWAY_X - 1.0, name_y - 12.0, wide + 2.0, 24.0),
            CYAN,
        );
    }
    let colour = if is_lit { BLACK } else { CYAN };
    canvas.text(pt(RUNWAY_X, name_y), VALUE.coloured(colour).left(), &name);
    let [far, high] = ARROW;
    let after = RUNWAY_X + wide + 3.0;
    let has_more = [
        runway.place > 0,
        runway.place.saturating_add(1) < runway.all,
    ];
    for (is_there, [back, tip]) in has_more
        .into_iter()
        .zip([[BEFORE_X + far, BEFORE_X], [after, after + far]])
    {
        let corners = [
            pt(back, name_y - high / 2.0),
            pt(back, name_y + high / 2.0),
            pt(tip, name_y),
        ];
        canvas.polygon(&corners, if is_there { GREEN } else { GREY });
    }
    let [long, across] = runway.size_ft.map(|feet| format!("{feet:.0}"));
    let size = [
        (VALUE, long.as_str()),
        (UNIT, "FT"),
        (VALUE, " x "),
        (VALUE, &across),
        (UNIT, "FT"),
    ];
    canvas.runs(pt(INSET_X, size_y), Align::Left, &size);
    let surface = format!("{} Surface", runway.surface.word());
    canvas.text(pt(INSET_X, surface_y), VALUE.left(), &surface);
    if let RunwayLights::Piloted(khz) = runway.lights {
        let is_lit = lit == Some(Cursor::Lights);
        framed(canvas, frame(lights_y), &megahertz(khz), is_lit);
    }
    let lights = match runway.lights {
        RunwayLights::Piloted(_) => "Lights",
        RunwayLights::None => "No Lights",
        RunwayLights::PartTime => "Part Time Lights",
        RunwayLights::FullTime => "Full Time Lights",
        RunwayLights::Unknown => "Unknown Lights",
    };
    canvas.text(pt(INSET_X, lights_y), VALUE.left(), lights);
}

const fn frame(y: f32) -> Rect {
    let [wide, high] = FRAME;
    Rect::new(FRAME_X, y - high / 2.0, wide, high)
}

/// A frequency in megahertz with all its figures.
pub(super) fn megahertz(khz: u32) -> String {
    format!("{}.{:03}", khz / 1_000, khz % 1_000)
}

fn draw_frequency(canvas: &mut Canvas<'_>, y: f32, frequency: &ShownFrequency, is_lit: bool) {
    let mut end = USE_END;
    let small: Text = UNIT;
    let part_time = frequency.is_part_time.then_some("PT");
    for word in [frequency.usable.mark(), part_time].into_iter().flatten() {
        canvas.text(pt(end, y), small.right(), word);
        end -= canvas.width(small, word) + GAP;
    }
    if frequency.has_notes {
        let x = NOTES_X.min(end - NOTES);
        let middle = pt(x, y);
        canvas.disc(middle, NOTES, DISC);
        canvas.text(middle, FREQUENCY.coloured(LETTER), "i");
        end = x - NOTES - GAP;
    }
    let colour = if frequency.has_notes { CYAN } else { WHITE };
    let name = frequency.service.as_str().to_uppercase();
    let room = NAME_ROOM - (USE_END - end);
    canvas.text_within(pt(TEXT_X, y), VALUE.coloured(colour).left(), room, &name);
    framed(canvas, frame(y), &megahertz(frequency.khz), is_lit);
}
