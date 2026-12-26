// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A set of these avionics that has power.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use avionics_base::step::{EventNumber, Events, HandedOver, Happening, Of};
use avionics_base::time::Time;
use avionics_simulate::{Sensed, Sensors};
use sim1000_avionics::deck::{Deck, DeckError, Hand};
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;
use sim1000_cockpit::variation;
use tracing::{error, info};

/// So many hands count in one step, and the rest is lost. Basis: assumed.
const MOST_HANDS: usize = 64;

/// A set of these avionics that has power. A copy goes on from the same moment.
#[derive(Clone)]
pub struct Set {
    /// It is large, and a set is handed about.
    deck: Box<Deck>,
    /// The sensors, with what each of them said last. When a flight is taken back, the copy that goes on
    /// has what they had said by then, so the event need not be told to them.
    sensors: Sensors,
    /// What the crew has done since the last step.
    hands: Vec<Hand>,
    /// The instant of its last step.
    now: Time,
    /// The last event that the deck has heard of.
    heard: EventNumber,
    shared: Rc<Shared>,
}

/// What a set and all copies of it have in common. A flight that is taken back does not take it back.
struct Shared {
    /// The instant of the last step that any of them took.
    last: Cell<Time>,
    events: Cell<Events>,
    /// The log has been told that a step went wrong, and none has gone well since.
    told: Cell<bool>,
    /// How long the engine has been in service, by the last step that any of them took. The next set of the
    /// same maker goes on from here.
    in_service: Rc<Cell<Duration>>,
}

impl Set {
    /// A set that has just got its power, with these `sensors`, in an aircraft whose engine has been
    /// `in_service` for so long.
    pub(crate) fn with(sensors: Sensors, in_service: Rc<Cell<Duration>>) -> Self {
        Self {
            deck: Box::new(Deck::with_engine(in_service.get()).with_variation(variation())),
            sensors,
            hands: Vec::new(),
            now: Time::START,
            heard: Events::new().last(),
            shared: Rc::new(Shared {
                last: Cell::default(),
                events: Cell::default(),
                told: Cell::default(),
                in_service,
            }),
        }
    }

    pub(crate) const fn deck(&self) -> &Deck {
        &self.deck
    }

    pub(crate) const fn sensors_mut(&mut self) -> &mut Sensors {
        &mut self.sensors
    }

    /// Works a knob of the flight display with the next step.
    pub(crate) fn work(&mut self, act: Act) {
        if self.hands.len() < MOST_HANDS {
            self.hands.push(Hand {
                on: Display::Flight,
                act,
            });
        }
    }

    /// Goes on to `now`, by the clock of the flight, with what is `sensed` then. When the last step of
    /// this set is not the last that it or a copy of it took, the flight has been taken back, and the
    /// deck hears of it first.
    ///
    /// After a step that is refused the count of steps stands still, so the simulator makes the screens
    /// dark.
    pub(crate) fn go_on(&mut self, now: Time, sensed: &Sensed) {
        let went = self.look_back().and_then(|()| {
            let readings = sensed.readings();
            let handed = HandedOver::new(self.heard, &readings);
            let hands = std::mem::take(&mut self.hands);
            let step = self.deck.step(now, handed, &hands);
            // A step that was not taken asks for nothing.
            if !matches!(step, Err(DeckError::Step(_) | DeckError::HandedOver(_))) {
                self.hand_on();
            }
            step
        });
        self.now = now;
        self.shared.last.set(now);
        self.shared.in_service.set(self.deck.engine_in_service());
        let had_trouble = self.shared.told.replace(went.is_err());
        if let (Err(why), false) = (went, had_trouble) {
            error!(%why, "the avionics missed a step or a part of it");
        }
    }

    /// Hands on what the deck asks of its radios and its transponder, once.
    fn hand_on(&mut self) {
        for tune in self.deck.asks() {
            crate::sensed::tune(&mut self.sensors, &tune);
        }
        let Some(squawk) = self.deck.squawks() else {
            return;
        };
        if let Err(why) = self.sensors.squawk(&squawk) {
            error!(%why, "the transponder is not set");
        }
    }

    fn look_back(&mut self) -> Result<(), DeckError> {
        if self.shared.last.get() == self.now {
            return Ok(());
        }
        let mut events = self.shared.events.take();
        let event = events.happen(self.now, Of::Deck, Happening::Rewind);
        self.heard = events.last();
        self.shared.events.set(events);
        info!(at_us = self.now.micros(), "the flight was taken back");
        Ok(self.deck.hear(&event)?)
    }
}

#[cfg(test)]
pub(crate) mod tests;
