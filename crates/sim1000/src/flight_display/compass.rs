// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The compass: the card that turns with the heading, the heading in figures, the track and the turn.
//!
//! Places and sizes are derived: those of the track are measured in 02177-03b#fig-2-18, and those of the box of the
//! selected heading in #fig-5-83. What is assumed says so.
//!
//! Not here yet: headings from true north.

mod band;
mod bearings;
mod course;
mod dme;
mod form;
mod integrity;
mod on_map;

pub(crate) use self::course::across;

use avionics_base::readings::{Bearing, DegreesPerSecond, Reading};
use glass_instruments::whole_degrees;
use sim_glass::{Align, Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::bearings::Stations;
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::integrity::Integrity;
use sim1000_avionics::map::Room;
use sim1000_avionics::navigation_source::Course;
use sim1000_avionics::setup::North;

use self::form::{CENTRE, Form};
use super::Scales;
use crate::FaceError;
use crate::colours::{CARD, CYAN, LOST, MAGENTA, POINTER, SIGN, WHITE};
use crate::map;
use crate::{direction, placed};

/// Half the length and half the width of the diamond of the track.
const DIAMOND: [f32; 2] = [10.7, 4.8];

/// The box of the selected heading.
const SELECTED: Rect = Rect::new(275.5, 424.0, 92.0, 26.5);
const HDG: Text = Text::new(FaceId::Regular, 12.0, WHITE).left();
const DEGREES: Text = Text::new(FaceId::Regular, 15.5, CYAN).right();
/// The letter of true north in the boxes of heading and course: 02177-03b#fig-2-19.
const TRUE: f32 = 10.5;

/// What is crossed out when it cannot be drawn: the box of the heading.
pub(super) fn field(display: &FlightDisplay) -> Rect {
    Shown::of(display).form.field()
}

/// What the compass shows.
pub(super) struct Shown {
    form: Form,
    heading: Reading<Bearing>,
    /// Whole degrees, as the crew has selected it.
    selected: Option<u16>,
    north: North,
    track: Placed<Reading<Bearing>>,
    course: Placed<Course>,
    stations: Stations,
    turn: Reading<DegreesPerSecond>,
    integrity: Integrity,
    /// Whether the way ahead goes by a place that is only reckoned.
    is_reckoned: bool,
    /// Whether the boxes of heading and course and the band are there. They go at an unusual attitude, and
    /// the bug and the pointer stay.
    has_boxes: bool,
}

impl Shown {
    pub(super) const fn of(display: &FlightDisplay) -> Self {
        let room = match &display.over_ground.map {
            Some(map) => Some(map.room),
            None => None,
        };
        let form = match room {
            Some(Room::Compass) => Form::WITH_MAP,
            _ => Form::WHOLE,
        };
        Self {
            form,
            heading: display.heading,
            selected: display.selected_heading,
            north: display.units.north,
            track: display.over_ground.track,
            course: display.course,
            stations: display.stations,
            turn: display.attitude.turn,
            integrity: display.navigation.integrity,
            is_reckoned: display.navigation.ahead.is_reckoned(),
            has_boxes: !display.is_unusual,
        }
    }
}

/// Draws the compass, or what is left of it without a heading.
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    scales: &Scales,
    shown: &Shown,
) -> Result<(), FaceError> {
    let form = &shown.form;
    let heading = shown.heading.valid().map(|heading| heading.0 as f32);
    canvas.layer(LayerId::Tapes);
    if form.has_map {
        still(canvas, scales, form, heading)?;
        if let Some(heading) = heading {
            card(canvas, scales, shown, heading)?;
            on_map::pointer(canvas, &shown.course, form, heading);
            turning(canvas, shown, heading);
        }
        // It hides the foot of this card, with all that turns on it.
        boxes(canvas, shown);
        on_map::named(canvas, &shown.course);
    } else {
        boxes(canvas, shown);
        canvas.disc(form.centre, form.radius, CARD);
        still(canvas, scales, form, heading)?;
        course::named(canvas, &shown.course);
    }
    bearings::windows(canvas, &shown.stations.pointers);
    dme::draw(canvas, shown.stations.dme, &shown.form);
    integrity::draw(canvas, shown.integrity);
    if shown.is_reckoned {
        course::reckoned(canvas);
    }
    if !form.has_map {
        if let Some(heading) = heading {
            card(canvas, scales, shown, heading)?;
            course::pointer(canvas, &shown.course, heading);
        }
        aircraft(canvas);
    }
    canvas.layer(LayerId::Guidance);
    if let Some(heading) = heading.filter(|_| !form.has_map) {
        turning(canvas, shown, heading);
    }
    figures(canvas, form, heading, shown.north);
    Ok(())
}

/// The band at the foot and the boxes of heading and course.
fn boxes(canvas: &mut Canvas<'_>, shown: &Shown) {
    if shown.has_boxes {
        band::draw(canvas);
        selected(canvas, shown.selected, shown.north);
        course::boxed(canvas, &shown.course, shown.north);
    }
}

