// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The audio panel between the displays: who talks on which radio and what the crew listens to.
//!
//! It is a unit of its own with its own power, and works while both displays are dark. Its picture is its
//! [lamps](lamps) and the bar of the level, which are plain values here for whoever shows them.
//!
//! Not here yet: the test of the lamps when the power comes, the pairing with wireless devices and what their
//! lamp shows, and a way to the volume of a radio whose display is dark.

use core::time::Duration;

use avionics_base::readings::{Reading, Readings, UnitKind};
use avionics_base::time::Time;

use crate::flight_display::Marker;
use crate::radios::Which;
use crate::tuning::Kind;
use crate::unit::{marker, told};

pub mod hearing;
mod knob;
pub mod lamps;
mod marker_sound;
pub mod recorder;
mod talking;

use knob::Knob;
pub use knob::Source;
use marker_sound::MarkerSound;
use recorder::Recorder;
use talking::{Said, Talking};

/// The key of the speaker has to be held for so long until it does its other thing: CNS-035.
const HELD: Duration = Duration::from_secs(2);

/// Where somebody sits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Position {
    /// On the left in front.
    Pilot,
    /// On the right in front.
    Copilot,
    /// Behind them.
    Passengers,
}

impl Position {
    /// Each of them.
    pub const ALL: [Self; 3] = [Self::Pilot, Self::Copilot, Self::Passengers];
}

/// A seat with a key for talking on its yoke.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Seat {
    /// The left one.
    Pilot,
    /// The right one.
    Copilot,
}

/// Something to listen to that has nothing to do with the flight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Extra {
    /// The telephone.
    Telephone,
    /// The first source of music.
    Music1,
    /// The second one.
    Music2,
}

/// Where such a source comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Input {
    /// It is not listened to.
    #[default]
    Off,
    /// It comes over its wire.
    Wire,
    /// It comes from the wireless device, of which there is one.
    Wireless,
}

/// A key of the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    /// The microphones to this radio, and its receiver with them.
    Talk(Which),
    /// The microphones to the auxiliary radio, which this aircraft does not have.
    TalkAuxiliary,
    /// The receiver of this radio to talk with.
    HearCom(Which),
    /// The auxiliary receiver, which this aircraft does not have.
    HearAuxiliary,
    /// The receiver of this radio to navigate by.
    HearNav(Which),
    /// The intercom at this place. Held, that of the pilot records to a wireless device.
    Intercom(Position),
    /// Something that has nothing to do with the flight.
    Extra(Extra),
    /// The speaker in the cabin. Held, it lets the crew talk to the passengers over it.
    Speaker,
    /// The sound of the marker beacons.
    Marker,
    /// Their receiver hears farther.
    Sensitivity,
    /// The recorder.
    Play,
    /// The squelch of the intercom by hand.
    ManualSquelch,
}

/// What a hand does on the panel, and with the key for talking on a yoke.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Hand {
    /// Presses a key.
    Press(Key),
    /// Lets it go.
    Release(Key),
    /// Turns the large ring of the knob by so many clicks, to the right positive.
    Large(i8),
    /// Turns its small ring.
    Small(i8),
    /// Pushes the knob.
    Push,
    /// Holds the key for talking at this seat. It may be told more than once while it is held.
    Talk(Seat),
    /// Lets it go.
    Hush(Seat),
    /// Is gone without a word, as with a cockpit that has ended.
    Gone,
    /// Is gone from this key alone, while other hands may be on others. What a release would do does not come.
    GoneFrom(Key),
}

/// Clicks for the volume of a radio, which is the radio's and not the panel's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RadioVolume {
    pub(crate) kind: Kind,
    pub(crate) which: Which,
    /// In percent.
    pub(crate) by: i8,
}

/// The volumes that the radios have or will have, those to talk with first. None: the radio does not tell it.
pub(crate) type RadioVolumes = [[Option<u8>; 2]; 2];

/// Keys that do another thing when they are held, and since when they are.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Held {
    speaker: Option<Time>,
    pilot: Option<Time>,
}

/// The panel. The default is one that has never had power.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioPanel {
    /// It has power and has not failed.
    works: bool,
    /// The instant of the last step.
    now: Time,
    talking: Talking,
    navs: [bool; 2],
    intercom: [bool; 3],
    /// All that the pilot hears goes to a wireless device, if there is one to record it.
    records_to_device: bool,
    extras: [Input; 3],
    speaker: bool,
    /// The crew talks to the passengers.
    address: bool,
    marker: MarkerSound,
    /// The marker beacon that is received.
    received: Option<Marker>,
    is_sensitive: bool,
    held: Held,
    knob: Knob,
    recorder: Recorder,
}

impl Default for AudioPanel {
    /// The first radio, the speaker and the whole intercom are on. Basis: assumed, requirement CNS-211.
    fn default() -> Self {
        Self {
            works: false,
            now: Time::START,
            talking: Talking::default(),
            navs: [false; 2],
            intercom: [true; 3],
            records_to_device: false,
            extras: [Input::Off; 3],
            speaker: true,
            address: false,
            marker: MarkerSound::default(),
            received: None,
            is_sensitive: false,
            held: Held::default(),
            knob: Knob::default(),
            recorder: Recorder::default(),
        }
    }
}

