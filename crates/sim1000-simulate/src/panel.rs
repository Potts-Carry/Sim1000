// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The screens of the drawn cockpit.

use std::any::Any;
use std::error::Error;
use std::time::{Duration, Instant};

use sim_avionics_bay::InstalledAvionics;
use sim_avionics_panel::{
    AvionicsPanel, CockpitScreen, Finger, PanelFrame, ScreenPicture, ScreenPlace, Unit,
};
use sim_glass_screen::{Camera, Shown};
use sim_render::OverlayQuad;
use sim1000::{FaceError, FlightFace, MultiFunctionFace};
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::softkeys::Display;
use sim1000_cockpit::{Due, Pictures};

use crate::Set;
use crate::glass::{Glass, GlassPictureError, Kept};

/// What the model of the cockpit calls the display in front of the pilot.
const FLIGHT: &str = "flight_display";
/// What it calls the one in the middle.
const MULTI_FUNCTION: &str = "multi_function_display";

/// Draws a [`Set`] on the screens of the cockpit. It keeps nothing of the flight.
pub struct Panel {
    screens: Screens<GlassPictureError>,
    /// The aircraft flown has a set. Without one the screens are dark.
    is_aboard: bool,
    /// One for each display, in the order of the screens: a camera keeps what it drew of a frame for the
    /// next one.
    kept: [Option<Kept>; 2],
    /// A clock that goes on while the flight stands still.
    since: Instant,
}

/// The two displays, which draw with cameras that fail with `E`.
struct Screens<E: Error + 'static> {
    flight: Pictures<FlightFace, E>,
    multi_function: Pictures<MultiFunctionFace, E>,
    /// The one that was drawn last while the other could wait.
    last: Display,
    /// Whether the flight display has all that one flies by. Nobody asks of a dark screen.
    primary: bool,
}

impl<E: Error + 'static> Screens<E> {
    fn new() -> Result<Self, FaceError> {
        Ok(Self {
            flight: Pictures::new()?,
            multi_function: Pictures::new()?,
            last: Display::MultiFunction,
            primary: false,
        })
    }

    /// Shows what `set` has on the screens among `places`, at `now`. A display without a screen is dark,
    /// and so is every one without a set.
    ///
    /// The simulator waits for every picture, and takes one new picture in each of its frames. So when both
    /// displays have a new one and an old one that can stand, they are drawn in turn, one in each frame.
    fn show<C: Camera<Error = E>>(
        &mut self,
        set: Option<&Set>,
        places: &[ScreenPlace],
        now: Duration,
        [for_flight, for_multi_function]: [&mut C; 2],
    ) {
        let size = |name| {
            let place = places.iter().find(|place| place.name == name);
            place.map(|place| place.size_px)
        };
        let deck = set.map(Set::deck);
        let flight = size(FLIGHT).zip(deck.and_then(|deck| deck.flight_display()));
        let is_primary = flight.is_some_and(|(_, running)| is_flown_by(running.unit.shown()));
        let (size_px, running) = flight.unzip();
        let flight = self.flight.look(running, size_px.unwrap_or_default(), now);
        let multi_function =
            size(MULTI_FUNCTION).zip(deck.and_then(|deck| deck.multi_function_display()));
        let (size_px, running) = multi_function.unzip();
        let size_px = size_px.unwrap_or_default();
        let multi_function = self.multi_function.look(running, size_px, now);

        let one_waits = (flight, multi_function) == (Due::Soon, Due::Soon);
        let waits = one_waits.then_some(self.last);
        if waits != Some(Display::Flight) {
            self.flight.draw_waiting(for_flight);
        }
        if waits != Some(Display::MultiFunction) {
            self.multi_function.draw_waiting(for_multi_function);
        }
        self.last = match (flight, multi_function, waits) {
            (_, _, Some(Display::Flight)) | (Due::Nothing, Due::Soon, _) => Display::MultiFunction,
            (_, _, Some(Display::MultiFunction)) | (Due::Soon, Due::Nothing, _) => Display::Flight,
            _ => self.last,
        };
        // The old picture has not yet what has just come, and may not have what one flies by.
        self.primary = is_primary && (waits != Some(Display::Flight) || self.primary);
    }

    fn cockpit_screens(&self) -> Vec<CockpitScreen<'_>> {
        let flight = cockpit_screen(FLIGHT, self.primary, self.flight.picture());
        let multi_function = cockpit_screen(MULTI_FUNCTION, false, self.multi_function.picture());
        flight.into_iter().chain(multi_function).collect()
    }
}

fn cockpit_screen<'a>(
    name: &'a str,
    primary: bool,
    picture: Shown<'a>,
) -> Option<CockpitScreen<'a>> {
    match picture {
        Shown::Dark => None,
        Shown::Picture {
            size,
            rgba,
            number,
            steps,
        } => Some(CockpitScreen {
            name,
            primary,
            steps,
            picture: ScreenPicture::Srgb {
                size_px: size,
                rgba,
                drawing: number,
            },
        }),
    }
}

/// Whether a flight display shows the attitude, the speed and the height to fly by. The simulator hides
/// its own instruments then.
fn is_flown_by(shown: &FlightDisplay) -> bool {
    shown.attitude.pitch.valid().is_some()
        && shown.attitude.bank.valid().is_some()
        && shown.airspeed.valid().is_some()
        && shown.altitude.valid().is_some()
}

impl Panel {
    /// A panel whose screens are dark. There is none when the displays cannot be drawn at all.
    pub fn new() -> Result<Self, FaceError> {
        Ok(Self {
            screens: Screens::new()?,
            is_aboard: false,
            kept: [None, None],
            since: Instant::now(),
        })
    }

    fn show(&mut self, set: Option<&Set>, places: &[ScreenPlace], frame: &PanelFrame<'_>) {
        let (device, queue) = (frame.device, frame.queue);
        let [flight, multi_function] = &mut self.kept;
        let mut flight = Glass {
            device,
            queue,
            kept: flight,
        };
        let mut multi_function = Glass {
            device,
            queue,
            kept: multi_function,
        };
        let cameras = [&mut flight, &mut multi_function];
        self.screens
            .show(set, places, self.since.elapsed(), cameras);
    }
}

impl AvionicsPanel for Panel {
    fn attend(&mut self, unit: Option<Unit<'_>>) {
        self.is_aboard = unit.is_some();
    }

    fn draw(&mut self, avionics: &dyn InstalledAvionics, frame: &PanelFrame<'_>) {
        let set: Option<&Set> = (avionics as &dyn Any).downcast_ref();
        self.is_aboard = set.is_some();
        self.show(set, &frame.cockpit_screens(), frame);
    }

    fn quads(&self) -> Vec<OverlayQuad<'_>> {
        Vec::new()
    }

    fn cockpit_screens(&self) -> Vec<CockpitScreen<'_>> {
        if self.is_aboard {
            self.screens.cockpit_screens()
        } else {
            Vec::new()
        }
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
