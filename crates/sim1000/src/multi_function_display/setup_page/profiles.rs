// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The box with the profiles of the crew, and the windows in which one is made, named anew or deleted.
//!
//! The box is measured like the rest of the page. No figure shows the windows: that they look like those with which a
//! profile is brought in, 02177-03b#fig-1-15, that they have a button in a line of its own, and their words but for
//! those of the title and the buttons are assumed.

use sim_glass::{Canvas, FaceId, LayerId, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::setup::profiles::MOST;
use sim1000_avionics::setup_page::{
    Field, Line, ProfileBox, ProfileList, ProfileWindow, SetupPage, Task,
};

use super::list::Names;
use super::pen::{self, Pen};
use crate::colours::{BLACK, CYAN, IDLE, LABEL, WHITE};
use crate::direct_to::EDGE as BUTTON_EDGE;
use crate::entry;
use crate::multi_function_display::menu::{EDGE, EDGE_WIDTH, GROUND};
use crate::multi_function_display::named_box::BOX_GROUND;

/// The box over all three columns, and the line in it before the buttons.
const BOX: Rect = Rect::new(166.9, 77.3, 838.6, 103.0);
const RULE: Rect = Rect::new(585.1, 89.0, 1.0, 80.0);
const RULE_COLOUR: Rgba8 = Rgba8::rgb(96, 99, 102);
/// The middle and the width of each button, and the line on which they are.
const BUTTONS: [(Field, &str, [f32; 2]); 3] = [
    (Field::CreateProfile, "Create", [687.3, 76.0]),
    (Field::DeleteProfile, "Delete", [791.0, 76.0]),
    (Field::RenameProfile, "Rename", [894.7, 85.0]),
];
const BUTTONS_Y: f32 = 129.8;
const BUTTON_HIGH: f32 = 26.0;

/// The width of a window, what is around its ground, and the middle of its title.
const WIDE: f32 = 335.0;
const MARGIN: f32 = 10.0;
const HEAD: f32 = 50.0;
const TITLE_Y: f32 = 21.0;
/// Where its first line has its middle, and from there to the next one after a label, a value and a button.
const FIRST: f32 = 70.0;
const AFTER_LABEL: f32 = 27.0;
const AFTER_VALUE: f32 = 32.0;
const AFTER_BUTTON: f32 = 32.0;
/// What is below the last button: the line, two lines of words, and the foot.
const TO_RULE: f32 = 26.0;
const WORDS: [f32; 2] = [48.0, 71.0];
const FOOT: f32 = 112.0;
/// How wide the button of a window is.
const BUTTON_WIDE: f32 = 172.0;
/// The room for a name in it.
const NAME_WIDE: f32 = 270.0;

const LETTERS: Text = Text::new(FaceId::Regular, 13.5, WHITE);
const SMALL: Text = Text::new(FaceId::Regular, 11.5, LABEL);
/// The list from which a profile is chosen, and how far below the middle of its field it begins.
const LIST_WIDE: f32 = 214.0;
const LIST_BELOW: f32 = 12.0;

/// Where the middle of each window is.
const MIDDLE: Point = pt(586.0, 400.0);

/// The words of a refusal: 02177-03b#s1-4-crew-profiles.
const REFUSED: [&str; 2] = ["Profile name invalid. Enter a", "different profile name."];

/// Draws the box on the page.
pub(super) fn draw(pen: &mut Pen<'_, '_>, shown: &ProfileBox) {
    pen.open_in("Crew Profile", BOX);
    let name = shown.name.as_str();
    pen.field(
        pen::beside_buttons(BOX, 0),
        "Active",
        (&[(name, "")], Field::Profile),
    );
    let used = shown.made.to_string();
    pen.fixed(pen::beside_buttons(BOX, 1), "Used", &[(&used, "")]);
    let left = MOST.saturating_sub(shown.made).to_string();
    pen.fixed(pen::beside_buttons(BOX, 2), "Available", &[(&left, "")]);
    pen.canvas().fill(RULE, RULE_COLOUR);
    for (field, word, [x, wide]) in BUTTONS {
        let task = match field {
            Field::DeleteProfile => Task::Delete,
            Field::RenameProfile => Task::Rename,
            _ => Task::Create,
        };
        let look = if pen.is_at(field) {
            Look::Lit
        } else if task.is_possible(shown.made) {
            Look::Ready
        } else {
            Look::Dark
        };
        button(pen.canvas(), pt(x, BUTTONS_Y), wide, word, look);
    }
}

/// How a button looks.
#[derive(Clone, Copy)]
enum Look {
    /// The cursor is there.
    Lit,
    Ready,
    /// It does nothing.
    Dark,
}

fn button(canvas: &mut Canvas<'_>, at: Point, wide: f32, word: &str, look: Look) {
    let edge = Rect::new(
        at.x - wide / 2.0,
        at.y - BUTTON_HIGH / 2.0,
        wide,
        BUTTON_HIGH,
    );
    let (ground, colour) = match look {
        Look::Lit => (CYAN, BLACK),
        Look::Ready => (BOX_GROUND, WHITE),
        Look::Dark => (BOX_GROUND, IDLE),
    };
    canvas.rounded(edge, 9.0, Some(ground), Some((1.0, BUTTON_EDGE)));
    canvas.text(at, LETTERS.coloured(colour), word);
}

/// What a line of a window is called, or what its button does.
const fn word(task: Task, line: Line) -> &'static str {
    match (line, task) {
        (Line::Name, Task::Rename) => "New Profile Name",
        (Line::Name, _) | (Line::Profile, Task::Rename | Task::Delete) => "Profile Name",
        (Line::Profile, Task::Create) => "Based On",
        (Line::Do, Task::Create) => "Create",
        (Line::Do, Task::Rename) => "Rename",
        (Line::Do, Task::Delete) => "Delete",
        (Line::Activate, _) => "Create & Activate",
        (Line::Cancel, _) => "Cancel",
    }
}