/// The one of a pair.
const fn one_of<T>(pair: &mut [T; 2], which: Which) -> &mut T {
    let [first, second] = pair;
    match which {
        Which::First => first,
        Which::Second => second,
    }
}

const fn is_on(pair: [bool; 2], which: Which) -> bool {
    let [first, second] = pair;
    match which {
        Which::First => first,
        Which::Second => second,
    }
}

const fn of_position<T>(three: &mut [T; 3], position: Position) -> &mut T {
    let [pilot, copilot, passengers] = three;
    match position {
        Position::Pilot => pilot,
        Position::Copilot => copilot,
        Position::Passengers => passengers,
    }
}

const fn of_extra<T>(three: &mut [T; 3], extra: Extra) -> &mut T {
    let [telephone, first, second] = three;
    match extra {
        Extra::Telephone => telephone,
        Extra::Music1 => first,
        Extra::Music2 => second,
    }
}

/// Whether a key that is held since then has been held for long at `now`.
fn is_long(since: Option<Time>, now: Time) -> bool {
    since.is_some_and(|at| now.since(at).is_some_and(|since| since >= HELD))
}

impl AudioPanel {
    /// Goes on to what the units say at `now`, before the hands. The radios are heard by the panel itself and not
    /// through a display. A panel without power, or one that has failed, does not work.
    pub(crate) fn hear(&mut self, now: Time, readings: &Readings<'_>, works: bool) {
        self.now = now;
        if self.works && !works {
            self.lose_power();
        }
        self.works = works;
        let is_true = |reading: Reading<bool>| reading.known() == Some(true);
        let said = [1, 2].map(|number| {
            let radio = told(readings.radios, UnitKind::Com, number, now);
            Said {
                is_selected: radio.selected_to_transmit.known(),
                transmits: is_true(radio.transmitting),
                receives: is_true(radio.receiving),
            }
        });
        self.talking.hear(said, works);
        self.received = marker(readings, now);
        self.marker.hear(self.received);
        if works {
            let is_recorded = self.talking.is_recorded();
            let is_disturbed = self.talking.is_receiving() || self.talking.is_transmitting();
            if is_recorded || is_disturbed {
                self.recorder.stop();
            }
            self.recorder.record(is_recorded, now);
        }
    }

    /// Does what a hand does. What it does to the volume of a radio it says, since that is not the panel's.
    pub(crate) fn work(&mut self, hand: Hand) -> Option<RadioVolume> {
        match hand {
            // The keys for talking are on the yokes and wired to the radios also where the panel fails.
            Hand::Talk(seat) => {
                self.talking.talk(seat, self.now);
                self.recorder.stop();
            }
            Hand::Hush(seat) => self.talking.hush(seat),
            Hand::Gone => self.let_go(),
            Hand::GoneFrom(key) => self.let_go_of(key),
            _ if !self.works => {}
            Hand::Press(key) => self.press(key),
            Hand::Release(key) => self.release(key),
            Hand::Large(clicks) => self.knob.turn_large(clicks, self.now),
            Hand::Small(clicks) => return self.knob.turn_small(clicks, self.now),
            Hand::Push => self.knob.push(self.now),
        }
        None
    }

    fn press(&mut self, key: Key) {
        // While what has nothing to do with the flight is given out, the keys of the places and of the sources
        // do that alone. Any other key ends it and does its own work.
        if self.knob.gives_out(key, self.now) {
            return;
        }
        match key {
            Key::Talk(which) => self.talking.press(which),
            Key::TalkAuxiliary | Key::HearAuxiliary => {}
            Key::HearCom(which) => self.talking.turn_receiver(which),
            Key::HearNav(which) => {
                let nav = one_of(&mut self.navs, which);
                *nav = !*nav;
            }
            // Held, these do another thing, so they wait for the release.
            Key::Intercom(Position::Pilot) => self.held.pilot = Some(self.now),
            Key::Speaker => self.held.speaker = Some(self.now),
            Key::Intercom(position) => self.turn_intercom(position),
            Key::Extra(extra) => self.turn_extra(extra),
            Key::Marker => self.marker.press(self.received),
            Key::Sensitivity => self.is_sensitive = !self.is_sensitive,
            Key::Play => self.recorder.play(self.now),
            Key::ManualSquelch => self.knob.turn_manual_squelch(),
        }
    }

    fn release(&mut self, key: Key) {
        match key {
            Key::Talk(which) => self.talking.release(which),
            Key::Speaker if self.held.speaker.take().is_some() => self.speaker = !self.speaker,
            Key::Intercom(Position::Pilot) if self.held.pilot.take().is_some() => {
                self.turn_intercom(Position::Pilot);
            }
            _ => {}
        }
    }

    const fn turn_intercom(&mut self, position: Position) {
        let is_on = of_position(&mut self.intercom, position);
        *is_on = !*is_on;
    }

