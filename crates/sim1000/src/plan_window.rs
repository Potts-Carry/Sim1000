// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What stands over the flight plan while the crew enters something, alike on both displays.

use sim_glass::{Canvas, FaceId, Point, Rect, Text, pt};
use sim1000_avionics::plan_work::{PlanFault, PlanOption, PlanQuestion, PlanWindow};
use sim1000_avionics::user_page::Entry;
use sim1000_avionics::user_points::UserPoint;

use crate::colours::CYAN;
use crate::entry;
use crate::multi_function_display::user_page::ORANGE;
use crate::question::{self, Answers};

/// What the window is called in which a name is entered.
pub(crate) const TITLE: &str = "Waypoint Information";

pub(crate) const VALUE: Text = Text::new(FaceId::Regular, 15.0, CYAN);
/// How large the sign of the waypoint is, as in 02177-03b#fig-5-33.
const SIGN: f32 = 7.0;

/// Where a display has what belongs to a waypoint.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Places {
    /// The left end of every line, and how much room a line has.
    pub(crate) left: f32,
    pub(crate) width: f32,
    /// The middle of the lines with the name and the comment.
    pub(crate) lines: [f32; 2],
    /// The middle of the sign of the waypoint.
    pub(crate) sign: Point,
    /// The letters, and the room of each while the name is entered.
    pub(crate) letters: (Text, [f32; 2]),
}

/// Draws the name that is being entered, and the waypoint of the crew that has it.
pub(crate) fn waypoint(
    canvas: &mut Canvas<'_>,
    places: &Places,
    entry: Entry,
    is_dark: bool,
    point: Option<&UserPoint>,
) {
    let Places {
        left,
        width,
        lines: [name, comment],
        sign,
        letters,
    } = *places;
    entry::draw(canvas, [left, name], letters, entry, is_dark);
    let Some(point) = point else {
        return;
    };
    let sign = Rect::new(sign.x - SIGN / 2.0, sign.y - SIGN / 2.0, SIGN, SIGN);
    canvas.fill(sign, ORANGE);
    canvas.text_within(
        pt(left, comment),
        letters.0.left(),
        width,
        point.comment.as_str(),
    );
}

/// Draws what is asked or said over `field`. While a name is entered that is nothing.
pub(crate) fn said(canvas: &mut Canvas<'_>, field: Rect, window: &PlanWindow) {
    let Some((words, answers)) = words(window) else {
        return;
    };
    question::draw(canvas, field, words.each_ref().map(String::as_str), answers);
}

fn words(window: &PlanWindow) -> Option<([String; 2], Option<Answers>)> {
    let says = |words: [&str; 2]| (words.map(str::to_owned), None);
    Some(match window {
        PlanWindow::Entry { .. } => return None,
        PlanWindow::Question { what, is_yes } => match what {
            PlanQuestion::Make(ident) => (
                [
                    format!("{} does not exist.", ident.as_str()),
                    "Create User Waypoint?".to_owned(),
                ],
                Some((["Yes", "No"], *is_yes)),
            ),
            PlanQuestion::Remove(ident) => (
                [format!("Remove {}?", ident.as_str()), String::new()],
                Some((["OK", "Cancel"], *is_yes)),
            ),
            // The guide has the answers only. That the option stands over them is assumed.
            PlanQuestion::Chosen(PlanOption::Activate(_)) => (
                ["Activate Leg".to_owned(), String::new()],
                Some((["Activate?", "Cancel"], *is_yes)),
            ),
            PlanQuestion::Chosen(PlanOption::Invert) => (
                ["Invert active flight plan?".to_owned(), String::new()],
                Some((["OK", "Cancel"], *is_yes)),
            ),
            PlanQuestion::Chosen(PlanOption::Delete) => (
                ["Delete all waypoints in", "flight plan?"].map(str::to_owned),
                Some((["OK", "Cancel"], *is_yes)),
            ),
        },
        PlanWindow::Fault(PlanFault::Full) => {
            says(["Flight plan is full.", "Remove unnecessary waypoints."])
        }
        PlanWindow::Fault(PlanFault::UserPointsFull) => says([
            "User waypoint list is full.",
            "Delete unnecessary waypoints.",
        ]),
        PlanWindow::Fault(PlanFault::UserPointExists) => {
            says(["User waypoint already exists.", ""])
        }
        PlanWindow::Modified => says(["Flight Plan Modified By Other User", ""]),
        PlanWindow::Fault(PlanFault::Invalid) => says(["Invalid flight plan modification", ""]),
    })
}

#[cfg(test)]
mod tests;
