// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pictures of one display.

use std::error::Error;
use std::time::Duration;

use avionics_weather::Weather;
use cockpit_screen::Shows;
use sim_glass_screen::{Camera, Offer, Shown, WaitingScreen, Went};
use sim1000::{FaceError, FlightFace, MultiFunctionFace};
use sim1000_avionics::deck::{Running, Screen};
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::map::Layers;
use sim1000_avionics::softkeys::Display;
use tracing::error;

/// Whether a flight display shows the attitude, the speed and the height to fly by.
fn has_what_one_flies_by(shown: &FlightDisplay) -> bool {
    shown.attitude.pitch.valid().is_some()
        && shown.attitude.bank.valid().is_some()
        && shown.airspeed.valid().is_some()
        && shown.altitude.valid().is_some()
}

/// Makes what one of the displays has to show, for whatever screen.
#[derive(Debug)]
pub struct Frames {
    /// The display in the log.
    name: &'static str,
    flight: FlightFace,
    /// Only the display on the right has pages, and none of them in reversion.
    pages: MultiFunctionFace,
    /// The log has been told that there is no frame.
    told: bool,
}

impl Frames {
    /// Ready to draw `which`.
    pub fn new(which: Display) -> Result<Self, FaceError> {
        Ok(Self {
            name: match which {
                Display::Flight => "the display on the left",
                Display::MultiFunction => "the display on the right",
            },
            flight: FlightFace::new()?,
            pages: MultiFunctionFace::new()?,
            told: false,
        })
    }

    /// Tells the flight display face whether the host renders conformal 3D terrain behind SVT.
    pub fn set_host_terrain(&mut self, ready: bool) {
        self.flight.set_host_terrain(ready);
    }

    /// Tells both faces whether the host renders smooth topographic map tiles underneath maps.
    pub fn set_host_maps(&mut self, ready: bool) {
        self.flight.set_host_maps(ready);
        self.pages.set_host_maps(ready);
    }

    /// What the display has to show, with these `layers` on its map; none without power, and none without a frame, of which the log is told
    /// once.
    pub fn offer(&mut self, screen: Option<Screen<'_>>, layers: &Layers) -> Option<Offer> {
        self.offer_with_weather(screen, layers, None)
    }

    /// What the display has to show, with these `layers` and optional FIS-B data-link `weather` overlays on its map.
    pub fn offer_with_weather(
        &mut self,
        screen: Option<Screen<'_>>,
        layers: &Layers,
        weather: Option<&Weather>,
    ) -> Option<Offer> {
        let screen = screen?;
        // A host can hide its own instruments where there is all that one flies by.
        let (frame, is_flown_by) = match screen {
            Screen::Flight(Running { unit, .. }) => {
                let shown = unit.shown();
                (
                    self.flight.frame_with_weather(shown, layers, weather),
                    has_what_one_flies_by(shown),
                )
            }
            Screen::Start(Running { unit, .. }) => (self.pages.start(unit), false),
            Screen::Pages(Running { unit, .. }) => (
                self.pages.frame_with_weather(unit.shown(), layers, weather),
                false,
            ),
        };
        let frame = match frame {
            Ok(frame) => frame,
            Err(error) => {
                if !std::mem::replace(&mut self.told, true) {
                    error!(%error, "{} has no frame", self.name);
                }
                return None;
            }
        };
        self.told = false;
        Some(Offer {
            frame,
            steps: screen.steps(),
            is_flown_by,
        })
    }
}

/// One of the displays, and its screen.
#[derive(Debug)]
pub struct Pictures<E: Error + 'static> {
    frames: Frames,
    screen: WaitingScreen<E>,
}

impl<E: Error + 'static> Pictures<E> {
    /// A dark screen.
    pub fn new(which: Display) -> Result<Self, FaceError> {
        Ok(Self {
            frames: Frames::new(which)?,
            screen: WaitingScreen::new(),
        })
    }

    /// Tells the flight display face whether the host renders conformal 3D terrain behind SVT.
    pub fn set_host_terrain(&mut self, ready: bool) {
        self.frames.set_host_terrain(ready);
    }

    /// Tells both faces whether the host renders smooth topographic map tiles underneath maps.
    pub fn set_host_maps(&mut self, ready: bool) {
        self.frames.set_host_maps(ready);
    }

    /// Shows what the display has to show, `size` pixels large, and has `camera` draw it if it is new.
    /// Without power, without a frame and without a picture the screen is dark.
    ///
    /// `now` is any clock that goes on while the flight stands still.
    pub fn draw<C: Camera<Error = E>>(
        &mut self,
        shown: (Option<Screen<'_>>, &Layers),
        size: [u32; 2],
        now: Duration,
        camera: &mut C,
    ) {
        self.draw_with_weather(shown, None, size, now, camera);
    }

    /// Same as [`Self::draw`], forwarding optional FIS-B data-link `weather` overlays to the map renderer.
    pub fn draw_with_weather<C: Camera<Error = E>>(
        &mut self,
        (screen, layers): (Option<Screen<'_>>, &Layers),
        weather: Option<&Weather>,
        size: [u32; 2],
        now: Duration,
        camera: &mut C,
    ) {
        let offer = self.frames.offer_with_weather(screen, layers, weather);
        self.screen.look(offer, size, now);
        let went = self.screen.draw(camera);
        if let (Some(Went::Failed { news: true }), Some(why)) = (went, self.screen.failure()) {
            error!(error = why as &dyn Error, "{} is dark", self.frames.name);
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
