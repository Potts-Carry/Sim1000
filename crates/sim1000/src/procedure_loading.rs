// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What stands on the page on which a procedure is chosen, which both displays draw alike and each in its own
//! places.

use avionics_base::navdata::{FixRole, ProcedureKind};
use sim_glass::{Align, Canvas, Point, Rect, Text, pt};
use sim1000_avionics::leg_name::{LegEnd, LegName};
use sim1000_avionics::minimum_altitude::MinimumAltitude;
use sim1000_avionics::plan_work::PlanWindow;
use sim1000_avionics::procedure_loading::{
    Choice, Cursor, Item, LoadingPage, Over, PageMinimum, Selection, Trouble, steps,
};

use crate::colours::{BLACK, CYAN, WHITE};
use crate::multi_function_display::menu::{EDGE, GROUND};
use crate::question::{self, Answers};
use crate::scroll_bar::{self, Bar};
use crate::{plan_window, procedure_name};

/// What stands in a box of which nothing is chosen.
pub(crate) const NOTHING: &str = "______";

/// Where the crew is led to the final course and no transition is flown.
const VECTORS: &str = "VECTORS";

/// Letters of two sizes: the ordinary ones, and the small ones of units.
pub(crate) type Letters = [Text; 2];

/// What a box is called.
pub(crate) const fn heading(kind: ProcedureKind) -> &'static str {
    match kind {
        ProcedureKind::Departure => "Departure",
        ProcedureKind::Arrival => "Arrival",
        ProcedureKind::Approach => "Approach",
    }
}

/// A line of a list, or what is chosen of it, in its runs of letters.
fn runs(item: &Item, kind: ProcedureKind) -> procedure_name::Name {
    match item {
        Item::Title(titled) if kind == ProcedureKind::Approach => {
            procedure_name::approach("", &titled.title, titled.guidance)
        }
        Item::Title(titled) => procedure_name::plain(&titled.title),
        Item::Runway(runway) => {
            let runway = runway.as_ref().map(|runway| runway.as_str());
            procedure_name::plain(&procedure_name::runway(runway))
        }
        Item::Transition(Some(name)) => procedure_name::plain(name),
        Item::Transition(None) if kind == ProcedureKind::Approach => procedure_name::plain(VECTORS),
        Item::Transition(None) => procedure_name::plain(NOTHING),
    }
}

/// What is chosen in the box of this `cursor`.
fn chosen(cursor: Cursor, own: &Selection) -> Option<Item> {
    Some(match cursor {
        Cursor::Title => Item::Title(own.titled),
        Cursor::Runway => Item::Runway(own.runway),
        Cursor::Transition => Item::Transition(own.transition),
        _ => return None,
    })
}

/// Draws what is chosen in the box of this `cursor`, which is `field` when it is lit.
pub(crate) fn value(
    canvas: &mut Canvas<'_>,
    field: Rect,
    letters: Letters,
    (page, cursor): (&LoadingPage, Cursor),
) {
    let item = page.selection.as_ref().and_then(|own| chosen(cursor, own));
    // The word is that of 02177-03b#why-are-there-not-any-approaches-available-for-a-flight-plan.
    let empty = if page.has_none && cursor == Cursor::Title {
        "NONE"
    } else {
        NOTHING
    };
    let name = item.map_or_else(
        || procedure_name::plain(empty),
        |item| runs(&item, page.kind),
    );
    let is_lit = page.has_cursor && page.cursor == cursor;
    if is_lit {
        canvas.fill(field, CYAN);
    }
    let [large, small] = letters.map(|text| text.coloured(if is_lit { BLACK } else { CYAN }));
    let at = pt(field.x + 2.0, field.centre().y);
    name.draw(canvas, at, (large, small), field.w - 4.0);
    if cursor == Cursor::Transition && begins_the_approach(page) {
        let behind = at.x + name.width(canvas, large, small);
        let colour = if is_lit { BLACK } else { WHITE };
        canvas.text(pt(behind, at.y), large.coloured(colour), " iaf");
    }
}

