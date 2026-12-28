// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The screens of the drawn cockpit.

use std::any::Any;

use avionics_screens::CockpitDisplay;
use sim_avionics_bay::InstalledAvionics;
use sim_avionics_panel::{AvionicsPanel, CockpitScreen, Finger, PanelFrame, ScreenPlace, Unit};
use sim_glass_screen::Offer;
use sim_render::OverlayQuad;
use sim1000::{FaceError, FlightFace, MultiFunctionFace};
use sim1000_cockpit::{Face, Frames};

use crate::Set;

/// What the model of the cockpit calls the display in front of the pilot.
pub(crate) const FLIGHT: &str = "flight_display";
/// What it calls the one in the middle.
pub(crate) const MULTI_FUNCTION: &str = "multi_function_display";

/// Draws a [`Set`] on the screens of the cockpit. It keeps nothing of the flight.
pub struct Panel {
    flight: Screen<FlightFace>,
    multi_function: Screen<MultiFunctionFace>,
    /// The aircraft flown has a set. Without one the screens are dark.
    is_aboard: bool,
}

/// The display that `F` draws, on its screen.
struct Screen<F> {
    frames: Frames<F>,
    display: CockpitDisplay,
}

/// What the simulator draws with.
type Gpu<'a> = (&'a wgpu::Device, &'a wgpu::Queue);

impl<F: Face> Screen<F> {
    fn new(name: &'static str) -> Result<Self, FaceError> {
        Ok(Self {
            frames: Frames::new()?,
            display: CockpitDisplay::new(name),
        })
    }
}

impl Panel {
    /// A panel whose screens are dark. There is none when the displays cannot be drawn at all.
    pub fn new() -> Result<Self, FaceError> {
        Ok(Self {
            flight: Screen::new(FLIGHT)?,
            multi_function: Screen::new(MULTI_FUNCTION)?,
            is_aboard: false,
        })
    }

    /// Each display with what `set` has for it, the flight display first. Without a set there is nothing.
    fn offers(&mut self, set: Option<&Set>) -> [(&mut CockpitDisplay, Option<Offer>); 2] {
        let deck = set.map(Set::deck);
        let flight = deck.and_then(|deck| deck.flight_display());
        let multi_function = deck.and_then(|deck| deck.multi_function_display());
        let (left, right) = (&mut self.flight, &mut self.multi_function);
        [
            (&mut left.display, left.frames.offer(flight)),
            (&mut right.display, right.frames.offer(multi_function)),
        ]
    }

    /// Shows what `set` has on the screens among `places`. A display without a screen is dark, and so is
    /// every one without a set.
    fn show(&mut self, gpu: Gpu<'_>, set: Option<&Set>, places: &[ScreenPlace]) {
        self.is_aboard = set.is_some();
        for (display, offer) in self.offers(set) {
            // No page has a map yet.
            display.show(gpu, places, offer, &[]);
        }
    }
}

impl AvionicsPanel for Panel {
    fn attend(&mut self, unit: Option<Unit<'_>>) {
        self.is_aboard = unit.is_some();
    }

    fn draw(&mut self, avionics: &dyn InstalledAvionics, frame: &PanelFrame<'_>) {
        let set: Option<&Set> = (avionics as &dyn Any).downcast_ref();
        let gpu = (frame.device, frame.queue);
        self.show(gpu, set, &frame.cockpit_screens());
    }

    fn quads(&self) -> Vec<OverlayQuad<'_>> {
        Vec::new()
    }

    fn cockpit_screens(&self) -> Vec<CockpitScreen<'_>> {
        if !self.is_aboard {
            return Vec::new();
        }
        let screens = [
            self.flight.display.screen(),
            self.multi_function.display.screen(),
        ];
        screens.into_iter().flatten().collect()
    }

    fn touch(&mut self, _avionics: &mut dyn InstalledAvionics, _finger: Finger) -> bool {
        false
    }

    fn turn(&mut self, _: &mut dyn InstalledAvionics, _: [f64; 2], _: f64) -> bool {
        false
    }
}

#[cfg(test)]
mod tests;
