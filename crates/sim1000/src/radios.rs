// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The boxes with the frequencies in the upper corners: navigation at the left, talking at the right.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-4-1 and #fig-5-83, which have the original
//! size, to about half a unit.
//!
//! Not here yet: the name of the place that answers on the active frequency.

use sim_glass::{Align, Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::radios::{ComRadio, ComSign, Frequencies, NavRadio, Radios, Which};

use crate::bar::{self, FOOT, ROWS};
use crate::colours::{BAR_SPLIT, CYAN, GREEN, IDLE, LOST, WHITE};
use crate::screen::SCREEN;

/// What is crossed out when a whole box cannot be drawn.
pub(super) const NAV_FIELD: Rect = Rect::new(0.0, 0.0, 250.3, FOOT);
/// The same of the other one.
pub(super) const COM_FIELD: Rect = Rect::new(773.6, 0.0, SCREEN.w - 773.6, FOOT);

/// Letters of the figures, and the width of a figure and of the point between them.
const FIGURES: Text = Text::new(FaceId::Regular, 17.4, WHITE);
const CELL: f32 = 14.0;
const POINT: f32 = 4.8;
/// Letters of the signs and the names.
const SMALL: Text = Text::new(FaceId::Regular, 12.0, WHITE);
/// The height of the box round what the knob changes.
const TUNING: f32 = 25.2;
/// The letters of the identifier of a station, how far below the middle of the figures theirs is, so that
/// both stand on one line, and the room for them.
const STATION: Text = Text::new(FaceId::Regular, 14.5, WHITE);
const LOWER: f32 = 1.45;
const STATION_ROOM: (f32, f32) = (247.6, 48.0);

/// One of the two boxes.
struct Side {
    field: Rect,
    /// The letters of its name from the top, and their middle.
    name: [&'static str; 3],
    name_x: f32,
    /// The middle of the numbers of the radios, and the line beside them.
    number_x: f32,
    line_x: f32,
    /// What is crossed out of a radio that is lost: its left and right edge.
    lost: [f32; 2],
    /// The right end of the active frequency and of that on standby.
    active: f32,
    standby: f32,
    /// The middle of the arrow or of the sign in its place.
    sign: f32,
    /// The box round the frequency on standby: its left edge and its width.
    tuning: [f32; 2],
    /// Places behind the point.
    places: usize,
}

const NAV: Side = Side {
    field: NAV_FIELD,
    name: ["N", "A", "V"],
    name_x: 7.0,
    number_x: 19.0,
    line_x: 25.3,
    lost: [27.0, 249.0],
    active: 196.9,
    standby: 101.6,
    sign: 113.9,
    tuning: [28.2, 74.4],
    places: 2,
};
const COM: Side = Side {
    field: COM_FIELD,
    name: ["C", "O", "M"],
    name_x: 1017.0,
    number_x: 1004.0,
    line_x: 998.3,
    lost: [775.0, 997.0],
    active: 880.9,
    standby: 992.9,
    sign: 892.9,
    tuning: [904.9, 88.8],
    places: 3,
};

/// Draws the radios for navigation.
pub(super) fn navigation(canvas: &mut Canvas<'_>, radios: &Radios<NavRadio>) {
    NAV.ground(canvas);
    for (which, radio) in radios.each() {
        let sign = radio.heard.then_some("ID");
        if let Some(colour) = NAV.radio(canvas, radios, (which, radio.frequencies), sign) {
            let (right, room) = STATION_ROOM;
            let style = STATION.coloured(colour).right();
            let at = pt(right, row(which) + LOWER);
            canvas.text_within(at, style, room, &radio.station);
        }
    }
}

/// Draws the radios for talking.
pub(super) fn talking(canvas: &mut Canvas<'_>, radios: &Radios<ComRadio>) {
    COM.ground(canvas);
    for (which, radio) in radios.each() {
        let sign = radio.sign.map(|sign| match sign {
            ComSign::SquelchOff => "SQ",
            ComSign::Receiving => "RX",
            ComSign::Transmitting => "TX",
        });
        COM.radio(canvas, radios, (which, radio.frequencies), sign);
    }
}

const fn row(which: Which) -> f32 {
    let [first, second] = ROWS;
    match which {
        Which::First => first,
        Which::Second => second,
    }
}

impl Side {
    /// The empty box with its names.
    fn ground(&self, canvas: &mut Canvas<'_>) {
        canvas.layer(LayerId::Annunciation);
        bar::ground(canvas, [self.field.x, self.field.right()], SCREEN);
        let (top, foot) = (pt(self.line_x, 2.0), pt(self.line_x, FOOT - 2.0));
        canvas.line(top, foot, 1.0, BAR_SPLIT);
        for (letter, y) in self.name.iter().zip([15.0, 29.8, 45.0]) {
            canvas.text(pt(self.name_x, y), SMALL, letter);
        }
        for (number, y) in ["1", "2"].iter().zip(ROWS) {
            canvas.text(pt(self.number_x, y + 1.0), SMALL.sized(10.8), number);
        }
    }

    /// One radio, and the colour of what is active in it. A radio that has neither frequency is crossed
    /// out as a whole; when only one field is unknown or out of range, only that field is crossed out.
    fn radio<R>(
        &self,
        canvas: &mut Canvas<'_>,
        radios: &Radios<R>,
        (which, frequencies): (Which, Option<Frequencies>),
        sign: Option<&str>,
    ) -> Option<Rgba8> {
        let y = row(which);
        let active = frequencies.and_then(|one| one.active.filter(|&khz| has_room(khz)));
        let standby = frequencies.and_then(|one| one.standby.filter(|&khz| has_room(khz)));
        if active.is_none() && standby.is_none() {
            let [left, right] = self.lost;
            let field = Rect::new(left, y - 12.8, right - left, 24.0);
            LOST.field(canvas, field);
            LOST.cross(canvas, field);
            return None;
        }
        let selected = radios.selected == Some(which);
        let colour = if selected { GREEN } else { WHITE };
        match active {
            Some(khz) => self.frequency(canvas, [self.active, y], khz, colour),
            None => {
                let field = Rect::new(self.active - self.tuning[1], y - 12.8, self.tuning[1], 24.0);
                LOST.field(canvas, field);
                LOST.cross(canvas, field);
            }
        }
        let tuned = radios.tuned == which;
        let volume = radios.volume.filter(|_| tuned);
        if let Some(volume) = volume {
            self.volume(canvas, y, volume);
        } else if let Some(khz) = standby {
            let colour = if tuned { WHITE } else { IDLE };
            self.frequency(canvas, [self.standby, y], khz, colour);
        } else {
            let field = Rect::new(self.tuning[0], y - 12.8, self.tuning[1], 24.0);
            LOST.field(canvas, field);
            LOST.cross(canvas, field);
        }
        let changes = tuned && volume.is_none() && standby.is_some();
        if changes {
            let [left, width] = self.tuning;
            let field = Rect::new(left, y - TUNING / 2.0, width, TUNING);
            canvas.frame(field, 1.0, CYAN);
        }
        match sign {
            Some(sign) => canvas.text(pt(self.sign, y + 2.0), SMALL, sign),
            None if changes && active.is_some() => exchange(canvas, [self.sign, y + 0.8]),
            None => {}
        }
        active.map(|_| colour)
    }

    /// A frequency in megahertz, whose last figure ends at `right`.
    fn frequency(&self, canvas: &mut Canvas<'_>, [right, y]: [f32; 2], khz: u32, colour: Rgba8) {
        let style = FIGURES.coloured(colour);
        let cells = style.in_cells(CELL).right();
        let mut behind = format!("{:03}", khz % 1_000);
        behind.truncate(self.places);
        let point = right - CELL * self.places as f32;
        canvas.text(pt(point - POINT, y), cells, &(khz / 1_000).to_string());
        canvas.text(pt(point - POINT / 2.0, y), style, ".");
        canvas.text(pt(right, y), cells, &behind);
    }

    /// The volume in the place of the frequency on standby.
    fn volume(&self, canvas: &mut Canvas<'_>, y: f32, volume: u8) {
        let percent = format!("{volume}%");
        let figure = (SMALL.sized(14.2).coloured(CYAN), percent.as_str());
        let y = y + 2.0;
        let [left, width] = self.tuning;
        if self.name_x < self.standby {
            let at = pt(left + 1.5, y);
            canvas.runs(at, Align::Left, &[(SMALL, "VOL "), figure]);
        } else {
            let at = pt(left + width, y);
            canvas.runs(at, Align::Right, &[figure, (SMALL, " VOL")]);
        }
    }
}

/// Whether there is room for a frequency: three places before the point.
fn has_room(khz: u32) -> bool {
    (100_000..1_000_000).contains(&khz)
}

/// The arrow with two heads between the frequencies that the transfer key exchanges.
fn exchange(canvas: &mut Canvas<'_>, [x, y]: [f32; 2]) {
    let half = 8.6;
    canvas.line(pt(x - half, y), pt(x + half, y), 1.8, CYAN);
    for side in [-1.0, 1.0] {
        let tip = x + side * half;
        let back = tip - side * 4.6;
        let head = [pt(back, y - 4.6), pt(tip, y), pt(back, y + 4.6)];
        canvas.path(&head, 1.8, CYAN);
    }
}

#[cfg(test)]
mod tests;