/// Whether the transition is one from an initial fix, which stands behind its name: 02177-03b#fig-5-74.
fn begins_the_approach(page: &LoadingPage) -> bool {
    page.kind == ProcedureKind::Approach && page.sequence.begins == Some(FixRole::Initial)
}

/// Where the lines of an open list are.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ListPlaces {
    /// Its left upper corner.
    pub(crate) corner: Point,
    /// From one line to the next, and how wide it is at least and at most.
    pub(crate) pitch: f32,
    pub(crate) wide: [f32; 2],
    pub(crate) letters: Letters,
}

/// Draws an open list.
pub(crate) fn list(
    canvas: &mut Canvas<'_>,
    places: &ListPlaces,
    (list, kind): (&Choice, ProcedureKind),
) {
    let lines = list.lines.iter().flatten();
    let names: Vec<_> = lines.map(|item| runs(item, kind)).collect();
    lines_of(
        canvas,
        places,
        &names,
        [list.above, list.all, list.selected],
    );
}

/// Draws the legs in sight as an open list.
pub(crate) fn legs(canvas: &mut Canvas<'_>, places: &ListPlaces, page: &LoadingPage) {
    let its = &page.sequence;
    let lines = its.lines.iter().flatten().take(steps(page.kind));
    let names = lines.map(|line| {
        let (word, unit, role) = leg(&line.name);
        procedure_name::in_parts([word, unit.to_owned(), role.to_owned()])
    });
    let names: Vec<_> = names.collect();
    lines_of(canvas, places, &names, [its.above, its.all, its.selected]);
}

/// Draws these lines, as wide as the longest needs it, and a bar where there are others above or below.
fn lines_of(
    canvas: &mut Canvas<'_>,
    places: &ListPlaces,
    names: &[procedure_name::Name],
    [above, all, selected]: [usize; 3],
) {
    const ASIDE: f32 = 8.0;
    let [large, small] = places.letters;
    let widths = names.iter().map(|name| name.width(canvas, large, small));
    let has_bar = all > names.len();
    let bar = if has_bar { 12.0 } else { 0.0 };
    let [least, most] = places.wide;
    let wide = widths.fold(0.0, f32::max) + 2.0 * ASIDE + bar;
    let wide = wide.clamp(least, most);
    let high = places.pitch * names.len() as f32 + 12.0;
    let field = Rect::new(places.corner.x, places.corner.y, wide, high);
    canvas.rounded(field, 6.0, Some(GROUND), Some((2.0, EDGE)));
    let mut y = field.y + 6.0 + places.pitch / 2.0;
    let room = wide - 2.0 * ASIDE - bar;
    for (place, name) in names.iter().enumerate() {
        let is_lit = above + place == selected;
        if is_lit {
            let wide = name.width(canvas, large, small).min(room) + 4.0;
            let ground = Rect::new(
                field.x + ASIDE - 2.0,
                y - places.pitch / 2.0 + 1.0,
                wide,
                places.pitch - 2.0,
            );
            canvas.fill(ground, CYAN);
        }
        let colour = if is_lit { BLACK } else { WHITE };
        let letters = (large.coloured(colour), small.coloured(colour));
        name.draw(canvas, pt(field.x + ASIDE, y), letters, room);
        y += places.pitch;
    }
    let bar = Bar {
        x: field.x + wide - 9.0,
        ends: [field.y + 10.0, field.y + high - 10.0],
        thumb: [4.0, 10.0],
    };
    if has_bar {
        scroll_bar::draw(canvas, &bar, [above, names.len(), all]);
    }
}

