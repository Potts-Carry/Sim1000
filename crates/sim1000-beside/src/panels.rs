// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The hardware display units whose keys and knobs work this deck.

use std::sync::Arc;

use cockpit_link::{Control, Movement, Place};
use panel_link::is_audio;
use panel_serial::{News, SPEED, Units, UnitsError, Wanted, What};
use sim1000_avionics::deck::Hand;
use sim1000_avionics::softkeys::Display;
use tracing::{debug, info, warn};

use crate::arguments::Arguments;

/// Which units are to be heard, by the command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelPorts {
    /// The port of the unit on the left. If neither is named, all units are heard that are known by their USB
    /// numbers, and take their places as [`Seats`] says.
    pub left: Option<String>,
    /// The port of the unit on the right.
    pub right: Option<String>,
    /// The bits in a second that the units send.
    pub speed: u32,
}

impl Default for PanelPorts {
    fn default() -> Self {
        Self {
            left: None,
            right: None,
            speed: SPEED,
        }
    }
}

/// Whether the first unit is the one on the right: only that display has a screen of its own. `shown` says which have,
/// from the left.
fn begins_right(shown: [bool; 2]) -> bool {
    shown == [false, true]
}

impl PanelPorts {
    /// The display of a unit that is the only one. None if both ports are named: which of the two is there only its
    /// place can tell. `shown` says which displays have a screen of their own, from the left.
    #[must_use]
    pub fn lone(&self, shown: [bool; 2]) -> Option<Display> {
        let is_right = match (&self.left, &self.right) {
            (None, None) => begins_right(shown),
            (left, right) if left.is_some() && right.is_some() => return None,
            (left, _) => left.is_none(),
        };
        Some(if is_right {
            Display::MultiFunction
        } else {
            Display::Flight
        })
    }
}

/// The places of the displays, from the left.
const PLACES: [Place; 2] = [Place::LEFT, Place::RIGHT];

/// So many lines that cannot be read mean that the speed is wrong. Basis: assumed.
const GARBLED: u32 = 5;

/// What came of a unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Did {
    /// A hand did this on it.
    Moved(Hand),
    /// The one with this display is gone, and with it the hands on its keys.
    Left(Display),
}

/// The hardware units, if there are to be any.
#[derive(Debug, Default)]
pub(crate) struct Panels {
    units: Option<Units>,
    seats: Seats,
}

impl Panels {
    /// Begins to hear the units that the command line wants.
    pub(crate) fn listen(arguments: &Arguments) -> Result<Self, UnitsError> {
        let Some(ports) = arguments.panels.clone() else {
            return Ok(Self::default());
        };
        let named = [ports.left, ports.right];
        let wanted = Wanted {
            ports: named.iter().flatten().cloned().collect(),
            speed: ports.speed,
        };
        info!("listens for hardware display units, now and whenever one is plugged in");
        Ok(Self {
            units: Some(Units::listen(wanted)?),
            seats: Seats::new(named, arguments.windows),
        })
    }

    /// What came of them since the last call, the first of it first.
    pub(crate) fn did(&mut self) -> Vec<Did> {
        let Self { units, seats } = self;
        let news = units.iter().flat_map(Units::news);
        news.filter_map(|news| seats.hear(&news)).collect()
    }
}

/// Which unit is on the left and which on the right.
///
/// Two units of the same make say nothing that tells one from the other. So the crew does: the first unit on which a
/// hand moves something is the one on the left, and the next one the one on the right. If only the display on the right
/// has a screen, the first unit is that one. A unit whose plug was pulled gives its place up, and with it back, it takes
/// the one that is free.
#[derive(Debug, Default)]
struct Seats {
    /// The ports of the units that have a place, from the left.
    taken: [Option<Arc<str>>; 2],
    /// The first unit is the one on the right.
    begins_right: bool,
    /// The command line has given the places, and nobody else does.
    is_named: bool,
    /// The controls that did nothing, so that each is told of once.
    idle: Vec<Control>,
    /// How many lines nobody could read.
    garbled: u32,
}