/// The marks that stand still, and the ticks of the card.
fn still(
    canvas: &mut Canvas<'_>,
    scales: &Scales,
    form: &Form,
    heading: Option<f32>,
) -> Result<(), FaceError> {
    form.fixed(canvas);
    form.turn.draw(canvas, scales)?;
    // Assumed: without a heading the ticks stand as they do at north and have no letters. Nothing then
    // says a direction.
    form.rose
        .draw_ticks(canvas, scales, heading.unwrap_or_default())?;
    Ok(())
}

/// The letters of the card, and the ways to the stations.
fn card(
    canvas: &mut Canvas<'_>,
    scales: &Scales,
    shown: &Shown,
    heading: f32,
) -> Result<(), FaceError> {
    shown.form.rose.draw_letters(canvas, scales, heading)?;
    bearings::pointers(canvas, &shown.stations.pointers, &shown.form, heading);
    Ok(())
}

/// What goes round at the rim of the card.
fn turning(canvas: &mut Canvas<'_>, shown: &Shown, heading: f32) {
    let form = &shown.form;
    let (track, colour) = placed::coloured(shown.track, MAGENTA);
    if let Some(track) = track.valid() {
        diamond(canvas, form, track.0 as f32 - heading, colour);
    }
    // Assumed: without a rate there is no arc, as in straight flight. The scale has nothing else for it.
    if let Some(turn) = shown.turn.valid() {
        form.trend.draw(canvas, turn.0 as f32);
    }
    if let Some(selected) = shown.selected {
        bug(canvas, form, f32::from(selected) - heading);
    }
}

/// The heading in its box with the lubber line below, or the box crossed out.
fn figures(canvas: &mut Canvas<'_>, form: &Form, heading: Option<f32>, north: North) {
    let Some(heading) = heading else {
        frame(canvas, form.heading);
        LOST.field(canvas, form.field());
        LOST.cross(canvas, form.field());
        return;
    };
    lubber_line(canvas, form);
    frame(canvas, form.heading);
    if let Some(degrees) = whole_degrees(heading) {
        let style = Text::new(FaceId::Regular, 22.0, WHITE);
        let figures = direction::figures(Some(degrees));
        let runs = [
            (style, figures.as_str()),
            (style.sized(TRUE), direction::letter(north)),
        ];
        canvas.runs(form.heading.centre(), Align::Centre, &runs);
    }
}

/// The box of the heading, empty.
fn frame(canvas: &mut Canvas<'_>, its: Rect) {
    canvas.fill(its, POINTER);
    let corners = [
        pt(its.x, its.y),
        pt(its.right(), its.y),
        pt(its.right(), its.bottom()),
        pt(its.x, its.bottom()),
    ];
    canvas.outline(&corners, 1.0, WHITE);
}

/// The track, `angle` degrees to the right of the heading.
fn diamond(canvas: &mut Canvas<'_>, form: &Form, angle: f32, colour: Rgba8) {
    let [long, wide] = DIAMOND;
    let rim = -form.radius;
    canvas.placed(form.centre, angle.to_radians(), |canvas| {
        let corners = [
            pt(0.0, rim - long),
            pt(wide, rim),
            pt(0.0, rim + long),
            pt(-wide, rim),
        ];
        canvas.polygon(&corners, colour);
    });
}

/// The bug of the selected heading, `angle` degrees to the right of the heading. Its notch takes the tip of
/// the lubber line.
fn bug(canvas: &mut Canvas<'_>, form: &Form, angle: f32) {
    let [outer, inner, tip] = form.bug;
    let [half, notch] = form.bug_half;
    canvas.placed(form.centre, angle.to_radians(), |canvas| {
        for side in [-1.0, 1.0] {
            let corners = [
                pt(0.0, -tip),
                pt(side * notch, -outer),
                pt(side * half, -outer),
                pt(side * half, -inner),
                pt(0.0, -inner),
            ];
            canvas.polygon(&corners, CYAN);
        }
    });
}

/// The box with the selected heading, which is there also without a heading.
fn selected(canvas: &mut Canvas<'_>, degrees: Option<u16>, north: North) {
    canvas.rounded(SELECTED, 5.0, Some(SIGN), None);
    let y = SELECTED.centre().y;
    canvas.text(pt(SELECTED.x + 2.0, y), HDG, "HDG");
    let right = pt(SELECTED.right() - 2.0, y - 1.0);
    let figures = direction::figures(degrees);
    let runs = [
        (DEGREES, figures.as_str()),
        (DEGREES.sized(TRUE), direction::letter(north)),
    ];
    canvas.runs(right, Align::Right, &runs);
}

/// The triangle under the box of the heading, whose tip stands at it.
fn lubber_line(canvas: &mut Canvas<'_>, form: &Form) {
    let (half, tip) = form.lubber;
    let (x, foot) = (form.centre.x, form.heading.bottom());
    let corners = [pt(x - half, foot), pt(x + half, foot), pt(x, tip)];
    canvas.polygon(&corners, WHITE);
}

/// The symbol of the aircraft in the middle, which stands still.
fn aircraft(canvas: &mut Canvas<'_>) {
    for part in map::aircraft(CENTRE, 0.0, 1.0) {
        canvas.polygon(&part, WHITE);
    }
}

#[cfg(test)]
mod tests;
