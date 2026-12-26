// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The deck with its displays in the cockpit of the simulator.

use std::error::Error;
use std::net::SocketAddr;
use std::time::Duration;

use avionics_base::memory::List;
use cockpit_link::{DeckGreeting, FromCockpit, Label, Place, Player, Power};
use cockpit_screen::{Cockpit, CockpitError, Heard, Server};
use sim_glass_screen::{Camera, Shown};
use sim1000::FaceError;
use tracing::{info, warn};

use crate::{Beside, Left, Observation, hand};

/// The pixels of the display on the left when no cockpit asks for others: those of the original.
pub const OWN_SIZE: [u32; 2] = [1024, 768];

/// Why the deck cannot serve a cockpit.
#[derive(Debug, thiserror::Error)]
pub enum ServingError {
    /// Nobody can call it.
    #[error("no cockpit can call the deck")]
    Cockpit(#[from] CockpitError),
    /// Its display cannot be drawn.
    #[error("the display on the left cannot be drawn")]
    Face(#[from] FaceError),
    /// Its name or its places do not go into the greeting.
    #[error("the deck cannot say what it is")]
    Greeting,
}

/// The deck, its display on the left, and the way to the cockpit.
#[derive(Debug)]
pub struct Serving<O, C: Camera> {
    beside: Beside<O>,
    left: Left<C::Error>,
    camera: C,
    server: Server,
}

impl<O: Observation, C: Camera> Serving<O, C> {
    /// Waits for a cockpit at `address`, which only this computer can reach. `bell` is called on another
    /// thread whenever there is something to [attend](Self::attend) to.
    pub fn new(
        address: SocketAddr,
        camera: C,
        bell: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, ServingError> {
        let greeting = greeting().ok_or(ServingError::Greeting)?;
        Ok(Self {
            beside: Beside::new(),
            left: Left::new()?,
            camera,
            server: Server::listen(address, greeting, bell)?,
        })
    }

    /// Where it waits.
    #[must_use]
    pub const fn address(&self) -> SocketAddr {
        self.server.address()
    }

    /// The deck beside the simulator, to be told what the sensors say.
    pub const fn beside(&mut self) -> &mut Beside<O> {
        &mut self.beside
    }

    /// Takes what the crew has done and what the cockpit says of itself. The next step goes by it, so this
    /// comes before the sensors.
    pub fn attend(&mut self) {
        for heard in self.server.heard() {
            match heard {
                Heard::Said(_, FromCockpit::Hand(moved)) => {
                    if let Some(hand) = hand(&moved) {
                        self.beside.take(hand);
                    }
                }
                // The deck has no display yet that is worked by touch.
                Heard::Said(..) => {}
                Heard::Arrived(greeting) => {
                    info!(place = greeting.place.0, simulator = %greeting.simulator, "a cockpit calls");
                }
                Heard::Left(place) => info!(place = place.0, "a cockpit has gone"),
                Heard::Refused { greeting, reason } => {
                    warn!(place = greeting.place.0, ?reason, "a cockpit was refused");
                }
                Heard::Unfit(error) => {
                    warn!(error = &error as &dyn Error, "a caller does not fit");
                }
            }
        }
        let cockpit = self.server.cockpit(Place::LEFT);
        self.beside
            .supply(cockpit.map_or(Power::Unknown, |cockpit| cockpit.power));
        if cockpit.is_some_and(|cockpit| cockpit.paused) {
            self.beside.pause();
        }
    }

    /// Shows what the display on the left has to show after the last step. This is to be called at least
    /// twice a second. `now` is any clock that goes on while the flight stands still.
    pub fn show(&mut self, now: Duration) {
        let wants = self.server.cockpit(Place::LEFT).and_then(wanted);
        let size = wants.unwrap_or(OWN_SIZE);
        let left = self.beside.left();
        self.left.draw(left, size, now, &mut self.camera);
        let shows = self.left.shows(self.beside.is_paused());
        self.server.show(Place::LEFT, shows);
    }

    /// What the display on the left shows.
    #[must_use]
    pub fn picture(&self) -> Shown<'_> {
        self.left.picture()
    }
}

fn wanted(cockpit: Cockpit) -> Option<[u32; 2]> {
    cockpit.wants.map(|size| size.map(u32::from))
}

/// What the deck says of itself. The display on the right has a place, so that its keys can be heard
/// before it has a picture.
fn greeting() -> Option<DeckGreeting> {
    let mut places = List::new();
    for place in [Place::LEFT, Place::RIGHT] {
        places.push(place).ok()?;
    }
    Some(DeckGreeting {
        player: Player::Elsewhere,
        deck: Label::new("Sim1000").ok()?,
        places,
    })
}

#[cfg(test)]
mod tests;
