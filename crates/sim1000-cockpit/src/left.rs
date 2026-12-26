// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pictures of the display on the left.

use std::error::Error;
use std::time::Duration;

use cockpit_screen::Shows;
use sim_glass_screen::{Camera, Numbers, Screen, Shown, Went};
use sim1000::{FaceError, FlightFace};
use sim1000_avionics::deck::Running;
use tracing::error;

/// The display on the left and its screen.
#[derive(Debug)]
pub struct Left<E: Error + 'static> {
    face: FlightFace,
    screen: Screen<E>,
    numbers: Numbers,
    /// The log has been told that there is no frame.
    told: bool,
}

impl<E: Error + 'static> Left<E> {
    /// A dark screen.
    pub fn new() -> Result<Self, FaceError> {
        Ok(Self {
            face: FlightFace::new()?,
            screen: Screen::new(),
            numbers: Numbers::new(),
            told: false,
        })
    }

    /// Shows what the display has to show, `size` pixels large, and has `camera` draw it if it is new.
    /// Without power, without a frame and without a picture the screen is dark.
    ///
    /// `now` is any clock that goes on while the flight stands still.
    pub fn draw<C: Camera<Error = E>>(
        &mut self,
        running: Option<Running<'_>>,
        size: [u32; 2],
        now: Duration,
        camera: &mut C,
    ) {
        let Some(running) = running else {
            self.screen.go_dark();
            return;
        };
        let frame = match self.face.frame(running.unit.shown()) {
            Ok(frame) => frame,
            Err(error) => {
                if !std::mem::replace(&mut self.told, true) {
                    error!(%error, "the display on the left has no frame");
                }
                self.screen.go_dark();
                return;
            }
        };
        self.told = false;
        let tools = (camera, &mut self.numbers);
        let went = self.screen.show(&frame, running.steps, size, now, tools);
        if let (Went::Failed { news: true }, Some(why)) = (went, self.screen.failure()) {
            error!(error = why as &dyn Error, "the display on the left is dark");
        }
    }

    /// The picture and its size, pixels; none when it is dark.
    #[must_use]
    pub fn picture(&self) -> Shown<'_> {
        self.screen.shown()
    }

    /// What the cockpit is to show; none when it is dark.
    #[must_use]
    pub fn shows(&self, paused: bool) -> Option<Shows<'_>> {
        match self.screen.shown() {
            Shown::Dark => None,
            Shown::Picture {
                size: _,
                rgba,
                number,
                steps,
            } => Some(Shows {
                number,
                rgba,
                steps,
                paused,
            }),
        }
    }
}

#[cfg(test)]
mod tests;
