// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window with the procedures, which both displays draw alike and each in its own places.

use sim_glass::{Canvas, Rect, Text, pt};
use sim1000_avionics::plan_work::PlanWindow;
use sim1000_avionics::procedures::{Over, ProceduresWindow};

use crate::colours::{BLACK, CYAN, IDLE};
use crate::{plan_window, question};

/// Where a display has the options, and how large.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Options {
    /// Where the letters begin, the middle of the first line, and from one to the next.
    pub(crate) left: f32,
    pub(crate) first: f32,
    pub(crate) pitch: f32,
    /// How high the ground of the highlighted one is.
    pub(crate) lit: f32,
    pub(crate) letters: Text,
}

/// Draws the options. The ground of the highlighted one is as wide as its letters: 02177-03b#fig-5-74.
pub(crate) fn options(canvas: &mut Canvas<'_>, places: &Options, window: &ProceduresWindow) {
    let mut y = places.first;
    for (line, option) in window.options.options().enumerate() {
        let is_highlighted = window.options.highlighted == Some(line);
        if is_highlighted {
            let wide = canvas.width(places.letters, option.label);
            let ground = Rect::new(
                places.left - 1.0,
                y - places.lit / 2.0,
                wide + 2.0,
                places.lit,
            );
            canvas.fill(ground, CYAN);
        }
        let colour = match (option.is_available, is_highlighted) {
            (false, _) => IDLE,
            (true, true) => BLACK,
            (true, false) => CYAN,
        };
        canvas.text(
            pt(places.left, y),
            places.letters.coloured(colour),
            option.label,
        );
        y += places.pitch;
    }
}

/// Draws what is asked or said in `field` over the window. The guide has the words of the question; its two
/// lines and its answers are assumed.
pub(crate) fn over(canvas: &mut Canvas<'_>, field: Rect, over: Over) {
    match over {
        Over::Discontinue { is_yes } => {
            let words = [
                "Are you sure you want to",
                "discontinue the current approach?",
            ];
            let answers = Some(question::two(&["Yes", "No"], is_yes));
            question::draw(canvas, field, words, answers);
        }
        Over::Fault(why) => plan_window::said(canvas, field, &PlanWindow::Fault(why)),
        Over::Modified => plan_window::said(canvas, field, &PlanWindow::Modified),
    }
}

#[cfg(test)]
pub(crate) mod tests;
