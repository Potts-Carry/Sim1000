// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The shared autopilot in this deck: what it is told in each step, and what the deck does of what it answers.
//!
//! An aircraft without one has none here, and then the keys for it do nothing.

use avionics_afcs::answer::Answer;
use avionics_afcs::autopilot::Autopilot;
use avionics_afcs::demand::ServoDemand;
use avionics_afcs::inputs::{Displays, Given as Read, Inputs};
use avionics_afcs::installation::CheckedInstallation;
use avionics_afcs::keys::{Event, Key};
use avionics_afcs::shown::{ServoTest, Shown};
use avionics_base::command::carry_out;
use avionics_base::earth::wrap_180;
use avionics_base::memory::{Full, List};
use avionics_base::readings::{Kilohertz, UnitKind, Yoke};
use avionics_base::step::Tick;
use avionics_base::time::Time;
use avionics_plan::{LegId, PlanCommand};

use super::AutopilotKey;
use super::Protections;
use super::heard::Heard;
use super::inputs::stations::Stations;
use super::inputs::{Flying, Kept, all_of};
use crate::chimes::Sounds;
use crate::deck::Given;
use crate::engine_strip::Counted;
use crate::navigation_source::{Source, radio};
use crate::radios::Which;
use crate::tuning::Tuning;
use crate::unit::Act;

/// So many things the hands of the crew can ask it for in one step.
const MOST: usize = 32;

/// The hands of one step have asked the autopilot for more than there is room for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the autopilot has not heard all that the crew has asked it for in one step")]
pub struct TooMany(#[from] Full);

/// What the hands of the crew have asked it for, or what they have changed of which it is told.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Asked {
    Key(Key),
    /// The half of the trim switch that gives it power was pressed.
    Arm,
    Event(Event),
}

/// What a hand can change that the autopilot is told of. It is looked at before and after each.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Before {
    source: Source,
    heading: u16,
    vectors: Option<u32>,
}

impl Before {
    pub(crate) fn of(counted: &Counted) -> Self {
        Self {
            source: counted.instruments.source(),
            heading: counted.instruments.heading.degrees(),
            vectors: counted.plan.led_by_vectors(),
        }
    }
}

/// A number that is another one each time that `of` is another one.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Numbered<T> {
    of: Option<T>,
    number: u32,
}

impl<T> Default for Numbered<T> {
    fn default() -> Self {
        Self {
            of: None,
            number: 0,
        }
    }
}

impl<T: PartialEq + Copy> Numbered<T> {
    /// That of what there is now. None: there is nothing, and what comes next has another one.
    fn go_on(&mut self, of: Option<T>) -> Option<u32> {
        if self.of != of {
            self.of = of;
            self.number = self.number.wrapping_add(1);
        }
        of.map(|_| self.number)
    }
}

/// Which buttons of the yoke are held that are keys of the autopilot: the one that disconnects, the one to go around,
/// and the half of the trim switch that gives it power.
fn held(yoke: &Yoke) -> [Option<bool>; 3] {
    let arm = yoke.trim.known().map(|trim| trim.arm);
    [yoke.disconnect.known(), yoke.go_around.known(), arm]
}

/// The autopilot, and what the deck keeps for it.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Coupled {
    /// What it is in this aircraft. None: that has none.
    installed: Option<CheckedInstallation>,
    of: Option<Autopilot>,
    asked: List<Asked, MOST>,
    /// Not all that was asked for had room.
    has_missed: Option<TooMany>,
    heading_turn_deg: f64,
    /// The source at the last step, but for what a hand has chosen since.
    source: Source,
    /// It has become the source by itself, and the crew has not chosen one since.
    #[cfg(test)]
    pub(crate) has_gone_over: bool,
    #[cfg(not(test))]
    has_gone_over: bool,
    /// At the last step the crew was to be led to the final course by the controller, and the plan was still the source.
    was_led: bool,
    /// The radio that is the source, and its frequency.
    tuned: Option<(Which, u32)>,
    arc: Numbered<(LegId, u32)>,
    end: Numbered<LegId>,
    /// Which of the buttons on the yoke are held. None: nobody knows.
    held: [Option<bool>; 3],
    /// When the yoke last said so.
    held_at: Option<Time>,
    stations: Stations,
    /// How the displays stood at the last step.
    displays: Displays,
    heard: Heard,
}

impl Coupled {
    /// Puts this one into the aircraft, as it is when it has just been given power.
    pub(crate) fn install(&mut self, of: CheckedInstallation) {
        *self = Self {
            installed: Some(of),
            of: Some(Autopilot::new(of)),
            ..Self::default()
        };
    }

    /// It is off, and the test of its servos has not to be done again: they have had power all the time.
    pub(crate) fn new_flight(&mut self, source: Source) {
        let shown = self.shown();
        let has_passed = shown.is_some_and(|shown| shown.servos.test == ServoTest::Passed);
        let begin = if has_passed {
            Autopilot::tested
        } else {
            Autopilot::new
        };
        *self = Self {
            installed: self.installed,
            of: self.installed.map(begin),
            source,
            ..Self::default()
        };
    }

