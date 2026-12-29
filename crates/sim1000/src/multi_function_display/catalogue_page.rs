// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the list of the stored flight plans.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-43, scaled so that its title and its softkeys lie
//! where they do here, to about a unit. The right edge of the page is cut off there: that the boxes end where that
//! of the active flight plan does, and that the bar of the list stands there too, is assumed.
//!
//! Not here yet: the map at the left with the chosen plan, and the enroute safe altitude, which has lines.

use sim_glass::{Align, Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::catalogue_page::{Answer, CataloguePage, CatalogueQuestion};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::stored_plans::{PLANS, StoredFault};

use super::flight_plan::{BOX, FIELD as PAGE, NAME_X, PLACES};
use super::named_box::{self, GROUND};
use crate::colours::{BLACK, CYAN, LABEL, WHITE};
use crate::plan_list::{ROOM, distance, written};
use crate::question::Answers;
use crate::scroll_bar::{self, Bar};

/// The right part of the page, beside the map.
pub(super) const FIELD: Rect = PAGE;

/// The upper edge of each box, and how high it is.
const COUNTS: [f32; 2] = [80.5, 42.4];
const LIST: [f32; 2] = [148.5, 373.6];
const INFO: [f32; 2] = [547.6, 132.5];
/// Where the labels begin, and the lines in the first box and in the last.
const LABEL_X: f32 = 611.9;
const COUNTS_Y: f32 = 103.7;
const INFO_Y: f32 = 570.9;
/// Where the label and the figure begin of the places that are free, and the figure of those that are not.
const USED_X: f32 = 676.4;
const EMPTY_X: [f32; 2] = [807.8, 881.6];
/// Where what is told of a plan begins.
const TOLD_X: f32 = 800.3;
/// The first line of the list, and from one line to the next, there and in the last box.
const FIRST: f32 = 170.6;
const PITCH: f32 = 30.1;
/// The right end of the number of a place, and the ground of a name with its height.
const NUMBER_X: f32 = 641.6;
const NAMED: [f32; 2] = [656.1, 242.4];
const LIT: f32 = 23.2;
const BAR: Bar = Bar {
    ends: [164.0, 508.0],
    ..PLACES.bar
};

/// The words of the answers.
const ANSWERS: &[&str] = &["OK", "Cancel", "Edit"];

const VALUE: Text = Text::new(FaceId::Regular, 15.0, WHITE);
const UNIT: Text = VALUE.sized(11.0);
const WORD: Text = VALUE.sized(12.5).coloured(LABEL);

/// Draws the page.
pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &CataloguePage) {
    canvas.layer(LayerId::Annunciation);
    canvas.fill(FIELD, GROUND);
    for (name, [top, high]) in [
        ("Flight Plan Catalog", COUNTS),
        ("Flight Plan List", LIST),
        ("Flight Plan Info", INFO),
    ] {
        named_box::draw(canvas, name, NAME_X, Rect::new(BOX.x, top, BOX.w, high));
    }
    let [empty, free] = EMPTY_X;
    for (label, x, count, figure) in [
        ("Used", LABEL_X, shown.used, USED_X),
        ("Empty", empty, shown.free, free),
    ] {
        canvas.text(pt(x, COUNTS_Y), WORD.left(), label);
        canvas.text(pt(figure, COUNTS_Y), VALUE.left(), &count.to_string());
    }
    list(canvas, shown);
    info(canvas, shown);
}

fn list(canvas: &mut Canvas<'_>, shown: &CataloguePage) {
    let lit = shown.cursor.filter(|_| !shown.is_dark);
    let mut y = FIRST;
    for (place, name) in (shown.above..).zip(&shown.lines) {
        let number = (place + 1).to_string();
        canvas.text(pt(NUMBER_X, y), VALUE.right(), &number);
        let [x, wide] = NAMED;
        let is_lit = lit == Some(place);
        if is_lit {
            canvas.fill(Rect::new(x, y - LIT / 2.0, wide, LIT), CYAN);
        }
        let colour = if is_lit { BLACK } else { CYAN };
        let name = written(&name.unwrap_or_default());
        let style = VALUE.coloured(colour).left();
        canvas.text_within(pt(x + 0.6, y), style, wide - 1.2, &name);
        y += PITCH;
    }
    scroll_bar::draw(canvas, &BAR, [shown.above, shown.lines.len(), PLANS]);
}

