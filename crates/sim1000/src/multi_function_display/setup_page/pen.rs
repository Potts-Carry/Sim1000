// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What draws the boxes of the page, their lines and the cursor in them.

use sim_glass::{Align, Canvas, FaceId, Rect, Rgba8, Text, pt};
use sim1000_avionics::setup_page::{Cursor, Field};

use crate::colours::{BLACK, CYAN, GREEN, LABEL, WHITE};
use crate::multi_function_display::named_box;

/// The left edges of the three columns of boxes, and how wide a box is.
const COLUMNS: [f32; 3] = [166.9, 451.3, 736.7];
pub(super) const WIDE: f32 = 268.8;
/// From the left edge of a box to its name.
const NAME_IN: f32 = 21.0;
/// From there to where the label begins and to where the value ends: in a line of its own, and beside a switch.
const ALONE: [f32; 2] = [8.3, 261.2];
const BESIDE: [f32; 2] = [77.6, 261.2];
/// The same for two that share a line.
const HALVES: [[f32; 2]; 2] = [[8.3, 146.6], [156.3, 261.2]];
/// From there to where the word of a switch begins; from the word to the feet of its arrows; how long an arrow is
/// and half its height.
const SWITCH: f32 = 20.4;
const ARROW: [f32; 3] = [5.7, 6.4, 4.8];
/// An arrow to where a switch cannot be turned.
const DARK: Rgba8 = Rgba8::rgb(78, 78, 78);
/// From the upper edge of a box to its first line, and from one line to the next.
const FIRST: f32 = 23.4;
const PITCH: f32 = 29.9;
/// How high the ground of the cursor is.
const LIT: f32 = 20.0;

const WORD: Text = Text::new(FaceId::Regular, 11.5, LABEL).left();
const VALUE: Text = Text::new(FaceId::Regular, 13.5, WHITE);
const UNIT: Text = VALUE.sized(10.0);

/// A box: its column, its upper and its lower edge, and its name.
pub(super) struct Box {
    pub(super) column: usize,
    pub(super) ends: [f32; 2],
    pub(super) name: &'static str,
}

impl Box {
    /// The line of this number, from zero.
    pub(super) fn line(&self, number: u8) -> Line {
        self.part(number, ALONE)
    }

    /// The same, where it begins with a switch.
    pub(super) fn beside_switch(&self, number: u8) -> Line {
        self.part(number, BESIDE)
    }

    /// The two parts of the line of this number.
    pub(super) fn halves(&self, number: u8) -> [Line; 2] {
        HALVES.map(|ends| self.part(number, ends))
    }

    /// The part of the line that has its label and the end of its value so far from the left edge of the box.
    fn part(&self, number: u8, ends: [f32; 2]) -> Line {
        let left = self.left();
        let [top, _] = self.ends;
        Line {
            left,
            ends: ends.map(|x| left + x),
            y: top + FIRST + PITCH * f32::from(number),
        }
    }

    fn left(&self) -> f32 {
        COLUMNS.get(self.column).copied().unwrap_or_default()
    }
}

/// A place in a box where a label stands with its value.
#[derive(Clone, Copy)]
pub(super) struct Line {
    /// The left edge of the box.
    pub(super) left: f32,
    /// Where the label begins, and where the value ends.
    ends: [f32; 2],
    /// The middle of the letters.
    pub(super) y: f32,
}

/// What stands in a field: its words, and after each of them smaller letters.
pub(super) type Value<'a> = &'a [(&'a str, &'a str)];

/// What draws the page, with its cursor.
pub(super) struct Pen<'a, 'b> {
    canvas: &'a mut Canvas<'b>,
    cursor: Option<Cursor>,
}

impl<'a, 'b> Pen<'a, 'b> {
    pub(super) const fn new(canvas: &'a mut Canvas<'b>, cursor: Option<Cursor>) -> Self {
        Self { canvas, cursor }
    }

    /// Draws an empty box.
    pub(super) fn open(&mut self, whole: &Box) {
        let left = whole.left();
        let [top, foot] = whole.ends;
        let edge = Rect::new(left, top, WIDE, foot - top);
        named_box::draw(self.canvas, whole.name, left + NAME_IN, edge);
    }

    /// Draws a line whose value is no field.
    pub(super) fn fixed(&mut self, line: Line, label: &str, value: Value<'_>) {
        self.line(line, label, (value, None));
    }