impl Seats {
    fn new(named: [Option<String>; 2], shown: [bool; 2]) -> Self {
        let taken = named.map(|port| port.map(Into::into));
        Self {
            is_named: taken.iter().any(Option::is_some),
            begins_right: begins_right(shown),
            taken,
            idle: Vec::new(),
            garbled: 0,
        }
    }

    /// What the news mean for the deck.
    fn hear(&mut self, News { port, what, .. }: &News) -> Option<Did> {
        match what {
            What::Came if self.is_named || self.taken.iter().any(Option::is_some) => {
                info!(%port, "a hardware display unit is there");
            }
            What::Came => {
                let first = if self.begins_right { "right" } else { "left" };
                info!(
                    %port,
                    "a hardware display unit is there: press any key first on the one that is to be on the {first}"
                );
            }
            What::Refused(why) => warn!(%port, why, "a hardware display unit cannot be opened yet"),
            What::Moved(control, movement) => {
                return self.moved(port, *control, *movement).map(Did::Moved);
            }
            What::Unknown(line) => warn!(%port, line, "nobody knows what this key or knob is"),
            What::Garbled if self.is_too_much() => warn!(
                %port,
                "a hardware display unit sends what cannot be read; `panel-keys --speed` finds the speed for --panel-speed"
            ),
            What::Garbled => debug!(%port, "a line that cannot be read"),
            What::Gone(why) => {
                let why = why.as_deref().unwrap_or("it was closed");
                warn!(%port, why, "a hardware display unit is gone");
                let mut seats = self.taken.iter_mut().zip(Display::ALL);
                let (seat, display) = seats.find(|(taken, _)| taken.as_ref() == Some(port))?;
                if !self.is_named {
                    *seat = None;
                }
                return Some(Did::Left(display));
            }
            What::Bytes(_) | What::Line(_) => {}
        }
        None
    }

    /// Counts one more line that cannot be read, and says once that these are too many. The first can be the rest of
    /// one that began before the port was open.
    const fn is_too_much(&mut self) -> bool {
        self.garbled = self.garbled.saturating_add(1);
        self.garbled == GARBLED
    }

    fn moved(&mut self, port: &Arc<str>, control: Control, movement: Movement) -> Option<Hand> {
        let place = if is_audio(control) {
            Place::AUDIO
        } else {
            self.place(port)?
        };
        let moved = cockpit_link::Hand {
            place,
            control,
            movement,
        };
        let hand = sim1000_cockpit::hand(&moved);
        // A softkey does nothing either when it is let go, but does when it is pressed.
        let is_idle = hand.is_none() && movement != Movement::Release;
        if is_idle && !self.idle.contains(&control) {
            self.idle.push(control);
            info!(?control, "does nothing on this deck yet");
        }
        hand
    }

    /// Where the unit at this port is. The movement that gives the first unit its place does nothing else: whoever made it
    /// may have wanted only that.
    fn place(&mut self, port: &Arc<str>) -> Option<Place> {
        let its = self
            .taken
            .iter()
            .position(|taken| taken.as_ref() == Some(port));
        if let Some(its) = its {
            return PLACES.get(its).copied();
        }
        let is_first = self.taken.iter().all(Option::is_none);
        let mut seats: Vec<_> = self.taken.iter_mut().zip(PLACES).collect();
        if self.begins_right {
            seats.reverse();
        }
        let free = seats.into_iter().find(|(taken, _)| taken.is_none());
        let (seat, place) = free?;
        if self.is_named {
            return None;
        }
        *seat = Some(Arc::clone(port));
        info!(%port, side = side(place), "a hardware display unit has its place");
        (!is_first).then_some(place)
    }
}

/// The word for a place of a display.
fn side(place: Place) -> &'static str {
    if place == Place::LEFT {
        "left"
    } else {
        "right"
    }
}

#[cfg(test)]
mod tests;
