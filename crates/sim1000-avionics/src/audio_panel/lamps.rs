// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The lamps of the panel and its bar, as they are lit after a step.
//!
//! A lamp beside a key is called as the key is. The lamp of the wireless device is not here, since there is none yet.

use core::time::Duration;

use avionics_base::time::Time;
use avionics_systems::lamps::{Lamps, flashes};

use super::knob::segments;
use super::{AudioPanel, Extra, Input, Position, Source, is_on};
use crate::radios::Which;

/// A lamp that flashes is lit for the first half of this time and dark for the other. Basis: assumed, requirement
/// CNS-213; everything that flashes on the displays does so.
const PERIOD: Duration = Duration::from_secs(1);

/// A lamp of the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lamp {
    /// The crew talks on this radio.
    Talk(Which),
    /// This radio to talk with is heard.
    HearCom(Which),
    /// This radio to navigate by is heard.
    HearNav(Which),
    /// The intercom is on at this place.
    Intercom(Position),
    /// This is heard.
    Extra(Extra),
    /// The speaker is on.
    Speaker,
    /// The crew talks to the passengers. It stands beside the key of the speaker.
    Address,
    /// The marker beacons are heard.
    Marker,
    /// Their receiver hears farther.
    Sensitivity,
    /// The recorder plays.
    Play,
    /// The squelch of the intercom is set by hand.
    ManualSquelch,
    /// The knob sets a volume. It stands beside the knob.
    Volume,
    /// The knob sets the squelch. It stands beside the knob.
    Squelch,
}

/// The number of lamps.
pub const COUNT: usize = Lamp::ALL.len();

impl Lamp {
    /// Each of them, down the left keys, down the right ones, and at last those beside the knob.
    pub const ALL: [Self; 20] = [
        Self::Talk(Which::First),
        Self::Talk(Which::Second),
        Self::Intercom(Position::Pilot),
        Self::Intercom(Position::Copilot),
        Self::Intercom(Position::Passengers),
        Self::Speaker,
        Self::Marker,
        Self::Play,
        Self::HearCom(Which::First),
        Self::HearCom(Which::Second),
        Self::HearNav(Which::First),
        Self::HearNav(Which::Second),
        Self::Extra(Extra::Telephone),
        Self::Extra(Extra::Music1),
        Self::Extra(Extra::Music2),
        Self::Address,
        Self::Sensitivity,
        Self::ManualSquelch,
        Self::Volume,
        Self::Squelch,
    ];

    /// The lamp beside the key of a source that the cursor can mark.
    const fn of(source: Source) -> Self {
        match source {
            Source::Intercom(position) => Self::Intercom(position),
            Source::Speaker => Self::Speaker,
            Source::Marker => Self::Marker,
            Source::Com(which) => Self::HearCom(which),
            Source::Nav(which) => Self::HearNav(which),
            Source::Extra(extra) => Self::Extra(extra),
        }
    }
}

/// The colour of a lamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Colour {
    /// White.
    White,
    /// Blue: something wireless, or who hears what is given out.
    Blue,
}

/// How a lamp is lit that is not dark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Light {
    /// Its colour.
    pub colour: Colour,
    /// It goes on and off.
    pub flashes: bool,
}

impl Light {
    const WHITE: Self = Self {
        colour: Colour::White,
        flashes: false,
    };
    const BLUE: Self = Self {
        colour: Colour::Blue,
        flashes: false,
    };

    const fn flashing(self) -> Self {
        Self {
            flashes: true,
            ..self
        }
    }
}

