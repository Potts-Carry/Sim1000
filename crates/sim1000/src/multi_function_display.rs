// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The multi-function display.
//!
//! Not here yet: the contents of most pages, where the screen is dark.

mod direct_to;
mod engine_strip;
mod flight_plan;
pub(crate) mod menu;
mod named_box;
mod title;
pub(crate) mod user_page;
mod utility;
mod waypoint_window;
mod window;

use sim_glass::{CanvasBuffers, Faces, UnitFrame};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;

use crate::FaceError;
use crate::question;
use crate::screen::{edges, frame, ground, instrument};

/// Draws the multi-function display. What it holds is the memory it draws in; what it draws comes from
/// the state alone.
#[derive(Debug, Clone)]
pub struct MultiFunctionFace {
    buffers: CanvasBuffers,
}

impl MultiFunctionFace {
    /// A face that is ready to draw. It fails when the letters in the build cannot be read.
    pub fn new() -> Result<Self, FaceError> {
        Ok(Self {
            buffers: CanvasBuffers::new(Faces::load()?),
        })
    }

    /// The picture of `shown`, as [`FlightFace::frame`](crate::FlightFace::frame) gives that of the
    /// flight display.
    pub fn frame(&mut self, shown: &MultiFunctionDisplay) -> Result<UnitFrame, FaceError> {
        let buffers = &mut self.buffers;
        let ground = ground(buffers)?;
        let title = instrument(buffers, title::FIELD, |canvas| {
            title::draw(canvas, shown);
            Ok(())
        })?;
        let engine = instrument(buffers, engine_strip::FIELD, |canvas| {
            engine_strip::draw(canvas, &shown.engine)
        })?;
        let [navigation, talking, softkeys] = edges(
            buffers,
            &shown.navigation_radios,
            &shown.com_radios,
            &shown.softkeys,
        )?;
        let window = shown.window.as_ref().map(|names| {
            instrument(buffers, window::field(names), |canvas| {
                window::draw(canvas, names, shown);
                Ok(())
            })
        });
        let menu = shown.menu.as_ref().map(|open| {
            instrument(buffers, menu::field(open), |canvas| {
                menu::draw(canvas, open);
                Ok(())
            })
        });
        let utility = shown.utility.as_ref().map(|page| {
            instrument(buffers, utility::FIELD, |canvas| {
                utility::draw(canvas, page);
                Ok(())
            })
        });
        let plan = shown.plan.as_ref().map(|plan| {
            instrument(buffers, flight_plan::FIELD, |canvas| {
                flight_plan::draw(canvas, plan);
                Ok(())
            })
        });
        let user = shown.user.as_ref().map(|page| {
            instrument(buffers, user_page::FIELD, |canvas| {
                user_page::draw(canvas, page);
                Ok(())
            })
        });
        let question = user_notice(shown).map(|(words, answers)| {
            instrument(buffers, user_page::ASKED, |canvas| {
                let words = words.each_ref().map(String::as_str);
                question::draw(canvas, user_page::ASKED, words, answers);
                Ok(())
            })
        });
        let entered = shown.plan.as_ref().and_then(|plan| plan.window.as_ref());
        let entered = entered.map(|window| {
            instrument(buffers, waypoint_window::field(window), |canvas| {
                waypoint_window::draw(canvas, window);
                Ok(())
            })
        });
        let direct = shown.direct.as_ref().map(|window| {
            instrument(buffers, direct_to::field(window), |canvas| {
                direct_to::draw(canvas, window);
                Ok(())
            })
        });
        let edges = [ground, title, navigation, talking, softkeys, engine];
        let page = [
            utility.transpose()?,
            plan.transpose()?,
            user.transpose()?,
            question.transpose()?,
            entered.transpose()?,
            direct.transpose()?,
        ];
        let over = [window.transpose()?, menu.transpose()?];
        let over = page.into_iter().chain(over).flatten();
        Ok(frame(edges.into_iter().chain(over)))
    }
}

fn user_notice(shown: &MultiFunctionDisplay) -> Option<([String; 2], Option<question::Answers>)> {
    let page = shown.user.as_ref()?;
    if let Some((question, is_yes)) = page.question {
        return Some((user_page::words(&question), Some((["Yes", "No"], is_yes))));
    }
    page.fault
        .map(|fault| (user_page::fault_words(fault).map(String::from), None))
}

#[cfg(test)]
mod tests;