const fn title(task: Task) -> &'static str {
    match task {
        Task::Create => "Create Profile",
        Task::Rename => "Rename Profile",
        Task::Delete => "Delete Profile",
    }
}

const fn is_button(line: Line) -> bool {
    matches!(line, Line::Do | Line::Activate | Line::Cancel)
}

/// How far below the upper edge of the window each of its lines has its middle, and the last button.
fn places(task: Task) -> (Vec<(Line, f32)>, f32) {
    let (mut y, mut last) = (FIRST, FIRST);
    let mut places = Vec::new();
    for line in task.lines() {
        if is_button(*line) {
            last = y;
            places.push((*line, y));
            y += AFTER_BUTTON;
        } else {
            y += AFTER_LABEL;
            places.push((*line, y));
            y += AFTER_VALUE;
        }
    }
    (places, last)
}

fn whole(window: &ProfileWindow) -> Rect {
    let (_, last) = places(window.task);
    let high = last + FOOT;
    Rect::new(MIDDLE.x - WIDE / 2.0, MIDDLE.y - high / 2.0, WIDE, high)
}

/// Where the window is, while there is one.
pub(in crate::multi_function_display) fn window_field(page: &SetupPage) -> Option<Rect> {
    page.profiles.window.as_ref().map(whole)
}

