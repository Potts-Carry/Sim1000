// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Who hears what: from the state of the panel and a sound to how loud that is at each place and in each ear.
//!
//! The panel has no sounds itself. Whoever mixes them asks [`AudioPanel::heard`] for each one that sounds now, and
//! adds up what comes out. A level is a share of the full loudness.
//!
//! Not here yet: telephone and music that go quiet while something else is heard, and the voice that tells which
//! ear is which.

use super::{AudioPanel, Extra, Input, Position, Seat, Source, is_on};
use crate::radios::Which;

/// What sounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sound {
    /// What this radio to talk with receives. Its volume is its own, and so is not in the level.
    Com(Which),
    /// The identifier or the voice that this radio to navigate by receives, with its own volume as well.
    Nav(Which),
    /// The marker beacon that is received.
    Marker,
    /// The aircraft calls the crew.
    Alert(Alert),
    /// Somebody talks here, loud enough for the [squelch](AudioPanel::squelch).
    Voice(Position),
    /// The recorder plays.
    Recording,
    /// Something that has nothing to do with the flight.
    Extra(Extra),
}

/// Who calls the crew. The speaker cannot be switched off for some of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Alert {
    /// The autopilot.
    Autopilot,
    /// The traffic system.
    Traffic,
    /// That for the altitude.
    Altitude,
    /// Anything else.
    Other,
}

/// What is not the same in each aircraft with such a panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wiring {
    /// The copilot hears the radios and the alerts also while the intercom is off there.
    pub copilot_is_never_cut_off: bool,
    /// The passengers hear the alerts together with the radios.
    pub passengers_hear_alerts: bool,
}

/// What a pilot wears, and how the crew has set it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Headset {
    /// Two radios that are heard together come from two sides.
    pub is_3d: bool,
    /// The sides are swapped.
    pub is_swapped: bool,
    /// It has one channel, and both ears hear what is for the left one.
    pub is_mono: bool,
}

/// How loud something is in each ear.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Ears {
    /// In the left one.
    pub left: f32,
    /// In the right one.
    pub right: f32,
}

/// How loud something is at each place.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Heard {
    /// In the headset of the pilot.
    pub pilot: Ears,
    /// In that of the copilot.
    pub copilot: Ears,
    /// In those of the passengers.
    pub passengers: Ears,
    /// From the speaker in the cabin.
    pub speaker: f32,
}

const FULL: f32 = 1.0;
/// How loud a radio that comes from one side is in the other ear. Basis: assumed, requirement CNS-216.
const FARTHER: f32 = 0.5;

const fn both(level: f32) -> Ears {
    Ears {
        left: level,
        right: level,
    }
}

impl AudioPanel {
    /// How loud this is at each place, in an aircraft with this wiring and with these headsets of the pilot and of
    /// the copilot.
    #[must_use]
    pub fn heard(&self, sound: Sound, wiring: Wiring, headsets: [Headset; 2]) -> Heard {
        if !self.works {
            let is_wired = sound == Sound::Com(Which::First);
            return Heard {
                pilot: both(if is_wired { FULL } else { 0.0 }),
                ..Heard::default()
            };
        }
        let [pilot, copilot] = headsets;
        let at = |position| self.loudness(sound, position, wiring);
        Heard {
            pilot: self.ears(sound, at(Position::Pilot), pilot),
            copilot: self.ears(sound, at(Position::Copilot), copilot),
            passengers: both(at(Position::Passengers)),
            speaker: self.on_the_speaker(sound),
        }
    }

    /// How loud this is in the headsets here.
    fn loudness(&self, sound: Sound, at: Position, wiring: Wiring) -> f32 {
        let is_heard = match sound {
            Sound::Voice(from) => self.hears_voice(at, from),
            Sound::Extra(extra) => self.is_given(extra, at),
            Sound::Alert(_) if at == Position::Passengers && !wiring.passengers_hear_alerts => {
                false
            }
            _ => self.hears_the_aircraft(at, wiring) && self.is_selected(sound),
        };
        if !is_heard {
            return 0.0;
        }
        match sound {
            // Each place has its own volume for all who talk to it over the intercom.
            Sound::Voice(_) => self.share(Source::Intercom(at)),
            Sound::Marker => self.share(Source::Marker),
            Sound::Extra(extra) => self.share(Source::Extra(extra)),
            Sound::Com(_) | Sound::Nav(_) | Sound::Alert(_) | Sound::Recording => FULL,
        }
    }

