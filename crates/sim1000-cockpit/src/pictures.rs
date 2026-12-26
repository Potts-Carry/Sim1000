// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pictures of one display.

use std::error::Error;
use std::time::Duration;

use cockpit_screen::Shows;
use sim_glass::UnitFrame;
use sim_glass_screen::{Camera, Numbers, Screen, Shown, Went};
use sim1000::{FaceError, FlightFace, MultiFunctionFace};
use sim1000_avionics::deck::Running;
use sim1000_avionics::multi_function_unit::MultiFunctionUnit;
use sim1000_avionics::unit::FlightUnit;
use tracing::error;

/// What draws the screen of a unit.
pub trait Face: Sized {
    /// The unit.
    type Unit;
    /// The display in the log.
    const NAME: &'static str;

    /// It, ready to draw.
    fn ready() -> Result<Self, FaceError>;

    /// The frame of what the unit shows.
    fn frame_of(&mut self, unit: &Self::Unit) -> Result<UnitFrame, FaceError>;
}

impl Face for FlightFace {
    type Unit = FlightUnit;
    const NAME: &'static str = "the display on the left";

    fn ready() -> Result<Self, FaceError> {
        Self::new()
    }

    fn frame_of(&mut self, unit: &FlightUnit) -> Result<UnitFrame, FaceError> {
        self.frame(unit.shown())
    }
}

impl Face for MultiFunctionFace {
    type Unit = MultiFunctionUnit;
    const NAME: &'static str = "the display on the right";

    fn ready() -> Result<Self, FaceError> {
        Self::new()
    }

    fn frame_of(&mut self, unit: &MultiFunctionUnit) -> Result<UnitFrame, FaceError> {
        self.frame(unit.shown())
    }
}

/// A picture so many steps behind its display does not stand any longer: 0.2 s. A host may have stopped
/// drawing while nobody saw the display. Basis: assumed.
const TOO_OLD: u64 = 10;

/// Whether a display has a frame to draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Due {
    /// Its picture is that of the frame, or it has none to show.
    Nothing,
    /// A newer frame than that of its picture. The picture may stand until its turn comes.
    Soon,
    /// A frame, and no picture that could stand meanwhile: there is none, or it has another size, or it is
    /// too old.
    Now,
}

/// A frame to be drawn, with what the screen has to know of it.
#[derive(Debug)]
struct Waiting {
    frame: UnitFrame,
    steps: u64,
    size: [u32; 2],
    now: Duration,
}

/// The display that `F` draws, and its screen.
#[derive(Debug)]
pub struct Pictures<F, E: Error + 'static> {
    face: F,
    screen: Screen<E>,
    numbers: Numbers,
    /// What the last look found to draw, until it is drawn.
    waiting: Option<Waiting>,
    /// The log has been told that there is no frame.
    told: bool,
}

impl<F: Face, E: Error + 'static> Pictures<F, E> {
    /// A dark screen.
    pub fn new() -> Result<Self, FaceError> {
        Ok(Self {
            face: F::ready()?,
            screen: Screen::new(),
            numbers: Numbers::new(),
            waiting: None,
            told: false,
        })
    }

    /// Shows what the display has to show, `size` pixels large, and has `camera` draw it if it is new.
    /// Without power, without a frame and without a picture the screen is dark.
    ///
    /// `now` is any clock that goes on while the flight stands still.
    pub fn draw<C: Camera<Error = E>>(
        &mut self,
        running: Option<Running<'_, F::Unit>>,
        size: [u32; 2],
        now: Duration,
        camera: &mut C,
    ) {
        self.look(running, size, now);
        self.draw_waiting(camera);
    }

    /// The first half of [`Self::draw`], for a host with several displays that does not draw them all at
    /// once. It says whether there is a frame to draw. [`Self::draw_waiting`] does that; left out, the
    /// picture that is there stands with its old count of steps, and the next look finds what is new then.
    pub fn look(
        &mut self,
        running: Option<Running<'_, F::Unit>>,
        size: [u32; 2],
        now: Duration,
    ) -> Due {
        self.waiting = None;
        let Some(running) = running else {
            self.screen.go_dark();
            return Due::Nothing;
        };
        let frame = match self.face.frame_of(running.unit) {
            Ok(frame) => frame,
            Err(error) => {
                if !std::mem::replace(&mut self.told, true) {
                    error!(%error, "{} has no frame", F::NAME);
                }
                self.screen.go_dark();
                return Due::Nothing;
            }
        };
        self.told = false;
        let steps = running.steps;
        if !self.screen.wants(&frame, steps, size, now) {
            return Due::Nothing;
        }
        self.waiting = Some(Waiting {
            frame,
            steps,
            size,
            now,
        });
        match self.screen.shown() {
            Shown::Picture {
                size: old,
                steps: drawn,
                ..
            } if old == size && steps.abs_diff(drawn) < TOO_OLD => Due::Soon,
            _ => Due::Now,
        }
    }

    /// Has `camera` draw what the last [look](Self::look) found, if it found something.
    pub fn draw_waiting<C: Camera<Error = E>>(&mut self, camera: &mut C) {
        let Some(Waiting {
            frame,
            steps,
            size,
            now,
        }) = self.waiting.take()
        else {
            return;
        };
        let tools = (camera, &mut self.numbers);
        let went = self.screen.show(&frame, steps, size, now, tools);
        if let (Went::Failed { news: true }, Some(why)) = (went, self.screen.failure()) {
            error!(error = why as &dyn Error, "{} is dark", F::NAME);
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