    /// Draws a line whose value the crew can change.
    pub(super) fn field(&mut self, line: Line, label: &str, (value, field): (Value<'_>, Field)) {
        self.line(line, label, (value, Some(field)));
    }

    fn line(&mut self, line: Line, label: &str, (value, field): (Value<'_>, Option<Field>)) {
        let [begins, ends] = line.ends;
        self.canvas.text(pt(begins, line.y + 0.8), WORD, label);
        self.value([ends, line.y], value, field);
    }

    /// Draws what is switched at the beginning of a line. The arrow to where it can be turned is green.
    pub(super) fn switch(&mut self, line: Line, is_on: bool, field: Field) {
        self.either(
            line,
            if is_on { "On" } else { "Off" },
            Some(field),
            [is_on, !is_on],
        );
    }

    /// Draws one that is off and cannot be turned.
    pub(super) fn no_switch(&mut self, line: Line) {
        self.either(line, "Off", None, [false; 2]);
    }

    /// Draws the word of a switch, and its arrows with the ways to which it can be turned.
    fn either(&mut self, line: Line, word: &str, field: Option<Field>, ways: [bool; 2]) {
        let [from, long, half] = ARROW;
        let begins = line.left + SWITCH;
        let ends = begins + self.canvas.width(VALUE, word);
        self.value([ends, line.y], &[(word, "")], field);
        let [to_left, to_right] = ways;
        for (side, foot, is_way) in [(-1.0, begins - from, to_left), (1.0, ends + from, to_right)] {
            let points = [
                pt(foot, line.y - half),
                pt(foot + side * long, line.y),
                pt(foot, line.y + half),
            ];
            let colour = if is_way { GREEN } else { DARK };
            self.canvas.polygon(&points, colour);
        }
    }

    /// Draws a line with a number that is entered figure by figure. The figures of an entry take the places of
    /// those of the `number`, and the one at the cursor is dark on cyan.
    pub(super) fn number(
        &mut self,
        line: Line,
        label: &str,
        (number, unit, field): (&str, &str, Field),
    ) {
        let its = self.cursor.filter(|cursor| cursor.field == field);
        let Some((entry, is_dark)) = its.and_then(|its| Some((its.entry?, its.is_dark))) else {
            self.field(line, label, (&[(number, unit)], field));
            return;
        };
        self.line(line, label, (&[], None));
        let Line {
            ends: [_, mut end],
            y,
            ..
        } = line;
        let [large, small] = [VALUE, UNIT].map(|text| text.coloured(CYAN));
        self.canvas.text(pt(end, y), small.right(), unit);
        end -= self.canvas.width(small, unit);
        let mut letters: Vec<_> = entry.letters().map(|letter| (letter, false)).collect();
        if let Some((_, is_here)) = letters.get_mut(entry.place) {
            *is_here = !is_dark;
        }
        // What stands among the figures and is not entered.
        match field {
            Field::TimeOffset => letters.insert(letters.len().saturating_sub(2), (':', false)),
            Field::ArrivalDistance => {
                letters.insert(letters.len().saturating_sub(1), ('.', false));
            }
            Field::TransitionLevel => letters
                .splice(..0, [('F', false), ('L', false)])
                .for_each(drop),
            _ => {}
        }
        for (letter, is_lit) in letters.into_iter().rev() {
            let letter = letter.to_string();
            let wide = self.canvas.width(large, &letter);
            if is_lit {
                let ground = Rect::new(end - wide, y - LIT / 2.0, wide, LIT);
                self.canvas.fill(ground, CYAN);
            }
            let colour = if is_lit { BLACK } else { CYAN };
            let style = large.right().coloured(colour);
            self.canvas.text(pt(end, y), style, &letter);
            end -= wide;
        }
    }

    /// Draws a value that ends at `x`.
    fn value(&mut self, [x, y]: [f32; 2], value: Value<'_>, field: Option<Field>) {
        let bright = self.cursor.filter(|cursor| !cursor.is_dark);
        let is_lit = field.is_some() && field == bright.map(|cursor| cursor.field);
        if is_lit {
            let widths = value.iter().map(|(word, small)| {
                self.canvas.width(VALUE, word) + self.canvas.width(UNIT, small)
            });
            let wide = widths.sum::<f32>() + 5.0;
            let ground = Rect::new(x + 2.5 - wide, y - LIT / 2.0, wide, LIT);
            self.canvas.fill(ground, CYAN);
        }
        let colour = match field {
            _ if is_lit => BLACK,
            Some(_) => CYAN,
            None => WHITE,
        };
        let [large, small] = [VALUE, UNIT].map(|text| text.coloured(colour));
        let pairs = value.iter();
        let runs: Vec<_> = pairs
            .flat_map(|(word, unit)| [(large, *word), (small, *unit)])
            .collect();
        self.canvas.runs(pt(x, y), Align::Right, &runs);
    }
}
