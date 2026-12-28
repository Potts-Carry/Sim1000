// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The transponder: what it has, what the softkeys ask of it, and the code that is being entered.
//!
//! What it has and what it was asked for belong to the deck, as with the radios, and so they outlast a
//! display without power. The digits that are being entered belong to the display and go with it.
//!
//! Not here yet: a code entered with the knob, the flight identification, and the message that the
//! transponder has failed.

use core::time::Duration;

use avionics_base::readings::{self, Airframe, Readings, Unit, UnitKind};
use avionics_base::time::Time;
use avionics_base::transponder::{Code, Mode, Squawk, Working};

use crate::softkeys::levels::KeyState;
use crate::softkeys::{Key, Kind};
use crate::tuning::{ON_ITS_WAY, PATIENCE};
use crate::unit::told;

/// The level with the modes.
pub(crate) const MODES: &str = "XPDR";
/// The level with the digits.
pub(crate) const DIGITS: &str = "Code";

/// How long the transponder identifies itself: 02177-03b#s4-4-ident-function.
const IDENTIFIES: Duration = Duration::from_secs(18);
/// How long the sign of a reply stays. Basis: assumed; the original says for a moment.
const REPLIES: Duration = Duration::from_millis(500);
/// The most time from one digit to the next: 02177-03b#s4-4-entering-a-transponder-code-with-softkeys.
const NEXT_DIGIT: Duration = Duration::from_secs(10);
/// A whole code takes effect after so long: the same place.
const TAKES_EFFECT: Duration = Duration::from_secs(5);

const UNIT: Unit = Unit {
    kind: UnitKind::Transponder,
    number: 1,
};

/// Mode shown in the transponder box, including external off and self-test states.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShownMode {
    /// Powered and switched off.
    Off,
    /// Running a self-test.
    Test,
    /// Normal transponder operating mode.
    Mode(Mode),
}

/// What the box of the transponder shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransponderStatus {
    /// The digits of the code, or of the one that is being entered, in which some are missing.
    pub code: [Option<u8>; 4],
    /// The mode.
    pub mode: ShownMode,
    /// It identifies itself.
    pub identifies: bool,
    /// It has just replied.
    pub replies: bool,
    /// The aircraft is known to be on the ground.
    pub on_ground: bool,
}

/// Code and mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Set {
    code: Option<Code>,
    mode: ShownMode,
}

/// A code and a mode where there is one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Fields {
    code: Option<Code>,
    mode: Option<Mode>,
}

/// How the transponder identification indicator is driven.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum IdentState {
    #[default]
    Off,
    Asked {
        at: Time,
    },
    Told,
}

/// The transponder as both displays share it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Shared {
    /// What the transponder says that it has.
    says: Option<Set>,
    /// What it was asked for and has not said yet, and when it was asked last.
    asked: Option<(Fields, Time)>,
    /// What it is asked for in this step.
    asks: Fields,
    /// Whether the key for the identification was pressed in this step.
    ident: bool,
    /// The code before that for flight under visual rules.
    before: Option<Code>,
    /// Whether it identifies itself, from a bezel press or the transponder's own report.
    identifies: IdentState,
    /// When it replied last.
    replied: Option<Time>,
    on_ground: bool,
}

/// Whether `now` is less than `time` after `at`.
fn within(now: Time, at: Time, time: Duration) -> bool {
    now.since(at).is_some_and(|since| since < time)
}

impl Shared {
    /// What it has or will have. None when nothing is known of it or it has failed.
    fn set(&self) -> Option<Set> {
        let says = self.says?;
        let (asked, _) = self.asked.unwrap_or_default();
        Some(Set {
            code: asked.code.or(says.code),
            mode: asked.mode.map_or(says.mode, ShownMode::Mode),
        })
    }

    /// Whether it answers at all.
    fn answers(&self) -> bool {
        self.set()
            .is_some_and(|set| matches!(set.mode, ShownMode::Mode(Mode::On | Mode::Altitude)))
    }