    pub(crate) fn shown(&self) -> Option<Shown> {
        self.of.as_ref().map(Autopilot::shown)
    }

    /// How what keeps the aircraft away from its limits stands after the last step.
    pub(crate) fn protections(&self) -> Protections {
        let its = self.shown().zip(self.installed.as_ref());
        its.map(|(shown, installed)| Protections::of(&shown, installed))
            .unwrap_or_default()
    }

    /// What the servos are to do until the next step.
    pub(crate) fn demand(&self) -> Option<ServoDemand> {
        self.of.as_ref().map(Autopilot::demand)
    }

    /// What the crew is to hear of it after the last step.
    pub(crate) const fn sounds(&self) -> Sounds {
        self.heard.sounds()
    }

    /// Forgets what was asked for before an event.
    pub(crate) fn forget(&mut self, is_clock_set: bool) {
        self.asked = List::new();
        self.has_missed = None;
        self.held = [None; 3];
        self.held_at = None;
        self.heard.forget(is_clock_set);
    }

    fn ask(&mut self, asked: Asked) {
        if self.of.is_some()
            && let Err(full) = self.asked.push(asked)
        {
            self.has_missed = Some(full.into());
        }
    }

    /// Hears a key on a bezel.
    pub(crate) fn press(&mut self, key: AutopilotKey) {
        self.ask(Asked::Key(match key {
            AutopilotKey::Autopilot => Key::Autopilot,
            AutopilotKey::Director => Key::Director,
            AutopilotKey::Heading => Key::Heading,
            AutopilotKey::Altitude => Key::Altitude,
            AutopilotKey::Navigation => Key::Navigation,
            AutopilotKey::VerticalNavigation => Key::Descent,
            AutopilotKey::Approach => Key::Approach,
            AutopilotKey::BackCourse => Key::BackCourse,
            AutopilotKey::VerticalSpeed => Key::VerticalSpeed,
            AutopilotKey::NoseUp => Key::Wheel(1),
            AutopilotKey::LevelChange => Key::Airspeed,
            AutopilotKey::NoseDown => Key::Wheel(-1),
        }));
    }

    /// Hears what the hand has changed that has done `act`.
    pub(crate) fn hear(&mut self, act: Act, before: Before, counted: &Counted) {
        let after = Before::of(counted);
        if after.source != before.source {
            self.source = after.source;
            self.has_gone_over = false;
            let from_plan = before.source == Source::Satellites;
            self.ask(Asked::Event(Event::SourceChosen { from_plan }));
        }
        if after.vectors.is_some() && after.vectors != before.vectors {
            self.ask(Asked::Event(Event::VectorsToFinal));
            // The localizer can be the source before the next step.
            self.was_led = true;
        }
        // The aircraft turns the way that the knob was turned, also by more than half a circle. The clicks of one act are
        // always fewer than that.
        self.heading_turn_deg += match act {
            Act::PushHeading => -self.heading_turn_deg,
            _ => wrap_180(f64::from(after.heading) - f64::from(before.heading)),
        };
    }

    /// Goes on to this step, after the hands and after all that it reads.
    pub(crate) fn step(
        &mut self,
        tick: &Tick,
        given: Given<'_>,
        (counted, tuning): (&mut Counted, &Tuning),
        displays: Displays,
    ) -> Result<(), TooMany> {
        if self.of.is_none() {
            return Ok(());
        }
        self.displays = displays;
        let asked = core::mem::replace(&mut self.asked, List::new());
        if self.is_retuned(given, counted, tuning) {
            self.ask(Asked::Event(Event::StationTuned));
        }
        if let Some(is_on) = counted.protections.take_asked() {
            self.ask(Asked::Key(Key::Protection(is_on)));
        }
        let first = core::mem::replace(&mut self.asked, List::new());
        // Yoke presses follow bezel hands in the same step so disconnect wins over a simultaneous engage.
        self.press_yoke(given);
        let last = core::mem::replace(&mut self.asked, List::new());
        let missed = self.has_missed.take();
        let mut inputs = self.look(given, counted, tuning, displays);
        let queue = first
            .items()
            .iter()
            .chain(asked.items())
            .chain(last.items())
            .copied();
        for asked in queue {
            let answer = self.tell(asked, given, &inputs);
            if answer.is_some_and(|answer| self.take(&answer, given, counted)) {
                inputs = self.look(given, counted, tuning, displays);
            }
            inputs.selected.heading_turn_deg = self.heading_turn_deg;
        }
        if let Some(of) = &mut self.of {
            let answer = of.step(tick, &inputs);
            self.heard.go_on(given.now, &of.shown());
            self.take(&answer, given, counted);
        }
        missed.map_or(Ok(()), Err)
    }

