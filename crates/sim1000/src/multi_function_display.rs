// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The multi-function display.
//!
//! Not here yet: the contents of most pages, where the screen is dark.

mod engine_strip;
mod menu;
mod title;
mod utility;
mod window;

use sim_glass::{CanvasBuffers, Faces, UnitFrame};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;

use crate::FaceError;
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
        let edges = [ground, title, navigation, talking, softkeys, engine];
        let over = [utility.transpose()?, window.transpose()?, menu.transpose()?];
        Ok(frame(edges.into_iter().chain(over.into_iter().flatten())))
    }
}

#[cfg(test)]
mod tests;
