// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What stands over the flight plan while the crew enters something, alike on both displays.

use sim_glass::{Align, Canvas, FaceId, Point, Rect, Text, pt};
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::navigation_status::Ahead;
use sim1000_avionics::plan_work::{PlanFault, PlanOption, PlanQuestion, PlanWindow};
use sim1000_avionics::setup::{North, Units};
use sim1000_avionics::stored_plans::StoredFault;
use sim1000_avionics::user_page::UserFault;
use sim1000_avionics::waypoint::{Duplicates, Field, Search, Waypoint};

use crate::colours::{BLACK, CYAN, WHITE};
use crate::entry;
use crate::multi_function_display::catalogue_page::fault_words;
use crate::multi_function_display::user_page;
use crate::plan_list::altitude::written;
use crate::plan_list::distance;
use crate::question::{self, Answers, two};
use crate::{direction, place, placed, procedure_loading, procedure_name, waypoint_sign};

/// What the window is called in which a name is entered.
pub(crate) const TITLE: &str = "Waypoint Information";

pub(crate) const VALUE: Text = Text::new(FaceId::Regular, 15.0, CYAN);

/// What the window is called that has the waypoints of one name.
pub(crate) const DUPLICATES: &str = "Duplicate Waypoints";

/// Where a display has what belongs to a waypoint.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Places {
    /// The left end of the identifier and the middle of its line, and how wide its whole field is.
    pub(crate) left: f32,
    pub(crate) ident: f32,
    pub(crate) whole: f32,
    /// The left end and the middle of the name of the facility and of the city, each with its room, where a display
    /// has them.
    pub(crate) name: Option<([f32; 2], f32)>,
    pub(crate) city: Option<([f32; 2], f32)>,
    /// The middle of the sign of the waypoint.
    pub(crate) sign: Point,
    /// The letters, and the room of each while the name is entered.
    pub(crate) letters: (Text, [f32; 2]),
}

/// Where a display has the waypoints of one name.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Lines {
    /// The middle of the first line, and from one to the next.
    pub(crate) first: f32,
    pub(crate) pitch: f32,
    /// The left end of what each waypoint is, the middle of its sign, and the left end of its region.
    pub(crate) kind: f32,
    pub(crate) sign: f32,
    pub(crate) region: f32,
    /// The size of the ground of the one that is highlighted.
    pub(crate) lit: [f32; 2],
    pub(crate) letters: Text,
    /// Where the city, the name of the facility, the latitude and the longitude of that one begin.
    pub(crate) told: [Point; 4],
    /// Where the bearing and the distance to it begin.
    pub(crate) way: [Point; 2],
    /// The letters of the unit of the distance.
    pub(crate) unit: Text,
}

/// Draws the waypoints of one name, and what there is to tell of the one that is highlighted.
pub(crate) fn duplicates(
    canvas: &mut Canvas<'_>,
    places: &Lines,
    all: &Duplicates,
    way: Placed<Ahead>,
    units: Units,
) {
    let letters = places.letters.coloured(WHITE).left();
    for (line, waypoint) in all.lines.iter().flatten().enumerate() {
        let y = places.first + places.pitch * line as f32;
        canvas.text(
            pt(places.kind, y),
            letters,
            waypoint_sign::word(waypoint.kind),
        );
        waypoint_sign::draw(canvas, pt(places.sign, y), &waypoint.sign());
        let is_lit = all.above + line == all.selected;
        let [wide, high] = places.lit;
        if is_lit {
            let ground = Rect::new(places.region - 1.0, y - high / 2.0, wide, high);
            canvas.fill(ground, CYAN);
        }
        let colour = if is_lit { BLACK } else { CYAN };
        let region = pt(places.region, y);
        canvas.text_within(region, letters.coloured(colour), wide, &waypoint.region);
    }
    let Some(chosen) = all.chosen() else {
        return;
    };
    let [city, name, lat, lon] = places.told;
    let wide = places.region + places.lit[0] - places.kind;
    canvas.text_within(city, letters, wide, &written_city(chosen));
    canvas.text_within(name, letters, wide, &chosen.name);
    place::draw(
        canvas,
        [lat, lon],
        letters,
        (Some(chosen.at), units.position),
    );
    way_to(
        canvas,
        places.way,
        [letters, places.unit],
        (way, units.north),
    );
}

