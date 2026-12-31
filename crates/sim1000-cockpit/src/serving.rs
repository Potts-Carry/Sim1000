// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The deck with its displays in the cockpit of the simulator.

use std::error::Error;
use std::net::SocketAddr;
use std::time::Duration;

use avionics_base::memory::List;
use avionics_base::step::{Events, Pacer};
use cockpit_link::{DeckGreeting, FromCockpit, Label, Place, Player, Power, Reason};
use cockpit_screen::{Cockpit, CockpitError, Heard, Server, Stamp};
use sim_glass_screen::{Camera, Shown};
use sim1000::FaceError;
use sim1000_avionics::audio_panel;
use sim1000_avionics::deck::{DeckError, Hand};
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;
use tracing::{info, warn};

use crate::instants::{self, Instants};
use crate::{Beside, Observation, Pictures, Turn, hand};

/// The pixels of a display when no cockpit asks for others: those of the original.
pub const OWN_SIZE: [u32; 2] = [1024, 768];

/// Why the deck cannot serve a cockpit.
#[derive(Debug, thiserror::Error)]
pub enum ServingError {
    /// Nobody can call it.
    #[error("no cockpit can call the deck")]
    Cockpit(#[from] CockpitError),
    /// Its displays cannot be drawn.
    #[error("the displays cannot be drawn")]
    Face(#[from] FaceError),
    /// Its name or its places do not go into the greeting.
    #[error("the deck cannot say what it is")]
    Greeting,
}

/// The deck, its two displays, and the way to the cockpit.
#[derive(Debug)]
pub struct Serving<O, C: Camera> {
    beside: Beside<O>,
    left: Pictures<C::Error>,
    right: Pictures<C::Error>,
    /// One for each display, from the left: a camera keeps what it drew of a frame for the next one.
    cameras: [C; 2],
    server: Server,
    instants: Instants,
    /// The keys of the audio panel that are held, each with the place of the cockpit in which it is. The panel is of
    /// neither place, so that a hand in each may hold the same key.
    audio_keys: Vec<(Place, audio_panel::Key)>,
    /// The last refusal that the log was told of. Who is refused calls again every second.
    refused: Option<(Place, Reason)>,
}

impl<O: Observation, C: Camera> Serving<O, C> {
    /// Waits for a cockpit at `address`, which only this computer can reach. The first of the `cameras` is
    /// for the display on the left. `bell` is called on another
    /// thread whenever there is something to [attend](Self::attend) to.
    pub fn new(
        address: SocketAddr,
        cameras: [C; 2],
        bell: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, ServingError> {
        let greeting = greeting().ok_or(ServingError::Greeting)?;
        Ok(Self {
            beside: Beside::new(),
            left: Pictures::new(Display::Flight)?,
            right: Pictures::new(Display::MultiFunction)?,
            cameras,
            server: Server::listen(address, greeting, bell)?,
            instants: Instants::default(),
            audio_keys: Vec::new(),
            refused: None,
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
                Heard::Said(place, FromCockpit::Hand(moved)) => {
                    if let Some(hand) = hand(&moved) {
                        self.note_audio(place, hand.act);
                        self.instants.hand(hand.on, &moved, Stamp::now());
                        self.beside.take(hand);
                    }
                }
                // The deck has no display yet that is worked by touch.
                Heard::Said(..) => {}
                // It has no use for the yoke yet either, and the greeting offers no place for one.
                Heard::Yoke(_) => {}
                Heard::Arrived(greeting) => {
                    info!(place = greeting.place.0, simulator = %greeting.simulator, "a cockpit calls");
                }
                Heard::Left(place) => {
                    info!(place = place.0, "a cockpit has gone");
                    self.leave(place);
                }
                Heard::Refused { greeting, reason } => {
                    let place = greeting.place;
                    if self.refused.replace((place, reason)) != Some((place, reason)) {
                        warn!(place = place.0, ?reason, "a cockpit was refused");
                    }
                }
                Heard::Unfit(error) => {
                    warn!(error = &error as &dyn Error, "a caller does not fit");
                }
            }
        }
        for (place, which) in PLACES {
            let cockpit = self.server.cockpit(place);
            let power = cockpit.map_or(Power::Unknown, |cockpit| cockpit.power);
            self.beside.supply(which, power);
            if cockpit.is_some_and(|cockpit| cockpit.paused) {
                self.beside.pause();
            }
        }
    }

    /// Notes which keys of the audio panel are held in the cockpit at `place`.
    fn note_audio(&mut self, place: Place, act: Act) {
        match act {
            Act::Audio(audio_panel::Hand::Press(key)) => {
                if !self.audio_keys.contains(&(place, key)) {
                    self.audio_keys.push((place, key));
                }
            }
            Act::Audio(audio_panel::Hand::Release(key)) => {
                self.audio_keys.retain(|held| *held != (place, key));
            }
            _ => {}
        }
    }

    /// Lets go of what was held in the cockpit at `place`, but for a key of the audio panel that is held in the other
    /// one as well.
    fn leave(&mut self, place: Place) {
        if let Some((_, which)) = PLACES.into_iter().find(|(known, _)| *known == place) {
            self.beside.leave(which);
        }
        let held = std::mem::take(&mut self.audio_keys).into_iter();
        let (gone, stay): (Vec<_>, Vec<_>) = held.partition(|(its, _)| *its == place);
        for (_, key) in gone {
            if stay.iter().all(|(_, held)| *held != key) {
                self.beside.take(Hand {
                    on: Display::Flight,
                    act: Act::Audio(audio_panel::Hand::GoneFrom(key)),
                });
            }
        }
        self.audio_keys = stay;
    }

    /// Goes on by one turn, as [`Beside::go_on`] does.
    pub fn go_on(
        &mut self,
        listen: impl FnOnce(&mut Pacer, &mut Events) -> Turn<O>,
    ) -> Result<(), DeckError> {
        let before = self.steps();
        self.beside.go_on(listen)?;
        for ((which, before), now) in Display::ALL.into_iter().zip(before).zip(self.steps()) {
            if now != before {
                self.instants.step(which, now, Stamp::now());
            }
        }
        Ok(())
    }

    /// How many steps each display has taken, from the left.
    fn steps(&self) -> [Option<u64>; 2] {
        Display::ALL.map(|which| self.beside.screen(which).map(|screen| screen.steps()))
    }

    /// Begins to note when a key is heard, the step after it is taken, and its picture is begun, read back
    /// and sent. It is for measuring how long the deck takes to answer.
    pub fn note_instants(&mut self) {
        self.instants.begin();
        // The server notes what it sends from the first question on. Asked for the first time after a picture,
        // it would not tell of that one.
        drop(self.server.sent());
    }

    /// The lines with those instants since the last call, for the log.
    pub fn instants(&mut self) -> Vec<String> {
        if self.instants.is_wanted() {
            for sent in self.server.sent() {
                self.instants.sent(&sent);
            }
        }
        self.instants.take()
    }

    /// Tells the flight display whether the host renders conformal 3D terrain behind SVT.
    pub fn set_host_terrain(&mut self, ready: bool) {
        self.left.set_host_terrain(ready);
        self.right.set_host_terrain(ready);
    }

    /// Tells both displays whether the host renders smooth topographic map tiles underneath maps.
    pub fn set_host_maps(&mut self, ready: bool) {
        self.left.set_host_maps(ready);
        self.right.set_host_maps(ready);
    }

    /// Shows what the displays have to show after the last step. This is to be called at least twice a
    /// second. `now` is any clock that goes on while the flight stands still.
    pub fn show(&mut self, now: Duration) {
        let [left, right] = [Place::LEFT, Place::RIGHT].map(|place| {
            let wants = self.server.cockpit(place).and_then(wanted);
            wants.unwrap_or(OWN_SIZE)
        });
        let is_paused = self.beside.is_paused();
        let [for_left, for_right] = &mut self.cameras;
        let weather = self.beside.weather();
        let (before, began) = (instants::number(&self.left.picture()), Stamp::now());
        let screen = self.beside.screen(Display::Flight);
        let shown = (screen, self.beside.layers());
        self.left
            .draw_with_weather(shown, weather, left, now, for_left);
        let shown = self.left.picture();
        self.instants
            .picture(Display::Flight, [began, Stamp::now()], before, &shown);
        self.server.show(Place::LEFT, self.left.shows(is_paused));
        let weather = self.beside.weather();
        let (before, began) = (instants::number(&self.right.picture()), Stamp::now());
        let screen = self.beside.screen(Display::MultiFunction);
        let shown = (screen, self.beside.layers());
        self.right
            .draw_with_weather(shown, weather, right, now, for_right);
        let shown = self.right.picture();
        self.instants.picture(
            Display::MultiFunction,
            [began, Stamp::now()],
            before,
            &shown,
        );
        self.server.show(Place::RIGHT, self.right.shows(is_paused));
    }

    /// What a display shows.
    #[must_use]
    pub fn picture(&self, which: Display) -> Shown<'_> {
        match which {
            Display::Flight => self.left.picture(),
            Display::MultiFunction => self.right.picture(),
        }
    }
}

/// Where the displays are in the cockpit.
const PLACES: [(Place, Display); 2] = [
    (Place::LEFT, Display::Flight),
    (Place::RIGHT, Display::MultiFunction),
];

fn wanted(cockpit: Cockpit) -> Option<[u32; 2]> {
    cockpit.wants.map(|size| size.map(u32::from))
}

/// What the deck says of itself.
fn greeting() -> Option<DeckGreeting> {
    let mut places = List::new();
    for (place, _) in PLACES {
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