    /// Goes on for another autopilot that has let go, at the altitude that the aircraft has and along what the source
    /// of the course leads to, where it can. Whether it flies the aircraft now.
    pub(crate) fn fly_on(
        &mut self,
        given: Given<'_>,
        (counted, tuning): (&Counted, &Tuning),
    ) -> bool {
        let flies = |it: &Self| it.shown().is_some_and(|shown| shown.is_engaged);
        for key in [Key::Autopilot, Key::Altitude, Key::Navigation] {
            // The key by which it begins would end it again.
            if key == Key::Autopilot && flies(self) {
                return true;
            }
            let inputs = self.look(given, counted, tuning, self.displays);
            self.tell(Asked::Key(key), given, &inputs);
            if !flies(self) {
                return false;
            }
        }
        true
    }

    /// Lets it do one thing. What it refuses changes nothing: the crew sees that no mode has changed.
    fn tell(&mut self, asked: Asked, given: Given<'_>, inputs: &Inputs) -> Option<Answer> {
        let of = self.of.as_mut()?;
        let read = Read {
            now: given.now,
            inputs,
        };
        match asked {
            Asked::Key(key) => carry_out(of, &key, &read).ok(),
            Asked::Arm => {
                // While the autopilot flies this disconnects it, and otherwise it only ends the tone: AFC-248, AFC-250.
                let is_engaged = of.shown().is_engaged;
                let key = if is_engaged {
                    Key::Disconnect
                } else {
                    Key::Silence
                };
                carry_out(of, &key, &read).ok()
            }
            Asked::Event(event) => Some(of.tell(event, &read)),
        }
    }

    /// Does what the autopilot answers. Whether the plan has changed with it.
    fn take(&mut self, answer: &Answer, given: Given<'_>, counted: &mut Counted) -> bool {
        self.heading_turn_deg = answer.heading_turn_deg.unwrap_or(self.heading_turn_deg);
        if !answer.fly_missed {
            return false;
        }
        let ground = counted.plan.whereabouts(given.now, given.readings);
        let here = ground.either().here();
        let went = counted.plan.carry_out(&PlanCommand::GoMissed, here);
        went.is_ok()
    }

    /// Looks at what has changed since the last step, and reads all that the autopilot is to know.
    pub(crate) fn look(
        &mut self,
        given: Given<'_>,
        counted: &Counted,
        tuning: &Tuning,
        displays: Displays,
    ) -> Inputs {
        let ground = counted.plan.whereabouts(given.now, given.readings);
        self.stations.hear(given, ground.either().here().at);
        let source = counted.instruments.source();
        let is_led = counted.plan.led_by_vectors().is_some();
        let was_led = core::mem::replace(&mut self.was_led, is_led);
        if self.source != source {
            // No hand was it. The plan leads on until the localizer is captured, but not where the controller leads:
            // PFD-123, PFD-124.
            self.source = source;
            self.has_gone_over = source != Source::Satellites && !was_led;
        }
        // The place that the way down leads to is still that one where it is not known for a while.
        let end = counted.vertical.end().or(self.end.of);
        let kept = Kept {
            displays,
            heading_turn_deg: self.heading_turn_deg,
            arc: self.arc.go_on(counted.plan.arc()),
            end: self.end.go_on(end).unwrap_or_default(),
            has_gone_over: self.has_gone_over,
        };
        Flying {
            given,
            counted,
            tuning,
            stations: &self.stations,
            kept,
        }
        .read()
    }

    /// Whether the radio that is the source is tuned to another station than at the last step.
    fn is_retuned(&mut self, given: Given<'_>, counted: &Counted, tuning: &Tuning) -> bool {
        let Source::Radio(which) = counted.instruments.source() else {
            self.tuned = None;
            return false;
        };
        let active = radio(given.readings, which, given.now).active.valid();
        let active = active.map(|Kilohertz(khz)| (khz + 0.5) as u32);
        let Some(khz) = tuning.goes_to(which).or(active) else {
            return false;
        };
        let before = self.tuned.replace((which, khz));
        before.is_some_and(|(was, before)| was == which && before != khz)
    }

    /// Presses the keys that the buttons on the yoke are. A short press can be over within one step: then the readings
    /// have a message with the button held and one with it let go.
    fn press_yoke(&mut self, given: Given<'_>) {
        let Given { now, readings, .. } = given;
        let messages = || all_of(readings.yokes, UnitKind::Yoke, readings, now);
        // A message that is told again is no other press.
        let heard_at = self.held_at;
        for yoke in messages().filter(|yoke| Some(yoke.at()) > heard_at) {
            self.held_at = self.held_at.max(Some(yoke.at()));
            let before = core::mem::replace(&mut self.held, held(&yoke.read_at(yoke.at())));
            let does = [
                Asked::Key(Key::Disconnect),
                Asked::Key(Key::TakeoffGoAround),
                Asked::Arm,
            ];
            for ((before, held), does) in before.into_iter().zip(self.held).zip(does) {
                // One that is held already when it is first heard of was not pressed now.
                if before == Some(false) && held == Some(true) {
                    self.ask(does);
                }
            }
        }
        // Of a yoke that has fallen silent nobody knows it any more.
        let last = messages().last().map(|yoke| yoke.read_at(now));
        let known = last.as_ref().map_or([None; 3], held);
        for (held, known) in self.held.iter_mut().zip(known) {
            *held = held.filter(|_| known.is_some());
        }
    }
}

#[cfg(test)]
mod tests;