    /// Goes on to what the transponder says at `now`.
    pub(crate) fn hear(&mut self, now: Time, readings: &Readings<'_>) {
        let its: readings::Transponder = told(readings.transponders, UNIT.kind, UNIT.number, now);
        self.says = if its.testing.known() == Some(true) {
            Some(Set {
                code: its.code.known(),
                mode: ShownMode::Test,
            })
        } else if its.is_on.known() == Some(false) {
            Some(Set {
                code: its.code.known(),
                mode: ShownMode::Off,
            })
        } else {
            its.code
                .known()
                .zip(its.mode.known())
                .map(|(code, mode)| Set {
                    code: Some(code),
                    mode: ShownMode::Mode(mode),
                })
        };
        self.asks = Fields::default();
        self.ident = false;
        let says = self.says;
        self.asked = self.asked.filter(|(asked, at)| {
            says.is_some_and(|says| {
                let is_there = asked.code.is_none_or(|code| Some(code) == says.code)
                    && asked
                        .mode
                        .is_none_or(|mode| ShownMode::Mode(mode) == says.mode);
                within(now, *at, if is_there { ON_ITS_WAY } else { PATIENCE })
            })
        });
        if let Some(says) = says
            && let Some(code) = says.code
            && code != Code::VISUAL
            && self
                .asked
                .is_none_or(|(asked, _)| asked.code.is_none() || asked.code == Some(code))
        {
            self.before = Some(code);
        }
        let answers = self.answers();
        self.identifies = match (answers, its.identifying.known(), self.identifies) {
            (false, _, _) => IdentState::Off,
            (true, Some(true), _) => IdentState::Told,
            (true, Some(false), IdentState::Asked { at }) if within(now, at, PATIENCE) => {
                IdentState::Asked { at }
            }
            (true, None, IdentState::Asked { at }) if within(now, at, IDENTIFIES) => {
                IdentState::Asked { at }
            }
            (true, Some(false) | None, _) => IdentState::Off,
        };
        if its.replying.known() == Some(true) {
            self.replied = Some(now);
        }
        self.replied = self.replied.filter(|at| within(now, *at, REPLIES));
        let airframe: Option<Airframe> = readings.airframe.map(|told| told.read_at(now));
        // Of what nobody knows it is shown as in the air. Basis: assumed.
        self.on_ground = its.working.known() == Some(Working::Ground)
            || airframe.is_some_and(|airframe| airframe.on_ground.known() == Some(true));
    }

    /// Asks it at `now` for `new`. One that says nothing is never asked, as with the radios: its keys
    /// are subdued and an entry ends.
    fn ask(&mut self, now: Time, new: Fields) {
        let over = |old: Fields| Fields {
            code: new.code.or(old.code),
            mode: new.mode.or(old.mode),
        };
        self.asks = over(self.asks);
        self.asked = Some((over(self.asked.unwrap_or_default().0), now));
    }

    fn ask_code(&mut self, now: Time, code: Code) {
        let code = Some(code);
        self.ask(now, Fields { code, mode: None });
    }

    fn ask_mode(&mut self, now: Time, mode: Mode) {
        let mode = Some(mode);
        self.ask(now, Fields { code: None, mode });
    }

    /// Takes the code for flight under visual rules, or the one before when it has that already.
    fn visual(&mut self, now: Time) {
        let Some(set) = self.set() else {
            return;
        };
        if set.code != Some(Code::VISUAL) {
            if let Some(code) = set.code {
                self.before = Some(code);
            }
            self.ask_code(now, Code::VISUAL);
        } else if let Some(before) = self.before {
            self.ask_code(now, before);
        }
    }

    /// Has it identify itself. The key is subdued while it does not answer.
    const fn identify(&mut self, now: Time) {
        self.ident = true;
        self.identifies = IdentState::Asked { at: now };
    }

    /// Forgets what was asked for. The code before that for visual rules is the crew's and stays.
    pub(crate) const fn forget(&mut self) {
        *self = Self {
            says: self.says,
            asked: None,
            asks: Fields {
                code: None,
                mode: None,
            },
            ident: false,
            before: self.before,
            identifies: IdentState::Off,
            replied: None,
            on_ground: self.on_ground,
        };
    }

    /// The code before that for visual rules was one of the flight before.
    pub(crate) const fn new_flight(&mut self) {
        self.before = None;
    }

    /// What it is asked for in this step.
    pub(crate) fn squawks(&self) -> Option<Squawk> {
        let nothing = Squawk::nothing(UNIT);
        let squawk = Squawk {
            code: self.asks.code,
            mode: self.asks.mode,
            ident: self.ident,
            ..nothing
        };
        (squawk != nothing).then_some(squawk)
    }
}

/// A code that is being entered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Entry {
    digits: [Option<u8>; 4],
    /// When a key was pressed for it last.
    last: Time,
}

impl Entry {
    /// The code, once it has four digits.
    fn code(&self) -> Option<Code> {
        let [first, second, third, fourth] = self.digits;
        Code::from_digits([first?, second?, third?, fourth?])
    }
}

/// The transponder as one display works it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Panel {
    pub(crate) shared: Shared,
    entry: Option<Entry>,
}

