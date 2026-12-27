// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The multi-function display.
//!
//! Not here yet: the contents of most pages, where the screen is dark.

mod engine_strip;
mod flight_plan;
pub(crate) mod menu;
mod named_box;
mod navigation_map;
mod title;
pub(crate) mod user_page;
mod utility;
mod waypoint_window;
mod window;

use sim_glass::{Canvas, CanvasBuffers, Faces, Rect, UnitFrame};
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
        let pages = pages(buffers, shown)?;
        let asked = shown.user.as_ref().and_then(|page| page.question);
        let question = asked.map(|(question, is_yes)| {
            let words = user_page::words(&question);
            instrument(buffers, user_page::ASKED, |canvas| {
                let answers = Some((["Yes", "No"], is_yes));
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
        let edges = [ground, title, navigation, talking, softkeys, engine];
        let contents = [question.transpose()?, entered.transpose()?];
        let over = [window.transpose()?, menu.transpose()?];
        let over = pages.into_iter().chain(contents).chain(over).flatten();
        Ok(frame(edges.into_iter().chain(over)))
    }
}

/// What stands on the pages, of which one is open.
fn pages(
    buffers: &mut CanvasBuffers,
    shown: &MultiFunctionDisplay,
) -> Result<[Option<Vec<u8>>; 4], FaceError> {
    let map = shown.map.as_ref();
    let map = page(buffers, map, navigation_map::FIELD, navigation_map::draw)?;
    let utility = shown.utility.as_ref();
    let utility = page(buffers, utility, utility::FIELD, utility::draw)?;
    let plan = shown.plan.as_ref();
    let plan = page(buffers, plan, flight_plan::FIELD, flight_plan::draw)?;
    let user = shown.user.as_ref();
    let user = page(buffers, user, flight_plan::FIELD, user_page::draw)?;
    Ok([map, utility, plan, user])
}

/// The scene of what a page has in `field`, while that is `shown`.
fn page<T>(
    buffers: &mut CanvasBuffers,
    shown: Option<&T>,
    field: Rect,
    draw: impl FnOnce(&mut Canvas<'_>, &T),
) -> Result<Option<Vec<u8>>, FaceError> {
    let scene = shown.map(|shown| {
        instrument(buffers, field, |canvas| {
            draw(canvas, shown);
            Ok(())
        })
    });
    scene.transpose()
}

#[cfg(test)]
mod tests;