/// Draws the bearing and the distance of a waypoint, with lines for what is not known, as in the bar of the
/// flight display.
pub(crate) fn way_to(
    canvas: &mut Canvas<'_>,
    [bearing, far]: [Point; 2],
    letters: [Text; 2],
    (way, north): (Placed<Ahead>, North),
) {
    let (way, colour) = placed::coloured(way, WHITE);
    let [figures, unit] = letters.map(|text| text.coloured(colour));
    let [degrees, nm] = written_way(&way);
    let from = direction::letter(north);
    canvas.runs(bearing, Align::Left, &[(figures, &degrees), (unit, from)]);
    canvas.runs(far, Align::Left, &[(figures, &nm), (unit, "NM")]);
}

/// The bearing and the distance in nautical miles.
pub(crate) fn written_way(way: &Ahead) -> [String; 2] {
    let degrees = way
        .bearing
        .and_then(|bearing| glass_instruments::whole_degrees(bearing.0 as f32));
    let nm = way.distance_nm.map(distance);
    [
        direction::figures(degrees),
        nm.unwrap_or_else(|| "__._".to_owned()),
    ]
}

/// The city with the state in which it lies, as in 02177-03b#fig-5-23. Nothing where there is no city.
pub(crate) fn written_city(waypoint: &Waypoint) -> String {
    if waypoint.city.is_empty() {
        String::new()
    } else {
        format!("{} {}", &*waypoint.city, &*waypoint.region)
            .trim_end()
            .to_owned()
    }
}

/// Draws what is being entered, and the waypoint that is found for it.
pub(crate) fn waypoint(
    canvas: &mut Canvas<'_>,
    places: &Places,
    search: &Search,
    is_dark: bool,
    found: Option<&Waypoint>,
) {
    let Places {
        left,
        ident,
        whole,
        name,
        city,
        sign,
        letters,
    } = *places;
    let is_elsewhere = is_dark || search.field != Field::Ident;
    let (style, [_, high]) = letters;
    if search.is_whole_ident() {
        let room = Rect::new(left, ident - high / 2.0, whole, high);
        let lit = (!is_elsewhere).then_some(room);
        entry::draw_whole(canvas, [left, ident], style, &search.ident.ident(), lit);
    } else {
        entry::draw(canvas, [left, ident], letters, search.ident, is_elsewhere);
    }
    if let Some(found) = found {
        waypoint_sign::draw(canvas, sign, &found.sign());
    }
    let facility = found.map(|found| found.name.as_str().to_owned());
    for (field, place, shown) in [
        (Field::Facility, name, facility),
        (Field::City, city, found.map(written_city)),
    ] {
        let Some(([left, y], width)) = place else {
            continue;
        };
        let room = Rect::new(left, y - high / 2.0, width, high);
        let is_here = search.field == field;
        let shown = shown.unwrap_or_else(|| {
            let entered = search.words.as_str();
            if is_here { entered } else { "" }.to_owned()
        });
        if is_here && !is_dark {
            entry::draw_words(canvas, room, style, &shown, search.words.len());
        } else {
            canvas.text_within(pt(left, y), style.left(), width, &shown);
        }
    }
}

/// Draws what is asked or said over `field`. While a waypoint is entered or chosen that is nothing.
pub(crate) fn said(canvas: &mut Canvas<'_>, field: Rect, window: &PlanWindow) {
    if let PlanWindow::Along { of, nm, is_dark } = window {
        along::draw(canvas, field, of.as_str(), (nm, *is_dark));
        return;
    }
    let Some((words, answers)) = words(window) else {
        return;
    };
    question::draw(canvas, field, words.each_ref().map(String::as_str), answers);
}