/// Draws the window over the page.
pub(in crate::multi_function_display) fn draw_window(canvas: &mut Canvas<'_>, page: &SetupPage) {
    let Some(window) = &page.profiles.window else {
        return;
    };
    let is_dark = page.cursor.is_some_and(|cursor| cursor.is_dark);
    canvas.layer(LayerId::Annunciation);
    let field = whole(window);
    let edge = field.inset(EDGE_WIDTH / 2.0);
    canvas.rounded(edge, 5.0, Some(GROUND), Some((EDGE_WIDTH, EDGE)));
    canvas.text(pt(MIDDLE.x, field.y + TITLE_Y), LETTERS, title(window.task));
    let inner = Rect::new(
        field.x + MARGIN,
        field.y + HEAD,
        WIDE - 2.0 * MARGIN,
        field.h - HEAD - 2.0 * MARGIN,
    );
    canvas.fill(inner, BOX_GROUND);
    let (places, last) = places(window.task);
    for (line, down) in places {
        let at = pt(MIDDLE.x, field.y + down);
        let is_lit = !is_dark && line == window.line;
        if is_button(line) {
            let look = if is_lit { Look::Lit } else { Look::Ready };
            button(canvas, at, BUTTON_WIDE, word(window.task, line), look);
            continue;
        }
        let label = pt(inner.x + 5.0, at.y - AFTER_LABEL);
        canvas.text(label, SMALL.left(), word(window.task, line));
        match line {
            Line::Name => name(canvas, at, window, is_lit),
            _ => value(canvas, at, &window.profile, is_lit),
        }
    }
    let y = field.y + last;
    let rule = Rect::new(inner.x + 5.0, y + TO_RULE, inner.w - 10.0, 1.0);
    canvas.fill(rule, LABEL);
    if window.is_refused {
        for (down, words) in WORDS.into_iter().zip(REFUSED) {
            canvas.text(pt(MIDDLE.x, y + down), LETTERS, words);
        }
    }
}

/// Draws the name of the window: the one that is being entered, or the one that was. Without one there are dashes.
fn name(canvas: &mut Canvas<'_>, at: Point, window: &ProfileWindow, is_lit: bool) {
    let room = Rect::new(
        at.x - NAME_WIDE / 2.0,
        at.y - pen::LIT / 2.0,
        NAME_WIDE,
        pen::LIT,
    );
    let look = LETTERS.coloured(CYAN);
    match window.entry {
        Some(entry) if is_lit => {
            let entered = entry.place.saturating_add(1);
            entry::draw_words(canvas, room, look, entry.written(), entered);
        }
        Some(entry) => {
            canvas.text_within(pt(room.x, at.y), look.left(), NAME_WIDE, entry.written())
        }
        None if window.name.is_empty() => value(canvas, at, "________________", is_lit),
        None => value(canvas, at, &window.name, is_lit),
    }
}

/// Draws a name in the middle, dark on cyan where the cursor is.
fn value(canvas: &mut Canvas<'_>, at: Point, name: &str, is_lit: bool) {
    if is_lit {
        let wide = canvas.width(LETTERS, name).min(NAME_WIDE) + 4.0;
        let ground = Rect::new(at.x - wide / 2.0, at.y - pen::LIT / 2.0, wide, pen::LIT);
        canvas.fill(ground, CYAN);
    }
    let colour = if is_lit { BLACK } else { CYAN };
    canvas.text_within(at, LETTERS.coloured(colour), NAME_WIDE, name);
}

/// The list from which a profile is chosen, under the field for which that is done.
pub(super) fn list(page: &SetupPage) -> Option<Names<'_>> {
    let list = page.profiles.list.as_ref()?;
    if page.profiles.transfer.is_some() {
        return super::transfer::list(page, list);
    }
    let (right, y) = match &page.profiles.window {
        Some(window) => {
            let (places, _) = places(window.task);
            let its = places.into_iter().find(|(line, _)| *line == window.line)?;
            (MIDDLE.x + LIST_WIDE / 2.0, whole(window).y + its.1)
        }
        None => {
            let line = pen::beside_buttons(BOX, 0);
            (line.end(), line.y)
        }
    };
    let ProfileList {
        names,
        above,
        chosen,
        all,
    } = list;
    let names: Vec<_> = names.iter().map(|name| name.as_str()).collect();
    let names = names.into_iter().take(*all).collect();
    Some(Names {
        at: pt(right - LIST_WIDE, y + LIST_BELOW),
        wide: LIST_WIDE,
        names,
        lit: chosen.saturating_sub(*above),
        above: *above,
        all: *all,
    })
}
