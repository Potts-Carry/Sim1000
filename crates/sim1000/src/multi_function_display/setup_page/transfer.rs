// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The `Crew Profile Importing` and `Crew Profile Exporting` windows and their result box:
//! 02177-03b#fig-1-15, 02177-03b#fig-1-16.

use sim_glass::{Canvas, FaceId, LayerId, Point, Rect, Text, pt};
use sim1000_avionics::setup_page::{
    ProfileList, SetupPage, TransferKind, TransferLine, TransferNotice, TransferWindow,
};

use super::list::Names;
use super::pen;
use crate::colours::{BLACK, CYAN, LABEL, WHITE};
use crate::direct_to::EDGE as BUTTON_EDGE;
use crate::entry;
use crate::multi_function_display::menu::{EDGE, EDGE_WIDTH, GROUND};
use crate::multi_function_display::named_box::BOX_GROUND;
use crate::question;

const WIDE: f32 = 335.0;
const MARGIN: f32 = 10.0;
const HEAD: f32 = 50.0;
const TITLE_Y: f32 = 21.0;
const FIRST: f32 = 70.0;
const AFTER_LABEL: f32 = 27.0;
const AFTER_VALUE: f32 = 32.0;
const AFTER_BUTTON: f32 = 32.0;
const FOOT: f32 = 26.0;
const BUTTON_WIDE: f32 = 172.0;
const BUTTON_HIGH: f32 = 26.0;
const NAME_WIDE: f32 = 270.0;
const LIST_WIDE: f32 = 214.0;
const LIST_BELOW: f32 = 12.0;
const NOTICE_GAP: f32 = 8.0;
const MIDDLE: Point = pt(586.0, 360.0);

const LETTERS: Text = Text::new(FaceId::Regular, 13.5, WHITE);
const SMALL: Text = Text::new(FaceId::Regular, 11.5, LABEL);

const fn title(kind: TransferKind) -> &'static str {
    match kind {
        TransferKind::Import => "Crew Profile Importing",
        TransferKind::Export => "Crew Profile Exporting",
    }
}

const fn line_label(kind: TransferKind, line: TransferLine) -> &'static str {
    match (kind, line) {
        (_, TransferLine::Profile) => "Profile Name",
        (_, TransferLine::Name) => "File Name",
        (TransferKind::Import, TransferLine::Do) => "Import",
        (TransferKind::Export, TransferLine::Do) => "Export",
        (_, TransferLine::Cancel) => "Cancel",
    }
}

const fn is_button(line: TransferLine) -> bool {
    matches!(line, TransferLine::Do | TransferLine::Cancel)
}

fn places(kind: TransferKind) -> (Vec<(TransferLine, f32)>, f32) {
    let mut y = FIRST;
    let mut out = Vec::new();
    for line in kind.lines() {
        if is_button(*line) {
            out.push((*line, y));
            y += AFTER_BUTTON;
        } else {
            y += AFTER_LABEL;
            out.push((*line, y));
            y += AFTER_VALUE;
        }
    }
    (out, y)
}

fn window_rect(window: &TransferWindow) -> Rect {
    let (_, end) = places(window.kind);
    let high = end + FOOT;
    Rect::new(MIDDLE.x - WIDE / 2.0, MIDDLE.y - high / 2.0, WIDE, high)
}

/// Where the importing or exporting window sits, while open.
pub(in crate::multi_function_display) fn field(page: &SetupPage) -> Option<Rect> {
    page.profiles.transfer.as_ref().map(window_rect)
}

/// Where the prompt or result box below the transfer window sits, while shown.
pub(in crate::multi_function_display) fn notice_field(page: &SetupPage) -> Option<Rect> {
    let window = page.profiles.transfer.as_ref()?;
    window.notice?;
    let box_rect = window_rect(window);
    Some(Rect::new(
        box_rect.x,
        box_rect.bottom() + NOTICE_GAP,
        box_rect.w,
        question::HIGH,
    ))
}