impl AudioPanel {
    /// How this lamp is lit. None: it is dark.
    #[must_use]
    pub fn light(&self, lamp: Lamp) -> Option<Light> {
        if !self.works {
            return None;
        }
        let given_out = self.knob.given_out();
        match (lamp, given_out) {
            (Lamp::Extra(extra), Some((given, _))) if extra == given => {
                return Some(Light::BLUE.flashing());
            }
            (Lamp::Intercom(position), Some((_, [pilot, copilot, passengers]))) => {
                let hears = match position {
                    Position::Pilot => pilot,
                    Position::Copilot => copilot,
                    Position::Passengers => passengers,
                };
                return hears.then_some(Light::BLUE);
            }
            _ => {}
        }
        let is_marked = self.knob.cursor().map(Lamp::of) == Some(lamp);
        if is_marked {
            return Some(Light::WHITE.flashing());
        }
        self.steady(lamp).map(|light| {
            if self.is_talked_with(lamp) {
                light.flashing()
            } else {
                light
            }
        })
    }

    /// How it is lit but for the cursor and the keys for talking.
    fn steady(&self, lamp: Lamp) -> Option<Light> {
        let is_lit = match lamp {
            Lamp::Talk(which) => is_on(self.talks_on(), which),
            Lamp::HearCom(which) => self.talking.hears(which),
            Lamp::HearNav(which) => is_on(self.navs, which),
            Lamp::Intercom(position) => self.has_intercom(position),
            Lamp::Extra(extra) => {
                return match self.input(extra) {
                    Input::Off => None,
                    Input::Wire => Some(Light::WHITE),
                    Input::Wireless => Some(Light::BLUE),
                };
            }
            Lamp::Speaker => self.speaker,
            Lamp::Address => self.address,
            Lamp::Marker => self.marker.is_chosen(),
            Lamp::Sensitivity => self.is_sensitive,
            Lamp::Play => self.recorder.plays(),
            Lamp::ManualSquelch => self.knob.has_manual_squelch(),
            Lamp::Volume => !self.knob.sets_squelch(),
            Lamp::Squelch => self.knob.sets_squelch(),
        };
        is_lit.then_some(Light::WHITE)
    }

    /// Whether the lamp tells that somebody talks where it stands. It does so for as long as the key is held, also
    /// when the radio has stopped.
    fn is_talked_with(&self, lamp: Lamp) -> bool {
        match lamp {
            Lamp::Talk(which) => {
                self.is_held_to_talk(which) || self.talking.says_it_transmits(which)
            }
            Lamp::Address => [super::Seat::Pilot, super::Seat::Copilot]
                .into_iter()
                .any(|seat| self.addresses(seat)),
            _ => false,
        }
    }

    /// Whether the intercom is on at this place.
    #[must_use]
    pub const fn has_intercom(&self, position: Position) -> bool {
        let [pilot, copilot, passengers] = self.intercom;
        match position {
            Position::Pilot => pilot,
            Position::Copilot => copilot,
            Position::Passengers => passengers,
        }
    }

    /// Where this comes from.
    #[must_use]
    pub const fn input(&self, extra: Extra) -> Input {
        let [telephone, first, second] = self.extras;
        match extra {
            Extra::Telephone => telephone,
            Extra::Music1 => first,
            Extra::Music2 => second,
        }
    }

    /// The lamps that give light after the last step, with this share of their full brightness. One that flashes is
    /// there half of the time. [`light`](Self::light) has the colours.
    #[must_use]
    pub fn lamps(&self, brightness: f32) -> Lamps<Lamp, COUNT> {
        let so_long = self.now.since(Time::START).unwrap_or_default();
        let is_bright = flashes(so_long, PERIOD);
        let is_lit = |lamp| {
            self.light(lamp)
                .is_some_and(|light| is_bright || !light.flashes)
        };
        Lamps::new(Lamp::ALL, is_lit, brightness)
    }

    /// What the bar shows: the volume of the source that is marked, or the squelch, in percent. None: the panel is
    /// dark, or a radio does not tell its volume.
    #[must_use]
    pub fn level(&self) -> Option<u8> {
        self.works.then(|| self.knob.level())?
    }

    /// How many of the eight segments of the bar are lit.
    #[must_use]
    pub fn segments(&self) -> u8 {
        self.level().map_or(0, segments)
    }
}