impl Panel {
    /// Goes on to `now`, at which the level `open` is: ends an entry that has waited too long, and asks
    /// for a code that is whole.
    pub(crate) fn advance(&mut self, now: Time, open: &str) {
        self.leave(open);
        let Some(entry) = &mut self.entry else {
            return;
        };
        // When the clock was set back the time begins anew.
        entry.last = entry.last.min(now);
        let waited = now.since(entry.last).unwrap_or_default();
        match entry.code() {
            _ if self.shared.says.is_none() => self.entry = None,
            Some(code) if waited >= TAKES_EFFECT => {
                self.shared.ask_code(now, code);
                self.entry = None;
            }
            None if waited > NEXT_DIGIT => self.entry = None,
            _ => {}
        }
    }

    /// Cancels an entry that lacks digits when their level is left. One that is whole goes on.
    fn leave(&mut self, open: &str) {
        self.entry = self
            .entry
            .filter(|entry| open == DIGITS || entry.code().is_some());
    }

    /// Does what `key` does, after which the level `open` is there. The answer is whether the display
    /// goes back to its first level.
    pub(crate) fn press(&mut self, key: &Key<'_>, open: &str, now: Time) -> bool {
        self.leave(open);
        match (key.level, key.label) {
            (_, IDENT) => {
                self.shared.identify(now);
                self.leave("");
                return true;
            }
            (Some(MODES), VISUAL) => {
                // Basis: assumed; no original says what becomes of a code that was entered just before.
                self.entry = None;
                self.shared.visual(now);
            }
            (Some(MODES), label) => {
                if let Some(mode) = mode(label) {
                    self.shared.ask_mode(now, mode);
                }
            }
            (Some(DIGITS), BACKSPACE) => {
                if let Some(entry) = &mut self.entry {
                    if let Some(last) = entry.digits.iter_mut().rev().find(|digit| digit.is_some())
                    {
                        *last = None;
                    }
                    entry.last = now;
                }
            }
            (Some(DIGITS), label) => {
                if let Ok(digit) = label.parse() {
                    self.enter(digit, now);
                }
            }
            _ => {}
        }
        false
    }

    /// Cancels an entry that lacks digits, so that the former code is there again. False: there is none.
    pub(crate) fn cancel(&mut self) -> bool {
        let is_open = self.entry.is_some_and(|entry| entry.code().is_none());
        self.entry = self.entry.filter(|_| !is_open);
        is_open
    }

    /// Enters one more digit. After the fourth there is no place for another.
    fn enter(&mut self, digit: u8, now: Time) {
        let digits = [None; 4];
        let entry = self.entry.get_or_insert(Entry { digits, last: now });
        if let Some(next) = entry.digits.iter_mut().find(|digit| digit.is_none()) {
            *next = Some(digit);
            entry.last = now;
        }
    }

    /// How `key` stands, if it is one of the transponder's that does more than open a level.
    pub(crate) fn state(&self, key: &Key<'_>) -> Option<KeyState> {
        let set = self.shared.set();
        let ready = |is_ready| {
            if is_ready {
                KeyState::Ready
            } else {
                KeyState::Unavailable
            }
        };
        let switch = |is_on: fn(Set, &str) -> bool| match set {
            None => KeyState::Unavailable,
            Some(set) if is_on(set, key.label) => KeyState::On,
            Some(_) => KeyState::Ready,
        };
        match (key.level, key.label, key.kind) {
            (_, IDENT, _) => Some(ready(self.shared.answers())),
            (Some(MODES), VISUAL, _) => Some(switch(|set, _| set.code == Some(Code::VISUAL))),
            (Some(MODES), _, Kind::Switch) => Some(switch(|set, label| {
                mode(label).map(ShownMode::Mode) == Some(set.mode)
            })),
            (Some(DIGITS), _, Kind::Do) => Some(ready(set.is_some())),
            _ => None,
        }
    }

    /// Forgets the entry too: a code from before an event is not to come after it.
    pub(crate) const fn forget(&mut self) {
        self.shared.forget();
        self.entry = None;
    }

    /// What the box shows; nothing when the transponder has failed or says nothing.
    pub(crate) fn shown(&self) -> Option<TransponderStatus> {
        let set = self.shared.set()?;
        let answers = self.shared.answers();
        let code = self.entry.map(|entry| entry.digits);
        Some(TransponderStatus {
            code: code
                .unwrap_or_else(|| set.code.map_or([None; 4], |code| code.digits().map(Some))),
            mode: set.mode,
            identifies: answers
                && matches!(
                    self.shared.identifies,
                    IdentState::Asked { .. } | IdentState::Told
                ),
            replies: answers && self.shared.replied.is_some(),
            on_ground: self.shared.on_ground,
        })
    }
}

const IDENT: &str = "Ident";
const VISUAL: &str = "VFR";
const BACKSPACE: &str = "BKSP";

/// The mode that the key with this label chooses.
fn mode(label: &str) -> Option<Mode> {
    match label {
        "Standby" => Some(Mode::Standby),
        "On" => Some(Mode::On),
        "ALT" => Some(Mode::Altitude),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
