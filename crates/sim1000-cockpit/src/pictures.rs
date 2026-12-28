// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pictures of one display.

use std::error::Error;
use std::time::Duration;

use cockpit_screen::Shows;
use sim_glass::UnitFrame;
use sim_glass_screen::{Camera, Offer, Shown, WaitingScreen, Went};
use sim1000::{FaceError, FlightFace, MultiFunctionFace};
use sim1000_avionics::deck::Running;
use sim1000_avionics::flight_display::FlightDisplay;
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

    /// Whether the unit shows all that one flies by. A host can hide its own instruments then.
    fn is_flown_by(unit: &Self::Unit) -> bool;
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

    fn is_flown_by(unit: &FlightUnit) -> bool {
        has_what_one_flies_by(unit.shown())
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

    fn is_flown_by(_: &MultiFunctionUnit) -> bool {
        false
    }
}

/// Whether a flight display shows the attitude, the speed and the height to fly by.
fn has_what_one_flies_by(shown: &FlightDisplay) -> bool {
    shown.attitude.pitch.valid().is_some()
        && shown.attitude.bank.valid().is_some()
        && shown.airspeed.valid().is_some()
        && shown.altitude.valid().is_some()
}

/// Makes what the display that `F` draws has to show, for whatever screen.
#[derive(Debug)]
pub struct Frames<F> {
    face: F,
    /// The log has been told that there is no frame.
    told: bool,
}

impl<F: Face> Frames<F> {
    /// Ready to draw.
    pub fn new() -> Result<Self, FaceError> {
        Ok(Self {
            face: F::ready()?,
            told: false,
        })
    }

    /// What the display has to show; none without power, and none without a frame, of which the log is told
    /// once.
    pub fn offer(&mut self, running: Option<Running<'_, F::Unit>>) -> Option<Offer> {
        let running = running?;
        let frame = match self.face.frame_of(running.unit) {
            Ok(frame) => frame,
            Err(error) => {
                if !std::mem::replace(&mut self.told, true) {
                    error!(%error, "{} has no frame", F::NAME);
                }
                return None;
            }
        };
        self.told = false;
        Some(Offer {
            frame,
            steps: running.steps,
            is_flown_by: F::is_flown_by(running.unit),
        })
    }
}

/// The display that `F` draws, and its screen.
#[derive(Debug)]
pub struct Pictures<F, E: Error + 'static> {
    frames: Frames<F>,
    screen: WaitingScreen<E>,
}

impl<F: Face, E: Error + 'static> Pictures<F, E> {
    /// A dark screen.
    pub fn new() -> Result<Self, FaceError> {
        Ok(Self {
            frames: Frames::new()?,
            screen: WaitingScreen::new(),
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
        let offer = self.frames.offer(running);
        self.screen.look(offer, size, now);
        let went = self.screen.draw(camera);
        if let (Some(Went::Failed { news: true }), Some(why)) = (went, self.screen.failure()) {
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