/// What a leg is called in its runs of letters, and what its waypoint is for.
pub(crate) fn leg(name: &LegName) -> (String, &'static str, &'static str) {
    let (word, unit) = if name.is_hold {
        ("HOLD".to_owned(), "")
    } else {
        match name.end {
            LegEnd::Point(ident) => match name.along_nm {
                Some(nm) => (format!("{} {nm:+}", ident.as_str()), "NM"),
                None => (ident.as_str().to_owned(), ""),
            },
            LegEnd::Altitude(feet) => (feet.to_string(), "FT"),
            LegEnd::ByHand => ("MANSEQ".to_owned(), ""),
            LegEnd::Nameless => (NOTHING.to_owned(), ""),
        }
    };
    let role = match name.role {
        FixRole::Initial => " iaf",
        FixRole::Final => " faf",
        FixRole::MissedApproachPoint => " map",
        FixRole::MissedHold => " mahp",
        FixRole::Enroute | FixRole::Missed => "",
    };
    (word, unit, role)
}

/// The minimum altitude as it is written: whether there is one, and how high.
pub(crate) fn minimum(page: &PageMinimum) -> (&'static str, String) {
    let word = match page.set {
        None => "Off",
        Some(MinimumAltitude {
            compensated: None, ..
        }) => "BARO",
        Some(_) => "TEMP COMP",
    };
    let feet = page
        .set
        .map_or_else(|| "_____".to_owned(), |set| set.feet.to_string());
    (word, feet)
}

/// Draws a value with its unit, whose right end is `at`. Under the cursor its letters are dark on cyan.
pub(crate) fn figures(
    canvas: &mut Canvas<'_>,
    at: Point,
    letters: Letters,
    [value, unit]: [&str; 2],
    is_lit: bool,
) {
    let [large, small] = letters;
    if is_lit {
        let wide = canvas.width(large, value) + canvas.width(small, unit) + 4.0;
        canvas.fill(Rect::new(at.x - wide + 2.0, at.y - 11.0, wide, 22.0), CYAN);
    }
    let colour = |text: Text| if is_lit { text.coloured(BLACK) } else { text };
    canvas.runs(
        at,
        Align::Right,
        &[(colour(large), value), (colour(small), unit)],
    );
}

/// Draws what is asked or said over the page, in the first of these fields, and in the second one what has buttons. The
/// guide has the words of the questions; how those of the first are divided, and what is said of a trouble, is assumed.
pub(crate) fn over(canvas: &mut Canvas<'_>, [field, with_buttons]: [Rect; 2], over: Over) {
    let (words, answers): ([&str; 2], Option<Answers>) = match over {
        Over::Monitoring { is_yes, .. } => (
            [
                "NOT APPROVED FOR GPS - GPS guidance is",
                "for monitoring only. Load approach?",
            ],
            Some(question::two(&["Yes", "No"], is_yes)),
        ),
        Over::Obstacles { is_yes, .. } => {
            let words = [
                "Obstacle clearance is not",
                "provided for visual",
                "approaches",
            ];
            let answers = (["OK", "Cancel"], is_yes);
            return question::draw_with_buttons(canvas, with_buttons, words, answers);
        }
        Over::Trouble(Trouble::Plan(why)) => {
            let said = PlanWindow::Fault(why);
            return plan_window::said(canvas, field, &said);
        }
        Over::Trouble(Trouble::NoneThere) => {
            (["No procedures of this kind", "at this airport."], None)
        }
        Over::Trouble(Trouble::Unreadable) => (
            ["Navigation database cannot be read.", "Nothing is loaded."],
            None,
        ),
        Over::Trouble(Trouble::TooMany) => (
            ["Procedure is too long to be shown.", "Nothing is loaded."],
            None,
        ),
        Over::Trouble(Trouble::Elsewhere(ProcedureKind::Arrival)) => (
            ["Arrival is at another airport.", "Remove arrival first."],
            None,
        ),
        Over::Trouble(Trouble::Elsewhere(_)) => (
            ["Approach is at another airport.", "Remove approach first."],
            None,
        ),
        Over::Trouble(Trouble::Changed) => (
            ["Navigation database has changed.", "Nothing is loaded."],
            None,
        ),
    };
    question::draw(canvas, field, words, answers);
}

#[cfg(test)]
pub(crate) mod tests;