fn words(window: &PlanWindow) -> Option<([String; 2], Option<Answers>)> {
    let says = |words: [&str; 2]| (words.map(str::to_owned), None);
    Some(match window {
        PlanWindow::Entry { .. } | PlanWindow::Duplicates { .. } | PlanWindow::Along { .. } => {
            return None;
        }
        PlanWindow::Question { what, is_yes } => {
            let (words, answers) = asked(what, *is_yes);
            (words, Some(answers))
        }
        PlanWindow::Fault(PlanFault::Full) => {
            says(["Flight plan is full.", "Remove unnecessary waypoints."])
        }
        PlanWindow::Fault(PlanFault::NoFreePlace) => says(fault_words(StoredFault::Full)),
        PlanWindow::Fault(PlanFault::NoProcedure) => {
            says(["Procedure is no longer available.", "It has been removed."])
        }
        PlanWindow::Fault(PlanFault::NoWaypoint) => says(fault_words(StoredFault::NoWaypoint)),
        PlanWindow::Fault(PlanFault::NameFlown) => {
            says(user_page::fault_words(UserFault::NameFlown))
        }
        PlanWindow::Fault(PlanFault::UserPointsFull) => says([
            "User waypoint list is full.",
            "Delete unnecessary waypoints.",
        ]),
        PlanWindow::Fault(PlanFault::UserPointExists) => {
            says(["User waypoint already exists.", ""])
        }
        // The guide has no words for it. These are assumed, the second ones after 02177-03b#s5-8-dead-reckoning.
        PlanWindow::Fault(PlanFault::DatabaseUnreadable) => says([
            "Navigation database cannot be read.",
            "No waypoint is created.",
        ]),
        PlanWindow::Fault(PlanFault::NoPosition) => says(["NO GPS POSITION", ""]),
        PlanWindow::Modified => says(["Flight Plan Modified By Other User", ""]),
        PlanWindow::Fault(PlanFault::Invalid) => says(["Invalid flight plan modification", ""]),
    })
}

/// The words of a question, and its answers with one of them highlighted.
fn asked(what: &PlanQuestion, is_yes: bool) -> ([String; 2], Answers) {
    match what {
        PlanQuestion::Make(ident) => (
            [
                format!("{} does not exist.", ident.as_str()),
                "Create User Waypoint?".to_owned(),
            ],
            two(&["Yes", "No"], is_yes),
        ),
        PlanQuestion::Remove(ident) => (
            [format!("Remove {}?", ident.as_str()), String::new()],
            two(&["OK", "Cancel"], is_yes),
        ),
        PlanQuestion::RemoveAlong => (
            ["Remove VNAV along-track".to_owned(), "waypoint".to_owned()],
            two(&["OK", "Cancel"], is_yes),
        ),
        PlanQuestion::RemoveAltitude { published_ft: None } => (
            ["Remove VNV altitude?".to_owned(), String::new()],
            two(&["OK", "Cancel"], is_yes),
        ),
        PlanQuestion::RemoveAltitude {
            published_ft: Some(ft),
        } => (
            [
                "Remove or Revert to published".to_owned(),
                format!("VNV altitude of {ft:.0}FT?"),
            ],
            two(&["OK", "Revert"], is_yes),
        ),
        PlanQuestion::Down(to, altitude) => {
            let (figures, unit) = written(*altitude);
            let at = procedure_loading::leg(to).0;
            (
                [
                    "Activate vertical Direct-to to:".to_owned(),
                    format!("{figures}{unit} at {at}?"),
                ],
                two(&["OK", "Cancel"], is_yes),
            )
        }
        // The guide has the answers only. That the option stands over them is assumed.
        PlanQuestion::Chosen(PlanOption::Activate(_)) => (
            ["Activate Leg".to_owned(), String::new()],
            two(&["Activate?", "Cancel"], is_yes),
        ),
        PlanQuestion::Chosen(PlanOption::Invert) => (
            ["Invert active flight plan?".to_owned(), String::new()],
            two(&["OK", "Cancel"], is_yes),
        ),
        PlanQuestion::Chosen(PlanOption::Delete) => (
            ["Delete all waypoints in", "flight plan?"].map(str::to_owned),
            two(&["OK", "Cancel"], is_yes),
        ),
        // The guide has the answers only. The words are assumed after those of the menu.
        PlanQuestion::Chosen(PlanOption::Store) => (
            ["Store flight plan?".to_owned(), String::new()],
            two(&["OK", "Cancel"], is_yes),
        ),
        // The guide says that it names the procedure. The words are assumed after those for an airway:
        // 02177-03b#s5-5-removing-an-entire-airway-from-a-flight-plan.
        PlanQuestion::Chosen(PlanOption::Remove(procedure)) => (
            [
                format!("Remove {}", procedure_name::whole(procedure).in_one_size()),
                "from flight plan?".to_owned(),
            ],
            two(&["OK", "Cancel"], is_yes),
        ),
    }
}

mod along;
#[cfg(test)]
pub(crate) mod tests;