/// Draws the importing or exporting window.
pub(in crate::multi_function_display) fn draw(canvas: &mut Canvas<'_>, page: &SetupPage) {
    let Some(window) = &page.profiles.transfer else {
        return;
    };
    let is_dark = page.cursor.is_some_and(|cursor| cursor.is_dark);
    canvas.layer(LayerId::Annunciation);
    let rect = window_rect(window);
    let edge = rect.inset(EDGE_WIDTH / 2.0);
    canvas.rounded(edge, 5.0, Some(GROUND), Some((EDGE_WIDTH, EDGE)));
    canvas.text(pt(MIDDLE.x, rect.y + TITLE_Y), LETTERS, title(window.kind));
    let inner = Rect::new(
        rect.x + MARGIN,
        rect.y + HEAD,
        WIDE - 2.0 * MARGIN,
        rect.h - HEAD - 2.0 * MARGIN,
    );
    canvas.fill(inner, BOX_GROUND);
    let (lines, _) = places(window.kind);
    for (line, down) in lines {
        let at = pt(MIDDLE.x, rect.y + down);
        let is_lit = window.notice.is_none() && !is_dark && line == window.line;
        if is_button(line) {
            draw_button(canvas, at, line_label(window.kind, line), is_lit);
            continue;
        }
        let label = pt(inner.x + 5.0, at.y - AFTER_LABEL);
        canvas.text(label, SMALL.left(), line_label(window.kind, line));
        match line {
            TransferLine::Name => draw_name(canvas, at, window, is_lit),
            _ => draw_value(canvas, at, &window.profile, is_lit),
        }
    }
}

/// Draws the prompt or result box below the transfer window.
pub(in crate::multi_function_display) fn draw_notice(canvas: &mut Canvas<'_>, page: &SetupPage) {
    let (Some(window), Some(rect)) = (&page.profiles.transfer, notice_field(page)) else {
        return;
    };
    let Some((notice, is_ok)) = window.notice else {
        return;
    };
    let words = notice_lines(notice);
    let answers = if notice.is_question() {
        Some(question::two(&["OK", "CANCEL"], is_ok))
    } else {
        Some((&["OK"][..], 0))
    };
    question::draw(canvas, rect, words, answers);
}

/// The dropdown list anchored under the `Profile Name` line of the transfer window.
pub(super) fn list<'a>(page: &'a SetupPage, shown: &'a ProfileList) -> Option<Names<'a>> {
    let window = page.profiles.transfer.as_ref()?;
    let (lines, _) = places(window.kind);
    let (_, down) = lines
        .into_iter()
        .find(|(line, _)| *line == TransferLine::Profile)?;
    let rect = window_rect(window);
    let right = MIDDLE.x + LIST_WIDE / 2.0;
    let names: Vec<_> = shown
        .names
        .iter()
        .map(|name| name.as_str())
        .take(shown.all)
        .collect();
    Some(Names {
        at: pt(right - LIST_WIDE, rect.y + down + LIST_BELOW),
        wide: LIST_WIDE,
        names,
        lit: shown.chosen.saturating_sub(shown.above),
        above: shown.above,
        all: shown.all,
    })
}

fn draw_button(canvas: &mut Canvas<'_>, at: Point, word: &str, is_lit: bool) {
    let edge = Rect::new(
        at.x - BUTTON_WIDE / 2.0,
        at.y - BUTTON_HIGH / 2.0,
        BUTTON_WIDE,
        BUTTON_HIGH,
    );
    let (ground, colour) = if is_lit {
        (CYAN, BLACK)
    } else {
        (BOX_GROUND, WHITE)
    };
    canvas.rounded(edge, 9.0, Some(ground), Some((1.0, BUTTON_EDGE)));
    canvas.text(at, LETTERS.coloured(colour), word);
}

fn draw_name(canvas: &mut Canvas<'_>, at: Point, window: &TransferWindow, is_lit: bool) {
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
        None if window.name.is_empty() => draw_value(canvas, at, "________________", is_lit),
        None => draw_value(canvas, at, &window.name, is_lit),
    }
}

fn draw_value(canvas: &mut Canvas<'_>, at: Point, text: &str, is_lit: bool) {
    if is_lit {
        let wide = canvas.width(LETTERS, text).min(NAME_WIDE) + 4.0;
        let ground = Rect::new(at.x - wide / 2.0, at.y - pen::LIT / 2.0, wide, pen::LIT);
        canvas.fill(ground, CYAN);
    }
    let colour = if is_lit { BLACK } else { CYAN };
    canvas.text_within(at, LETTERS.coloured(colour), NAME_WIDE, text);
}

const fn notice_lines(notice: TransferNotice) -> [&'static str; 2] {
    match notice {
        TransferNotice::NoFiles => ["No crew profile", "files found."],
        TransferNotice::OverwriteProfile => ["Overwrite existing", "profile?"],
        TransferNotice::OverwriteFile => ["Overwrite existing", "file?"],
        TransferNotice::InvalidName => ["Profile name invalid.", "Enter a different profile name."],
        TransferNotice::Full => [
            "All available crew profiles in use.",
            "Delete a profile before importing another.",
        ],
        TransferNotice::ImportFailed => ["Crew profile", "import failed."],
        TransferNotice::ImportSucceeded => ["Crew profile", "import succeeded."],
        TransferNotice::ExportFailed => ["Crew profile", "export failed."],
        TransferNotice::ExportSucceeded => ["Crew profile", "export succeeded."],
    }
}
