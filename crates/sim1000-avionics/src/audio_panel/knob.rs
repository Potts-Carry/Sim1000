// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The double knob of the panel: the volumes with their cursor, the squelch of the intercom, and the mode in which
//! the crew says who hears the telephone and the music.

use core::time::Duration;

use avionics_base::time::Time;

use super::{Extra, Key, Position, RadioVolume, RadioVolumes, of_extra, of_position};
use crate::radios::Which;
use crate::tuning::Kind;

/// The cursor goes when nobody has turned the knob for so long. Basis: assumed, requirement CNS-208; the guide says
/// a few seconds.
const CURSOR_STAYS: Duration = Duration::from_secs(5);
/// The mode ends after so long without a hand: CNS-179.
const MODE_STAYS: Duration = Duration::from_secs(10);
/// What a click changes, in percent. Basis: assumed, requirement CNS-208.
const CLICK: i8 = 5;
const FULL: u8 = 100;
const SEGMENTS: u16 = 8;

/// Something with a volume that the knob sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Source {
    /// What is heard at this place over the intercom.
    Intercom(Position),
    /// The speaker in the cabin.
    Speaker,
    /// The marker beacons.
    Marker,
    /// A radio to talk with. Its volume is the one that the displays show.
    Com(Which),
    /// A radio to navigate by. Its volume is the one that the displays show.
    Nav(Which),
    /// Something that has nothing to do with the flight.
    Extra(Extra),
}

/// The order in which the cursor goes over them: down the left keys and then down the right ones. Basis: assumed,
/// requirement CNS-208.
const ORDER: [Source; 12] = [
    Source::Intercom(Position::Pilot),
    Source::Intercom(Position::Copilot),
    Source::Intercom(Position::Passengers),
    Source::Speaker,
    Source::Marker,
    Source::Com(Which::First),
    Source::Com(Which::Second),
    Source::Nav(Which::First),
    Source::Nav(Which::Second),
    Source::Extra(Extra::Telephone),
    Source::Extra(Extra::Music1),
    Source::Extra(Extra::Music2),
];
const EXTRAS: [Extra; 3] = [Extra::Telephone, Extra::Music1, Extra::Music2];

/// What the knob is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Mode {
    /// Nothing is marked. The small ring then works on the place where the cursor begins.
    #[default]
    Rests,
    /// The cursor marks a source, and a hand was on the knob last at this instant.
    Cursor(Source, Time),
    /// The crew says who hears this, and a hand did something about it last at this instant.
    GivesOut(Extra, Time),
}

/// Percent for each source that the panel has the volume of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Volumes {
    intercom: [u8; 3],
    speaker: u8,
    marker: u8,
    extras: [u8; 3],
}

/// The knob and what it sets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Knob {
    mode: Mode,
    volumes: Volumes,
    /// Those of the radios as they were in the last step.
    radios: RadioVolumes,
    /// The crew sets the squelch of the intercom.
    has_manual_squelch: bool,
    /// The small ring sets that, and not a volume.
    sets_squelch: bool,
    squelch: u8,
    /// Who hears the telephone, the first and the second source of music.
    hearers: [[bool; 3]; 3],
}

impl Default for Knob {
    /// Half of every volume, an open squelch, and all hear everything. Basis: assumed, requirement CNS-211.
    fn default() -> Self {
        const HALF: u8 = 50;
        Self {
            mode: Mode::Rests,
            volumes: Volumes {
                intercom: [HALF; 3],
                speaker: HALF,
                marker: HALF,
                extras: [HALF; 3],
            },
            radios: [[None; 2]; 2],
            has_manual_squelch: false,
            sets_squelch: false,
            squelch: 0,
            hearers: [[true; 3]; 3],
        }
    }
}

/// The one of `all` that is so many clicks after `from`, around the end.
fn further<T: Copy + PartialEq>(all: &[T], from: T, clicks: i8) -> T {
    let count = i32::try_from(all.len()).unwrap_or(1);
    let at = all.iter().position(|one| *one == from).unwrap_or_default();
    let at = i32::try_from(at).unwrap_or_default();
    let to = at
        .saturating_add(i32::from(clicks))
        .checked_rem_euclid(count);
    let to = to.and_then(|to| usize::try_from(to).ok());
    to.and_then(|to| all.get(to)).copied().unwrap_or(from)
}

fn turned(percent: u8, clicks: i8) -> u8 {
    let by = i16::from(clicks).saturating_mul(i16::from(CLICK));
    let to = i16::from(percent).saturating_add(by);
    u8::try_from(to.clamp(0, i16::from(FULL))).unwrap_or(percent)
}

impl Volumes {
    /// None: the volume is that of a radio.
    const fn of(&mut self, source: Source) -> Option<&mut u8> {
        Some(match source {
            Source::Intercom(position) => of_position(&mut self.intercom, position),
            Source::Speaker => &mut self.speaker,
            Source::Marker => &mut self.marker,
            Source::Extra(extra) => of_extra(&mut self.extras, extra),
            Source::Com(_) | Source::Nav(_) => return None,
        })
    }
}

impl Knob {
    /// Turns the large ring. The first click only brings the cursor.
    pub(super) fn turn_large(&mut self, clicks: i8, now: Time) {
        self.mode = match self.mode {
            Mode::GivesOut(extra, _) => Mode::GivesOut(further(&EXTRAS, extra, clicks), now),
            Mode::Cursor(source, _) => Mode::Cursor(further(&ORDER, source, clicks), now),
            Mode::Rests if clicks == 0 => Mode::Rests,
            Mode::Rests => {
                let more = clicks.saturating_sub(clicks.signum());
                Mode::Cursor(
                    further(&ORDER, Source::Intercom(Position::Pilot), more),
                    now,
                )
            }
        };
    }

