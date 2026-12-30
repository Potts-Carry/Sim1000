// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the airspaces around the aircraft, which has four boxes.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-36, whose scale is that of its boxes. The words for a list
//! without an airspace, for one close by that the track does not enter and for a limit that nobody tells are assumed,
//! and so is that what is worked out from a reckoned place is amber.

use avionics_base::navdata::{AirspaceClass, PublishedLimit};
use sim_glass::{Align, Canvas, Rect, Rgba8, Text, pt};
use sim1000_avionics::nearest::Nobody;
use sim1000_avionics::nearest::airspaces::{NearAirspace, Proximity};
use sim1000_avionics::nearest_page::airspaces::{AIRSPACES, AirspaceCursor, AirspacesPage, SENT};

use super::{BAR_X, NOTHING, TEXT_X, TOP, UNIT, VALUE, arrow, boxed, incomplete, told};
use crate::colours::{AMBER, BLACK, CYAN, WHITE};
use crate::multi_function_display::waypoint_page::airport::draw_frequency;
use crate::nearest_words::{self, UNREADABLE};
use crate::scroll_bar::{self, Bar};

/// The lower edge of the list, and the boxes below it.
const LIST_FOOT: f32 = 334.5;
const AGENCY: [f32; 2] = [358.2, 432.9];
const LIMITS: [f32; 2] = [458.2, 532.1];
const FREQUENCIES: [f32; 2] = [557.0, 722.7];
/// An airspace has two lines for its name and one for how it lies. From one airspace to the next.
const NAME_Y: [f32; 2] = [102.3, 123.3];
const LIES_Y: f32 = 147.8;
const PITCH: f32 = 75.9;
/// The right end of the number, where the name begins, and the right end of the time.
const NUMBER_END: f32 = 782.8;
const NAME_X: f32 = 795.7;
const TIME_END: f32 = 989.4;
const ROOM: f32 = TIME_END - NAME_X;
/// How high the ground of the cursor is.
const LIT: f32 = 20.0;
/// The letters of the list and of the agency, which are lower than the others.
const SMALL: Text = VALUE.sized(12.0);
const AGENCY_Y: [f32; 2] = [383.1, 414.2];
const LIMIT_Y: [f32; 2] = [484.3, 516.5];
/// The line between the two limits.
const RULE: Rect = Rect::new(752.9, 498.5, 90.2, 1.0);
const RULE_COLOUR: Rgba8 = Rgba8::rgb(140, 144, 143);
/// Under which identifier the airspace is published, the first of the frequencies, and from one to the next.
const IDENT_Y: f32 = 580.7;
const SENT_Y: f32 = 611.4;
const SENT_PITCH: f32 = 30.2;
const BARS: [Bar; 2] = [bar([94.0, 320.0]), bar([600.0, 715.0])];

const fn bar(ends: [f32; 2]) -> Bar {
    Bar {
        x: BAR_X,
        ends,
        thumb: [5.0, 13.0],
    }
}

pub(super) fn draw(canvas: &mut Canvas<'_>, page: &AirspacesPage) {
    let [of_list, of_sent] = BARS;
    let lit = page.cursor.filter(|_| !page.is_dark);
    boxed(canvas, "Airspace Alerts", [TOP, LIST_FOOT]);
    match &page.lines {
        Err(why) => told(canvas, NAME_Y[0], nobody(*why)),
        Ok(lines) => {
            if page.may_lack {
                incomplete(canvas);
            }
            let mut down = 0.0;
            for (number, near) in (page.above..).zip(lines.iter().flatten()) {
                let is_selected = number == page.selected;
                if is_selected {
                    arrow(canvas, NAME_Y[0] + down);
                }
                let is_lit = is_selected && lit == Some(AirspaceCursor::Airspace);
                airspace(canvas, down, (number, near), (is_lit, page.is_reckoned));
                down += PITCH;
            }
            scroll_bar::draw(canvas, &of_list, [page.above, AIRSPACES, page.all]);
        }
    }
    let near = page.told.as_ref();
    boxed(canvas, "Airspace, Agency", AGENCY);
    let [class, agency] = AGENCY_Y;
    told(
        canvas,
        class,
        near.map_or(NOTHING, |near| short(near.class)),
    );
    let name = near.and_then(|near| near.agency.as_deref());
    let name = shortened(canvas, name.unwrap_or(NOTHING));
    canvas.text(pt(TEXT_X, agency), SMALL.left(), &name);
    boxed(canvas, "Vertical Limits", LIMITS);
    canvas.fill(RULE, RULE_COLOUR);
    let limits = near.map(|near| [near.ceiling, near.floor]);
    let limits = limits.map_or([PublishedLimit::Untold; 2], |both| {
        both.map(|limit| limit.published)
    });
    for (y, its) in LIMIT_Y.into_iter().zip(limits) {
        limit(canvas, y, its);
    }
    frequencies(canvas, page, lit, &of_sent);
}