/// What there is to tell of the plan at the cursor. Lines stand for what is not known, and while there is none:
/// assumed.
fn info(canvas: &mut Canvas<'_>, shown: &CataloguePage) {
    let ends = shown.info.map(|info| info.ends).unwrap_or_default();
    let [from, to] = ends
        .each_ref()
        .map(|end| end.as_ref().map_or(ROOM, |end| end.as_str()));
    let nm = shown.info.and_then(|info| info.nm).map(distance);
    let nm = nm.unwrap_or_else(|| "____".to_owned());
    let mut y = INFO_Y;
    for (label, value, unit) in [
        ("Departure", from, ""),
        ("Destination", to, ""),
        ("Total Distance", &nm, "NM"),
        ("Enroute Safe Altitude", "_____", "FT"),
    ] {
        canvas.text(pt(LABEL_X, y), WORD.left(), label);
        canvas.runs(pt(TOLD_X, y), Align::Left, &[(VALUE, value), (UNIT, unit)]);
        y += PITCH;
    }
}

/// What is asked over the page or over that with one plan, or why it was not done, in two lines. That the third
/// answer stands behind the others is assumed: the guide has the knob go to it clockwise.
pub(super) fn notice(shown: &MultiFunctionDisplay) -> Option<([String; 2], Option<Answers>)> {
    let list = || shown.catalogue.map(|page| (page.question, page.fault));
    let stored = shown.stored.map(|page| (page.question, page.fault));
    let (question, fault) = stored.or_else(list)?;
    let Some((question, answer)) = question else {
        return fault.map(|fault| (fault_words(fault).map(str::to_owned), None));
    };
    let one = |words: String| [words, String::new()];
    let words = match question {
        CatalogueQuestion::Activate | CatalogueQuestion::ActivateOrEdit => {
            one("Activate stored flight plan?".to_owned())
        }
        CatalogueQuestion::Invert => {
            ["Invert and activate", "stored flight plan?"].map(str::to_owned)
        }
        CatalogueQuestion::Copy(number) => one(format!("Copy to flight plan {number}?")),
        CatalogueQuestion::Delete(number) => one(format!("Delete flight plan {number}?")),
        CatalogueQuestion::DeleteAll => one("Delete all flight plans?".to_owned()),
    };
    let all = Answer::all(question);
    let lit = all.iter().position(|one| *one == answer);
    // As many as the question has, in the order of `Answer::all`.
    let answers = ANSWERS.get(..all.len()).unwrap_or(ANSWERS);
    Some((words, Some((answers, lit.unwrap_or_default()))))
}

/// Why nothing was stored, changed or flown. The guide has no words for any of it. Those for a full memory are assumed
/// after the name it has there and after those for a full plan, and the others are its words for a change that cannot
/// be.
pub(crate) const fn fault_words(fault: StoredFault) -> [&'static str; 2] {
    match fault {
        StoredFault::Full => [
            "Flight plan memory is full.",
            "Delete unnecessary flight plans.",
        ],
        StoredFault::Invalid => ["Invalid flight plan modification", ""],
        StoredFault::Unreadable => ["Navigation database cannot be read.", ""],
        StoredFault::NoProcedure => [
            "Procedure is no longer available.",
            "Edit stored flight plan.",
        ],
        StoredFault::NoRoom => [
            "Procedures no longer fit in flight plan.",
            "Create a new flight plan.",
        ],
        StoredFault::NoWaypoint => [
            "User waypoint was moved or deleted.",
            "Remove it from flight plan.",
        ],
    }
}

#[cfg(test)]
mod tests;