    /// Goes on to the next input: off, wire, wireless. The wireless device plays for one source, so for another one
    /// it is left out.
    fn turn_extra(&mut self, extra: Extra) {
        let is_taken = self.extras.contains(&Input::Wireless);
        let input = of_extra(&mut self.extras, extra);
        *input = match *input {
            Input::Off => Input::Wire,
            Input::Wire if !is_taken => Input::Wireless,
            Input::Wire | Input::Wireless => Input::Off,
        };
    }

    /// Ends the step after all hands: what was held for long, and what ends by itself.
    pub(crate) fn finish(&mut self, volumes: RadioVolumes) {
        if is_long(self.held.speaker, self.now) {
            self.held.speaker = None;
            self.address = !self.address;
        }
        if is_long(self.held.pilot, self.now) {
            self.held.pilot = None;
            self.records_to_device = !self.records_to_device;
        }
        self.knob.finish(volumes, self.now);
        self.recorder.finish(self.now);
        self.count_radios();
    }

    /// Forgets what a hand holds.
    fn let_go(&mut self) {
        self.held = Held::default();
        self.talking.let_go();
    }

    const fn let_go_of(&mut self, key: Key) {
        match key {
            Key::Talk(which) => self.talking.release(which),
            Key::Speaker => self.held.speaker = None,
            Key::Intercom(Position::Pilot) => self.held.pilot = None,
            _ => {}
        }
    }

    /// Hears of an event. What was begun before it does not go on, and what the simulator says of its own panel is
    /// news. The recordings are told by the clock, so that they go when it `is_set`.
    pub(crate) fn forget(&mut self, is_set: bool) {
        self.let_go();
        self.talking.forget();
        self.knob.leave();
        self.recorder.stop();
        if is_set {
            self.recorder = Recorder::default();
        }
    }

    /// What the crew has chosen comes back with the power, but the speaker and the intercom are on then.
    fn lose_power(&mut self) {
        self.held = Held::default();
        self.talking.lose_power();
        self.knob.leave();
        self.recorder = Recorder::default();
        self.address = false;
        self.speaker = true;
        self.intercom = [true; 3];
    }

    /// Whether it has power and has not failed. When it does not work the headset and the microphone of the pilot
    /// are on the first radio, and nobody else hears or says anything.
    #[must_use]
    pub const fn works(&self) -> bool {
        self.works
    }

    /// The radios on which the crew talks, the first and the second. Both are when each pilot has one. None is
    /// while the crew talks to the passengers.
    #[must_use]
    pub const fn talks_on(&self) -> [bool; 2] {
        match (self.works, self.address) {
            (false, _) => [true, false],
            (true, true) => [false; 2],
            (true, false) => self.talking.microphones(),
        }
    }

    /// The radios on which somebody at this seat talks.
    #[must_use]
    pub const fn talks_from(&self, seat: Seat) -> [bool; 2] {
        match (seat, self.works, self.talks_on()) {
            (Seat::Copilot, false, _) => [false; 2],
            (Seat::Pilot, _, [true, true]) => [true, false],
            (Seat::Copilot, _, [true, true]) => [false, true],
            (_, _, radios) => radios,
        }
    }

    /// Whether a key for talking on this radio is held, also when it is [stuck](Self::is_stuck).
    #[must_use]
    pub fn is_held_to_talk(&self, which: Which) -> bool {
        let mut seats = [Seat::Pilot, Seat::Copilot].into_iter();
        seats.any(|seat| self.talking.is_held(seat) && is_on(self.talks_from(seat), which))
    }

    /// Whether this radio is to transmit now. It stops when the key is held for too long.
    #[must_use]
    pub fn transmits(&self, which: Which) -> bool {
        let mut seats = [Seat::Pilot, Seat::Copilot].into_iter();
        seats.any(|seat| {
            self.talking.is_talking(seat, self.now) && is_on(self.talks_from(seat), which)
        })
    }

    /// Whether somebody at this seat talks to the passengers now.
    #[must_use]
    pub const fn addresses(&self, seat: Seat) -> bool {
        self.works && self.address && self.talking.is_held(seat)
    }

    /// Whether a marker beacon is received and heard.
    #[must_use]
    pub const fn hears_marker(&self) -> bool {
        self.works && self.received.is_some() && self.marker.is_heard()
    }

    /// The marker receiver is to hear farther.
    #[must_use]
    pub const fn is_sensitive(&self) -> bool {
        self.works && self.is_sensitive
    }

    /// Whether all that the pilot hears is to go to a wireless device that records.
    #[must_use]
    pub const fn records_to_device(&self) -> bool {
        self.works && self.records_to_device
    }

    /// How loud somebody has to talk to be heard over the intercom, in percent. None: the panel finds that out by
    /// itself.
    #[must_use]
    pub const fn squelch(&self) -> Option<u8> {
        self.knob.squelch()
    }

    /// The recorder of what was received.
    #[must_use]
    pub const fn recorder(&self) -> &Recorder {
        &self.recorder
    }
}

#[cfg(test)]
mod tests;