/// An airspace of the list: its number, its name, how it lies and when the aircraft enters it.
fn airspace(
    canvas: &mut Canvas<'_>,
    down: f32,
    (number, near): (usize, &NearAirspace),
    (is_lit, is_reckoned): (bool, bool),
) {
    let [first, second] = NAME_Y.map(|y| y + down);
    let count = number.saturating_add(1).to_string();
    let letters = SMALL.coloured(CYAN);
    canvas.text(pt(NUMBER_END, first), letters.right(), &count);
    let name = in_two(canvas, &near.name);
    let letters = SMALL.coloured(if is_lit { BLACK } else { WHITE });
    for (y, words) in [first, second].into_iter().zip(&name) {
        if is_lit && !words.is_empty() {
            let wide = canvas.width(letters, words).min(ROOM);
            canvas.fill(
                Rect::new(NAME_X - 1.0, y - LIT / 2.0, wide + 2.0, LIT),
                CYAN,
            );
        }
        canvas.text_within(pt(NAME_X, y), letters.left(), ROOM, words);
    }
    let letters = SMALL.coloured(if is_reckoned { AMBER } else { WHITE });
    let y = LIES_Y + down;
    canvas.text(pt(NAME_X, y), letters.left(), lies(near.proximity));
    let time = near.entry.map_or_else(
        || "__:__:__".to_owned(),
        |entry| {
            let all = entry.as_secs();
            let [hours, minutes, seconds] = [all / 3_600, all / 60 % 60, all % 60];
            format!("{hours:02}:{minutes:02}:{seconds:02}")
        },
    );
    canvas.text(pt(TIME_END, y), letters.right(), &time);
}

/// The name in two lines. What has no room in the first one goes on in the second.
fn in_two(canvas: &mut Canvas<'_>, name: &str) -> [String; 2] {
    let ends = name.match_indices(' ').map(|(at, _)| at);
    let mut fits = |end: &usize| {
        let first = name.get(..*end).unwrap_or(name);
        canvas.width(SMALL, first) <= ROOM
    };
    let end = if fits(&name.len()) {
        name.len()
    } else {
        // A word that is too long alone is shortened where it stands.
        ends.filter(fits).last().unwrap_or(name.len())
    };
    let (first, more) = name.split_at_checked(end).unwrap_or((name, ""));
    [first, more.trim_start()].map(str::to_owned)
}

/// As much of the name as has room, with dots where it does not end.
fn shortened(canvas: &mut Canvas<'_>, name: &str) -> String {
    if canvas.width(SMALL, name) <= super::ROOM {
        return name.to_owned();
    }
    let ends = name.char_indices().rev().map(|(at, _)| at);
    let mut shorter = ends.map(|end| format!("{}...", name.get(..end).unwrap_or_default()));
    let fits = |words: &String| canvas.width(SMALL, words) <= super::ROOM;
    shorter.find(fits).unwrap_or_default()
}

const fn lies(proximity: Proximity) -> &'static str {
    match proximity {
        Proximity::Inside => "INSIDE",
        Proximity::AheadNear => "AHEAD < 2nm",
        Proximity::Ahead => "AHEAD",
        Proximity::Near => "WITHIN 2nm",
    }
}

/// What the list says without an airspace.
const fn nobody(why: Nobody) -> &'static str {
    match why {
        Nobody::NoneNear => "No Airspaces Near",
        Nobody::NoneListed | Nobody::NoPosition | Nobody::Unreadable => nearest_words::nobody(why),
    }
}

/// The class as this page and the setup page have it.
const fn short(class: AirspaceClass) -> &'static str {
    match class {
        AirspaceClass::A => "CL A",
        AirspaceClass::B => "CL B",
        AirspaceClass::C => "CL C",
        AirspaceClass::D => "CL D",
        AirspaceClass::E => "CL E",
        _ => class.name(),
    }
}

/// A limit in the words in which it is published.
fn limit(canvas: &mut Canvas<'_>, y: f32, of: PublishedLimit) {
    let (feet, from) = match of {
        PublishedLimit::AboveSea(feet) => (feet, " msl"),
        PublishedLimit::AboveGround(feet) => (feet, " agl"),
        PublishedLimit::FlightLevel(level) => {
            told(canvas, y, &format!("FL{level:03}"));
            return;
        }
        PublishedLimit::Surface => return told(canvas, y, "Surface"),
        PublishedLimit::Unlimited => return told(canvas, y, "Unlimited"),
        PublishedLimit::Untold => return told(canvas, y, NOTHING),
    };
    let feet = format!("{feet:.0}");
    let runs = [(VALUE, feet.as_str()), (UNIT, "FT"), (VALUE, from)];
    canvas.runs(pt(TEXT_X, y), Align::Left, &runs);
}

fn frequencies(
    canvas: &mut Canvas<'_>,
    page: &AirspacesPage,
    lit: Option<AirspaceCursor>,
    bar: &Bar,
) {
    boxed(canvas, "Frequencies", FREQUENCIES);
    let sent = &page.sent;
    let ident = page.told.as_ref().and_then(|near| near.ident);
    match ident {
        Some(ident) => told(canvas, IDENT_Y, &ident),
        None => told(canvas, IDENT_Y, NOTHING),
    }
    if sent.all == 0 {
        let word = match page.told {
            _ if sent.is_unreadable => UNREADABLE,
            Some(_) => "No Frequencies Listed",
            None => return,
        };
        told(canvas, SENT_Y, word);
        return;
    }
    let mut y = SENT_Y;
    for (place, frequency) in (sent.above..).zip(sent.lines.iter().flatten()) {
        let is_lit = lit == Some(AirspaceCursor::Frequency(place));
        draw_frequency(canvas, y, frequency, is_lit);
        y += SENT_PITCH;
    }
    scroll_bar::draw(canvas, bar, [sent.above, SENT, sent.all]);
}