    /// Turns the small ring. It says what becomes of the volume of a radio.
    pub(super) fn turn_small(&mut self, clicks: i8, now: Time) -> Option<RadioVolume> {
        if let Mode::Cursor(_, at) | Mode::GivesOut(_, at) = &mut self.mode {
            *at = now;
        }
        if self.sets_squelch {
            self.squelch = turned(self.squelch, clicks);
            return None;
        }
        let source = self.source();
        if let Some(volume) = self.volumes.of(source) {
            *volume = turned(*volume, clicks);
            return None;
        }
        let (kind, which) = radio(source)?;
        let by = clicks.saturating_mul(CLICK);
        Some(RadioVolume { kind, which, by })
    }

    /// Pushes the knob. A cursor goes; without one the push goes over to the squelch and back while that is set by
    /// hand, and else begins or ends the mode in which something is given out.
    pub(super) const fn push(&mut self, now: Time) {
        self.mode = match self.mode {
            Mode::Cursor(..) | Mode::GivesOut(..) => Mode::Rests,
            Mode::Rests if self.has_manual_squelch => {
                self.sets_squelch = !self.sets_squelch;
                Mode::Rests
            }
            Mode::Rests => Mode::GivesOut(Extra::Telephone, now),
        };
    }

    pub(super) const fn turn_manual_squelch(&mut self) {
        self.has_manual_squelch = !self.has_manual_squelch;
        self.sets_squelch = false;
    }

    /// Whether this key says who hears what, which it does as long as the mode for that is on. Any other key ends
    /// the mode.
    pub(super) const fn gives_out(&mut self, key: Key, now: Time) -> bool {
        let Mode::GivesOut(extra, _) = self.mode else {
            return false;
        };
        match key {
            Key::Intercom(position) => {
                let hears = of_position(of_extra(&mut self.hearers, extra), position);
                *hears = !*hears;
                self.mode = Mode::GivesOut(extra, now);
                true
            }
            Key::Extra(other) => {
                self.mode = Mode::GivesOut(other, now);
                true
            }
            _ => {
                self.mode = Mode::Rests;
                false
            }
        }
    }

    /// Ends what has waited too long at `now`, and takes over the volumes of the radios.
    pub(super) fn finish(&mut self, radios: RadioVolumes, now: Time) {
        self.radios = radios;
        let (at, stays) = match self.mode {
            Mode::Rests => return,
            Mode::Cursor(_, at) => (at, CURSOR_STAYS),
            Mode::GivesOut(_, at) => (at, MODE_STAYS),
        };
        if now.since(at).is_none_or(|since| since >= stays) {
            self.leave();
        }
    }

    pub(super) const fn leave(&mut self) {
        self.mode = Mode::Rests;
    }

    /// What the small ring works on, but for the squelch.
    const fn source(&self) -> Source {
        match self.mode {
            Mode::Rests => Source::Intercom(Position::Pilot),
            Mode::Cursor(source, _) => source,
            Mode::GivesOut(extra, _) => Source::Extra(extra),
        }
    }

    /// The source that the cursor marks.
    pub(super) const fn cursor(&self) -> Option<Source> {
        match self.mode {
            Mode::Cursor(source, _) => Some(source),
            Mode::Rests | Mode::GivesOut(..) => None,
        }
    }

    /// What is given out, and who hears it, in the mode for that.
    pub(super) const fn given_out(&self) -> Option<(Extra, [bool; 3])> {
        match self.mode {
            Mode::GivesOut(extra, _) => Some((extra, self.hearers(extra))),
            Mode::Rests | Mode::Cursor(..) => None,
        }
    }

    /// Who hears this, from the pilot to the passengers.
    pub(super) const fn hearers(&self, extra: Extra) -> [bool; 3] {
        let [telephone, first, second] = self.hearers;
        match extra {
            Extra::Telephone => telephone,
            Extra::Music1 => first,
            Extra::Music2 => second,
        }
    }

    /// The volume of a source in percent. None: it is that of a radio which does not tell it.
    pub(super) fn volume(&self, source: Source) -> Option<u8> {
        let mut volumes = self.volumes;
        let its = volumes.of(source).map(|volume| *volume);
        its.or_else(|| {
            let (kind, which) = radio(source)?;
            let [com, nav] = self.radios;
            let [first, second] = match kind {
                Kind::Com => com,
                Kind::Nav => nav,
            };
            match which {
                Which::First => first,
                Which::Second => second,
            }
        })
    }

    /// What the small ring sets, in percent.
    pub(super) fn level(&self) -> Option<u8> {
        if self.sets_squelch {
            Some(self.squelch)
        } else {
            self.volume(self.source())
        }
    }

    pub(super) const fn has_manual_squelch(&self) -> bool {
        self.has_manual_squelch
    }

    pub(super) const fn sets_squelch(&self) -> bool {
        self.sets_squelch
    }

    /// How loud somebody has to talk to be heard over the intercom, in percent. None: the panel finds that out.
    pub(super) const fn squelch(&self) -> Option<u8> {
        if self.has_manual_squelch {
            Some(self.squelch)
        } else {
            None
        }
    }
}

const fn radio(source: Source) -> Option<(Kind, Which)> {
    match source {
        Source::Com(which) => Some((Kind::Com, which)),
        Source::Nav(which) => Some((Kind::Nav, which)),
        _ => None,
    }
}

/// How many segments of the bar are lit for this level. One that is not nothing lights the first.
pub(super) fn segments(percent: u8) -> u8 {
    let lit = u16::from(percent)
        .saturating_mul(SEGMENTS)
        .div_ceil(u16::from(FULL));
    u8::try_from(lit).unwrap_or_default()
}
