// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The screens of the drawn cockpit.

use std::any::Any;

use avionics_screens::CockpitDisplay;
use sim_avionics_bay::InstalledAvionics;
use sim_avionics_panel::{AvionicsPanel, CockpitScreen, Finger, PanelFrame, ScreenPlace, Unit};
use sim_glass_screen::Offer;
use sim_render::OverlayQuad;
use sim1000::FaceError;
use sim1000_avionics::map::Layers;
use sim1000_avionics::softkeys::Display;
use sim1000_cockpit::Frames;

use crate::Set;

mod maps;
use maps::PanelMapsState;

/// What the model of the cockpit calls the display in front of the pilot.
pub(crate) const FLIGHT: &str = "flight_display";
/// What it calls the one in the middle.
pub(crate) const MULTI_FUNCTION: &str = "multi_function_display";

/// Draws a [`Set`] on the screens of the cockpit. It keeps nothing of the flight.
pub struct Panel {
    flight: Screen,
    multi_function: Screen,
    maps: PanelMapsState,
    /// The aircraft flown has a set. Without one the screens are dark.
    is_aboard: bool,
}

/// One of the displays, on its screen.
struct Screen {
    frames: Frames,
    display: CockpitDisplay,
}

/// What the simulator draws with.
type Gpu<'a> = (&'a wgpu::Device, &'a wgpu::Queue);

impl Screen {
    fn new(which: Display, name: &'static str) -> Result<Self, FaceError> {
        Ok(Self {
            frames: Frames::new(which)?,
            display: CockpitDisplay::new(name),
        })
    }
}

impl Panel {
    /// A panel whose screens are dark. There is none when the displays cannot be drawn at all.
    pub fn new() -> Result<Self, FaceError> {
        Ok(Self {
            flight: Screen::new(Display::Flight, FLIGHT)?,
            multi_function: Screen::new(Display::MultiFunction, MULTI_FUNCTION)?,
            maps: PanelMapsState::new(),
            is_aboard: false,
        })
    }

    /// Each display with what `set` has for it, the flight display first. Without a set there is nothing.
    fn offers(&mut self, set: Option<&Set>) -> [(&mut CockpitDisplay, Option<Offer>); 2] {
        let deck = set.map(Set::deck);
        let layers = set.map_or(&Layers::NONE, Set::layers);
        let weather = set.and_then(Set::weather);
        let [flight, multi_function] =
            Display::ALL.map(|which| deck.and_then(|deck| deck.screen(which)));
        let (left, right) = (&mut self.flight, &mut self.multi_function);
        [
            (
                &mut left.display,
                left.frames.offer_with_weather(flight, layers, weather),
            ),
            (
                &mut right.display,
                right
                    .frames
                    .offer_with_weather(multi_function, layers, weather),
            ),
        ]
    }

    /// Shows what `set` has on the screens among `places`. A display without a screen is dark, and so is
    /// every one without a set.
    fn show(&mut self, gpu: Gpu<'_>, set: Option<&Set>, places: &[ScreenPlace]) {
        self.is_aboard = set.is_some();
        let host_maps = self.maps.is_ready();
        let host_terrain = set
            .and_then(|s| s.deck().flight_display())
            .and_then(|run| {
                let svt = &run.unit.shown().over_ground.svt;
                svt.lat_deg.zip(svt.lon_deg)
            })
            .is_some_and(|(lat, lon)| self.maps.shows_ground_from(lat, lon));
        self.flight.frames.set_host_maps(host_maps);
        self.flight.frames.set_host_terrain(host_terrain);
        self.multi_function.frames.set_host_maps(host_maps);
        self.multi_function.frames.set_host_terrain(host_terrain);
        let [(_, left_offer), (_, right_offer)] = self.offers(set);
        let offered = [(FLIGHT, &left_offer), (MULTI_FUNCTION, &right_offer)];
        let pictures = self.maps.draw_offers(places, &offered);
        self.flight.display.show(gpu, places, left_offer, &pictures);
        self.multi_function
            .display
            .show(gpu, places, right_offer, &pictures);
    }
}

impl AvionicsPanel for Panel {
    fn attend(&mut self, unit: Option<Unit<'_>>) {
        self.is_aboard = unit.is_some();
    }

    fn draw(&mut self, avionics: &dyn InstalledAvionics, frame: &PanelFrame<'_>) {
        self.maps.prepare(frame);
        let set: Option<&Set> = (avionics as &dyn Any).downcast_ref();
        let gpu = (frame.device, frame.queue);
        self.show(gpu, set, &frame.cockpit_screens());
    }

    fn drop_maps(&mut self) {
        self.maps.drop_maps();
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
