// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Draws the `NRST - Nearest Frequencies` page: stacked ARTCC, FSS, and WX windows.
//!
//! Layout is derived to fit beside the MFD map using the same framed-frequency style as
//! `WPT - Airport Information` and `NRST - Nearest Airports`.

use sim_glass::{Align, Canvas, Rect, Text, pt};
use sim1000_avionics::nearest_page::{
    Cursor, FREQ_SHOWN, FreqSection, FreqService, FrequencyEntry, FrequencySection, NearestPage,
};
use sim1000_avionics::setup::North;

use super::{BAR_X, TEXT_X, UNIT, VALUE, boxed, framed, told};
use crate::airport_words::megahertz;
use crate::colours::{AMBER, CYAN, WHITE};
use crate::multi_function_display::named_box::GROUND;
use crate::nearest_words::{self, INCOMPLETE};
use crate::scroll_bar::{self, Bar};
use crate::{direction, plan_window};

/// Vertical bounds of the ARTCC, FSS, and WX windows.
const BOXES: [(FreqSection, [f32; 2]); 3] = [
    (FreqSection::Artcc, [79.3, 282.0]),
    (FreqSection::Fss, [301.0, 503.7]),
    (FreqSection::Wx, [522.7, 725.4]),
];
/// First row baseline offset from the top edge of its box, and pitch per two-line entry.
const FIRST_OFFSET: f32 = 25.0;
const DETAIL_OFFSET: f32 = 17.5;
const PITCH: f32 = 42.5;
/// Framed frequency rectangle geometry.
const FRAME_X: f32 = 924.0;
const FRAME_W: f32 = 79.0;
const FRAME_H: f32 = 21.0;
/// Right edge for bearing/distance readout, clear of the scroll bar.
const WAY_END: f32 = 1003.0;
/// Available room for the primary name on line 1 before the frequency frame.
const NAME_ROOM: f32 = FRAME_X - TEXT_X - 10.0;
/// Detail text style for identifier, service label, and bearing/distance.
const NAME: Text = VALUE.sized(13.5);
const DETAIL: Text = VALUE.sized(11.5);
const SMALL_UNIT: Text = UNIT.sized(9.5);

/// Draws the three frequency windows.
pub(super) fn draw(canvas: &mut Canvas<'_>, page: &NearestPage, north: North) {
    let Some(frequencies) = page.frequencies.as_ref() else {
        return;
    };
    let lit = page.cursor.filter(|_| !page.is_dark);
    for (which, edges) in BOXES {
        draw_section(canvas, which, edges, frequencies.section(which), lit, north);
    }
}

fn draw_section(
    canvas: &mut Canvas<'_>,
    which: FreqSection,
    [top, foot]: [f32; 2],
    section: &FrequencySection,
    lit: Option<Cursor>,
    north: North,
) {
    boxed(canvas, which.name(), [top, foot]);
    let first_y = top + FIRST_OFFSET;
    let lines = match &section.lines {
        Ok(lines) => lines,
        Err(why) => {
            told(canvas, first_y, nearest_words::nobody(*why));
            return;
        }
    };
    if section.may_lack {
        let small = UNIT.sized(9.0).coloured(AMBER);
        let wide = canvas.width(small, INCOMPLETE);
        let ground = Rect::new(WAY_END - wide - 3.0, top - 5.0, wide + 6.0, 10.0);
        canvas.fill(ground, GROUND);
        canvas.text(pt(WAY_END, top), small.right(), INCOMPLETE);
    }
    for (row, entry) in lines.iter().flatten().enumerate() {
        let y = first_y + PITCH * row as f32;
        let index = section.above.saturating_add(row);
        let is_lit = is_section_lit(lit, which, index);
        draw_entry(canvas, y, entry, is_lit, section.is_reckoned, north);
    }
    let bar = Bar {
        x: BAR_X,
        ends: [top + 14.0, foot - 12.0],
        thumb: [5.0, 13.0],
    };
    scroll_bar::draw(canvas, &bar, [section.above, FREQ_SHOWN, section.all]);
}

fn is_section_lit(lit: Option<Cursor>, which: FreqSection, index: usize) -> bool {
    match (lit, which) {
        (Some(Cursor::Artcc(at)), FreqSection::Artcc)
        | (Some(Cursor::Fss(at)), FreqSection::Fss)
        | (Some(Cursor::Wx(at)), FreqSection::Wx) => at == index,
        _ => false,
    }
}

fn draw_entry(
    canvas: &mut Canvas<'_>,
    y: f32,
    entry: &FrequencyEntry,
    is_lit: bool,
    is_reckoned: bool,
    north: North,
) {
    let title = if entry.name.is_empty() {
        entry.ident.as_str()
    } else {
        entry.name.as_str()
    };
    canvas.text_within(pt(TEXT_X, y), NAME.left(), NAME_ROOM, title);
    let frame = Rect::new(FRAME_X, y - FRAME_H / 2.0, FRAME_W, FRAME_H);
    framed(canvas, frame, &megahertz(entry.khz), is_lit);

    let detail_y = y + DETAIL_OFFSET;
    let ident = entry.ident.as_str();
    match entry.service {
        FreqService::Artcc | FreqService::Fss => {
            canvas.text(pt(TEXT_X, detail_y), DETAIL.coloured(CYAN).left(), ident);
        }
        service => {
            let runs = [
                (DETAIL.coloured(CYAN), ident),
                (DETAIL, " "),
                (SMALL_UNIT, service.label()),
            ];
            canvas.runs(pt(TEXT_X, detail_y), Align::Left, &runs);
        }
    }
    let colour = if is_reckoned { AMBER } else { WHITE };
    let [degrees, nm] = plan_window::written_way(&entry.way);
    let runs = [
        (DETAIL.coloured(colour), degrees.as_str()),
        (SMALL_UNIT.coloured(colour), direction::letter(north)),
        (DETAIL.coloured(colour), " "),
        (DETAIL.coloured(colour), nm.as_str()),
        (SMALL_UNIT.coloured(colour), "NM"),
    ];
    canvas.runs(pt(WAY_END, detail_y), Align::Right, &runs);
}