    /// Whether somebody hears the radios and the alerts here.
    const fn hears_the_aircraft(&self, at: Position, wiring: Wiring) -> bool {
        match at {
            Position::Pilot => true,
            Position::Copilot => wiring.copilot_is_never_cut_off || self.has_intercom(at),
            Position::Passengers => self.has_intercom(at),
        }
    }

    /// Whether the crew listens to this at all.
    const fn is_selected(&self, sound: Sound) -> bool {
        match sound {
            Sound::Com(which) => self.talking.hears(which),
            Sound::Nav(which) => is_on(self.navs, which),
            Sound::Marker => self.marker.is_heard(),
            Sound::Recording => self.recorder.plays(),
            Sound::Alert(_) => true,
            Sound::Voice(_) | Sound::Extra(_) => false,
        }
    }

    /// Whether somebody here hears who talks there. The passengers always hear each other. The pilots hear
    /// themselves only while a radio or the passengers do.
    fn hears_voice(&self, at: Position, from: Position) -> bool {
        match (at, from) {
            (Position::Passengers, Position::Passengers) => true,
            (Position::Pilot, Position::Pilot) => self.is_on_air(Seat::Pilot),
            (Position::Copilot, Position::Copilot) => self.is_on_air(Seat::Copilot),
            _ => self.has_intercom(at) && self.has_intercom(from),
        }
    }

    /// Whether somebody at this seat talks on a radio or to the passengers now.
    fn is_on_air(&self, seat: Seat) -> bool {
        let is_talking = self.talking.is_talking(seat, self.now);
        self.addresses(seat) || (is_talking && self.talks_from(seat) != [false; 2])
    }

    /// Who hears this was given out, and the keys of the intercom do not change it.
    fn is_given(&self, extra: Extra, at: Position) -> bool {
        let [pilot, copilot, passengers] = self.knob.hearers(extra);
        let is_given = match at {
            Position::Pilot => pilot,
            Position::Copilot => copilot,
            Position::Passengers => passengers,
        };
        is_given && self.input(extra) != Input::Off
    }

    /// How loud this is from the speaker, which is quiet while somebody is on the air so that the microphones do not
    /// pick it up. A radio may say so of which nobody tells who holds the key.
    fn on_the_speaker(&self, sound: Sound) -> f32 {
        let mut seats = [Seat::Pilot, Seat::Copilot].into_iter();
        let is_quiet = self.talking.is_transmitting() || seats.any(|seat| self.is_on_air(seat));
        match sound {
            Sound::Alert(Alert::Autopilot | Alert::Traffic | Alert::Altitude) => FULL,
            Sound::Voice(Position::Pilot) if self.addresses(Seat::Pilot) => FULL,
            Sound::Voice(Position::Copilot) if self.addresses(Seat::Copilot) => FULL,
            Sound::Voice(_) | Sound::Extra(_) => 0.0,
            _ if is_quiet || !self.speaker || !self.is_selected(sound) => 0.0,
            Sound::Alert(Alert::Other) => FULL,
            Sound::Marker => self.share(Source::Speaker) * self.share(Source::Marker),
            Sound::Com(_) | Sound::Nav(_) | Sound::Recording => self.share(Source::Speaker),
        }
    }

    /// The ears in which this is heard with such a headset. Only radios to talk with come from a side, and only while
    /// both are heard.
    const fn ears(&self, sound: Sound, level: f32, headset: Headset) -> Ears {
        let is_left = match sound {
            Sound::Com(Which::First) => !headset.is_swapped,
            Sound::Com(Which::Second) => headset.is_swapped,
            _ => return both(level),
        };
        let farther = if headset.is_3d && self.talking.hears_both() {
            level * FARTHER
        } else {
            level
        };
        let (left, right) = if is_left {
            (level, farther)
        } else {
            (farther, level)
        };
        if headset.is_mono {
            both(left)
        } else {
            Ears { left, right }
        }
    }

    fn share(&self, source: Source) -> f32 {
        let percent = self.knob.volume(source).unwrap_or_default();
        f32::from(percent) / 100.0
    }
}
