// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The units of this flight deck, which go on together, a step at a time.

use avionics_base::navdata::NavDb;
use avionics_base::readings::Readings;
use avionics_base::step::{
    Clock, Event, Gate, HandedOver, Happening, OtherNumber, StepError, Tick,
};
use avionics_base::time::Time;

use crate::audio_panel::AudioPanel;
use crate::autopilot::{Coupled, TooMany};
use crate::chimes::{Chime, Sounds};
use crate::crew_alerts::CrewAlerts;
use crate::crew_alerts::causes::Watched;
use crate::engine_strip::Counted;
use crate::flight_log::Logged;
use crate::flight_plan::{FlightPlan, Navigation};
use crate::gauges::GaugesError;
use crate::menu::MenusError;
use crate::multi_function_unit::MultiFunctionUnit;
use crate::nearest::airspaces::Airspaces;
use crate::pages::PagesError;
use crate::radios::Which;
use crate::reach;
use crate::reversion::{Health, Reversion};
use crate::softkeys::{Display, SoftkeysError};
use crate::system_messages::SystemMessages;
use crate::traffic::Call;
use crate::tuning::Tuning;
use crate::unit::{Act, FlightUnit};
use crate::user_points::UserPoints;
use crate::vertical_navigation::VerticalNumbersError;
use crate::voices::Saying;
use crate::waypoint::Index;
use place::Place;

use screens::{InStep, Second};

mod asks;
mod audio;
mod autopilot;
mod hands;
mod installed;
mod lent;
mod place;
mod screens;
pub mod start_page;

pub use lent::{Almanac, Lent};
pub use place::Running;
pub use screens::Screen;

/// What a hand does, and on which display.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hand {
    /// The display whose bezel it is.
    pub on: Display,
    /// What it does.
    pub act: Act,
}

/// What a step is given from outside. The deck keeps none of it.
#[derive(Clone, Copy)]
pub(crate) struct Given<'a> {
    pub(crate) now: Time,
    pub(crate) readings: &'a Readings<'a>,
    pub(crate) database: &'a dyn NavDb,
}

impl<'a> Given<'a> {
    /// Where the crew finds a waypoint, those nearest to the aircraft first that flies this `plan`.
    pub(crate) fn index(&self, points: &'a UserPoints, plan: &FlightPlan) -> Index<'a> {
        let ground = plan.whereabouts(self.now, self.readings).either();
        Index::new(points, self.database, ground.at)
    }
}

/// Why a step was not taken, or not wholly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DeckError {
    /// Its instant does not follow the last one. Everything is as it was.
    #[error(transparent)]
    Step(#[from] StepError),
    /// What was handed over was measured before the last event. Everything is as it was.
    #[error(transparent)]
    HandedOver(#[from] OtherNumber),
    /// The step was taken, and there are no softkeys.
    #[error(transparent)]
    Softkeys(#[from] SoftkeysError),
    /// The step was taken, and the multi-function display may have another page than it should.
    #[error(transparent)]
    Pages(#[from] PagesError),
    /// The step was taken, and no engine gauge flashes and no crew alert goes by one.
    #[error(transparent)]
    Gauges(#[from] GaugesError),
    /// The step was taken, and there is no page menu.
    #[error(transparent)]
    Menus(#[from] MenusError),
    /// The step was taken, and nothing leads down to the altitudes of the plan.
    #[error(transparent)]
    Vertical(#[from] VerticalNumbersError),
    /// The step was taken, and the autopilot has not done all that the hands asked it for.
    #[error(transparent)]
    Autopilot(#[from] TooMany),
}

/// The units. A copy goes on as the original does, so a host that takes a flight back keeps copies. The
/// flight plan and the waypoints of the crew make it large, some 370 kilobytes: keep it behind a pointer.
/// Handed on by value it goes over the stack, so it is made there once, and all else is written where it
/// lies: see [`copy_from`](Self::copy_from).
#[derive(Debug, PartialEq)]
pub struct Deck {
    counted: Counted,
    clock: Clock,
    gate: Gate,
    flight: Place<FlightUnit>,
    multi_function: Place<Second>,
    reversion: Reversion,
    tuning: Tuning,
    audio: AudioPanel,
    coupled: Coupled,
    paused: bool,
    /// What sounds once has not been told since the last step, and nothing has come between.
    is_fresh: bool,
    /// The last step on this clock.
    last: Option<Time>,
}

impl Default for Deck {
    fn default() -> Self {
        Self {
            counted: Counted::default(),
            clock: Clock::default(),
            gate: Gate::default(),
            flight: Place::default(),
            multi_function: Place::default(),
            reversion: Reversion::default(),
            tuning: Tuning::default(),
            audio: AudioPanel::default(),
            coupled: Coupled::default(),
            paused: false,
            is_fresh: false,
            last: None,
        }
    }
}

impl Place<Second> {
    fn flight_mut(&mut self) -> Option<&mut FlightUnit> {
        self.unit.as_mut().and_then(Second::flight_mut)
    }
}

impl Deck {
    /// Makes it a copy of `source`, which goes on as that does.
    pub fn copy_from(&mut self, source: &Self) {
        let Self {
            clock,
            gate,
            flight,
            multi_function,
            reversion,
            tuning,
            audio,
            coupled,
            paused,
            is_fresh,
            counted,
            last,
        } = source;
        self.clock.clone_from(clock);
        self.gate.clone_from(gate);
        self.flight.clone_from(flight);
        self.multi_function.clone_from(multi_function);
        self.reversion = *reversion;
        self.tuning = *tuning;
        self.audio = *audio;
        self.coupled.clone_from(coupled);
        self.paused = *paused;
        self.is_fresh = *is_fresh;
        self.counted.copy_from(counted);
        self.last = *last;
    }

    /// Goes on to `now`: with what the units of the aircraft say, handed over since the last event, and
    /// with what the crew has done since the last step, the first of it first. In the `database` it looks for
    /// the waypoints that the crew enters; a flight plan has what it took from there and does not ask again.
    /// The same flight needs the same database to go the same way.
    ///
    /// A display without power, or one that says that its screen is dark, forgets what is its own, as the window
    /// that is open there, and begins anew when it works again. What a hand does on it is lost. What the crew has
    /// selected is the deck's, and stays while either works.
    ///
    /// The deck has no memory for flight plans and no checklists in it, and its maps are empty: see
    /// [`step_with`](Self::step_with).
    pub fn step(
        &mut self,
        now: Time,
        handed: HandedOver<&Readings<'_>>,
        hands: &[Hand],
        database: &dyn NavDb,
    ) -> Result<(), DeckError> {
        self.step_with(now, handed, hands, database, Lent::default())
    }

    /// The same with what is `lent` to the crew besides. The host keeps that: it is no part of a copy of the deck.
    pub fn step_with(
        &mut self,
        now: Time,
        handed: HandedOver<&Readings<'_>>,
        hands: &[Hand],
        database: &dyn NavDb,
        mut lent: Lent<'_>,
    ) -> Result<(), DeckError> {
        let (tick, readings) = self.begin(now, handed)?;
        let last = self.last.replace(now).unwrap_or(now);
        self.counted.can_store = lent.stored.is_some();
        self.counted.setup.backlights.go_by(lent.dimmer);
        self.counted.count(last, now, readings);
        let works = Display::ALL.map(|which| reach::works(readings, which.number(), now));
        let hears = reach::is_heard(readings, Display::MultiFunction.number(), now);
        let presses = hands.iter().filter(|hand| hand.act == Act::DisplayBackup);
        self.reversion
            .step(now, presses.count(), Health { works, hears });
        let [flight, multi_function] = works;
        let has_power = flight || multi_function;
        if !has_power {
            self.counted.lose_power();
            lent.clear_maps();
        }
        let mode = Display::ALL.map(|which| self.reversion.mode(which));
        self.counted.fly(now, readings, database);
        self.counted.utility.step(&tick, readings, has_power);
        let log = &mut self.counted.utility.log;
        log.step(now, lent.has_card, multi_function);
        self.tuning.hear(now, readings, works);
        let works_too = reach::panel_works(readings, self.counted.faults, now);
        self.audio.hear(now, readings, works_too);
        self.counted.transponder.hear(now, readings);
        let counted = &mut self.counted;
        let left = self.flight.next(flight, |_| FlightUnit::new(now));
        let right = self
            .multi_function
            .next(multi_function, |was_dark| Second::new(now, was_dark));
        let [left_mode, right_mode] = mode;
        let mut displays = [
            left.map(|unit| InStep::flight(unit, now, counted, (Display::Flight, left_mode))),
            right.map(|units| units.begin(now, counted, right_mode)),
        ];
        let given = Given {
            now,
            readings,
            database,
        };
        let shared = (&mut self.tuning, &mut self.audio, &mut self.coupled);
        hands::dispatch(shared, counted, hands, given, lent.again(), &mut displays);
        self.counted
            .retain(given, last, has_power, lent.stored.as_deref_mut());
        self.tuning
            .tune_for(self.counted.plan.take_event(database), now);
        self.tuning.finish(now, works);
        self.audio.finish(self.tuning.volumes());
        self.tuning.talk_on(&self.audio);
        let is_in_reversion = mode.iter().any(|mode| mode.is_on);
        let seen = self.reversion.seen_by_the_autopilot(works);
        let parts = (
            &mut self.counted,
            &mut self.coupled,
            &self.tuning,
            &self.audio,
        );
        let mut went = advance_systems(
            parts,
            &tick,
            [last, now],
            given,
            lent.again(),
            (has_power, is_in_reversion, seen),
        );
        self.tuning.go_by(self.counted.instruments.source());
        for display in displays.into_iter().flatten() {
            went = went.and(display.finish(given, &mut self.counted, &self.tuning, lent.again()));
        }
        went
    }
}

fn advance_systems(
    (counted, coupled, tuning, audio): (&mut Counted, &mut Coupled, &Tuning, &AudioPanel),
    tick: &avionics_base::step::Tick,
    [last, now]: [Time; 2],
    given: Given<'_>,
    mut lent: Lent<'_>,
    (has_power, is_in_reversion, seen): (bool, bool, avionics_afcs::inputs::Displays),
) -> Result<(), DeckError> {
    let mut went = Ok(());
    if has_power {
        went = went.and(counted.follow(tick, given, (tuning, is_in_reversion)));
        counted.follow_traffic(given.now, given.readings, lent.traffic);
        lent.draw_maps(given, counted);
    }
    went = went.and(coupled.fly(tick, given, (counted, tuning), seen));
    let stuck = [Which::First, Which::Second].map(|which| audio.is_stuck(which));
    let watched = counted.watch([last, now], given.readings, (has_power, stuck));
    went.and(watched.map_err(DeckError::from))
}

impl Deck {
    /// What is to be written to the card after the last step, once each second while the multi-function display is on.
    /// A host asks after each step that was taken, with the `readings` and the `database` of that step. What the clock
    /// of the computer tells in seconds since 1970, `clock_s`, names the file where the receiver does not tell the day.
    #[must_use]
    pub fn log<'a>(
        &'a self,
        readings: &'a Readings<'a>,
        database: &dyn NavDb,
        clock_s: f64,
    ) -> Option<Logged<'a>> {
        self.counted.logged(self.last?, readings, database, clock_s)
    }

    /// Whether the step is taken.
    fn begin<'a>(
        &mut self,
        now: Time,
        handed: HandedOver<&'a Readings<'a>>,
    ) -> Result<(Tick, &'a Readings<'a>), DeckError> {
        let readings = self.gate.take(handed)?;
        let tick = self.clock.tick(now)?;
        self.is_fresh = true;
        self.paused = false;
        Ok((tick, readings))
    }

    /// What the crew is to hear after the last step. A host tells it to whatever makes sounds, after each step taken:
    /// a chime that repeats goes on until this no longer tells it, as it is while the simulation stands still. What
    /// sounds once is not told after an event. A host without sound leaves it.
    #[must_use]
    pub fn sounds(&self) -> Sounds {
        if self.paused || self.counted.utility.messages().system.is_mute() {
            return Sounds::default();
        }
        let is_heard = |chime: &Chime| self.is_fresh || *chime == Chime::Repeats;
        // The autopilot goes on, and lets go, with both displays dark too.
        let autopilot = self.coupled.sounds();
        // Nobody hears of an instrument that is not shown: with both displays dark there is nothing to tell.
        let instruments = self.is_fresh.then(|| self.counted.sounds());
        // Behind the instruments the page rests as it was, and what was asked for there with it.
        let tests = self.multi_function_display();
        let chime = Chime::of(&self.counted.crew.alerts)
            .or_else(|| tests?.unit.tests_tone().then_some(Chime::Once));
        let instruments = instruments.unwrap_or_default();
        let traffic_say = match self.counted.traffic.pending_call() {
            Some(Call::Traffic) => Some(Saying::Traffic),
            Some(Call::TrafficLost) => Some(Saying::TrafficNotAvailable),
            None => None,
        };
        Sounds {
            chime: chime.filter(is_heard),
            autopilot_tone: autopilot.autopilot_tone.filter(is_heard),
            says: autopilot
                .says
                .filter(|_| self.is_fresh)
                .or(traffic_say.filter(|_| self.is_fresh))
                .or(instruments.says),
            ..instruments
        }
    }

    /// Hears that the simulation stands still. Nothing changes, and the pictures stay true, until the
    /// next step ends it.
    pub const fn pause(&mut self) {
        self.paused = true;
    }

    /// Whether the simulation stands still. A host tells whoever shows the pictures, who else takes a
    /// count of steps that stands still for a failure.
    #[must_use]
    pub const fn is_paused(&self) -> bool {
        self.paused
    }

    /// Whether the place of the aircraft is only reckoned, because no satellites tell it.
    #[must_use]
    pub fn is_reckoning(&self) -> bool {
        self.counted.plan.is_reckoning()
    }

    /// Resets flight-scoped state when a new flight begins, keeping power, engine hours, user waypoints, the altimeter
    /// setting, and what is set on the pages for that. In the checklists nothing is done yet. The crew alerts are
    /// watched as after new power: ANN-337.
    pub fn new_flight(&mut self) {
        self.counted.plan.new_flight();
        self.counted.airspaces = Airspaces::default();
        self.counted.vertical.new_flight();
        self.coupled.new_flight(self.counted.instruments.source());
        self.counted.protections = self.coupled.protections();
        self.counted.transponder.new_flight();
        self.counted.traffic.new_flight();
        self.counted.crew = Watched::default();
        self.counted.instruments.new_flight();
        let instruments = self.counted.instruments;
        for unit in self.flight_units() {
            unit.show_told(Time::START, &instruments);
        }
        if let Some(units) = &mut self.multi_function.unit {
            units.pages_mut().new_flight();
        }
        self.counted.strip.new_flight();
        // What the units say is watched as after new power: ANN-343.
        self.counted.utility.messages_mut().system = SystemMessages::default();
    }

    /// Hears of an event. What was measured before it is no longer taken.
    pub fn hear(&mut self, event: &Event) -> Result<(), OtherNumber> {
        self.gate.hear(event)?;
        self.is_fresh = false;
        // What was asked for before it is not to come after it.
        self.tuning.forget();
        self.coupled.forget(event.what == Happening::ClockSet);
        self.audio.forget(event.what == Happening::ClockSet);
        if let Some(units) = &mut self.multi_function.unit {
            units.pages_mut().let_go();
        }
        self.counted.transponder.forget();
        self.counted.crew.alerts.forget();
        self.counted.utility.messages_mut().system.forget();
        self.counted.instruments.dme.forget();
        for unit in self.flight_units() {
            unit.forget();
        }
        if event.what == Happening::Rewind {
            self.counted.plan.hear_rewind();
        }
        if event.what == Happening::ClockSet {
            self.clock = Clock::new();
            self.last = None;
            self.counted.plan.hear_clock_set();
            self.counted.instruments.hear_clock_set();
            self.counted.traffic.hear_clock_set();
        }
        Ok(())
    }

    /// The active flight plan, which both displays show, and the leg of it that is flown. It is lost when
    /// neither of them has power.
    #[must_use]
    pub const fn navigation(&self) -> &Navigation {
        self.counted.plan.navigation()
    }

    /// The crew alerts. They are of the system and not of one display, and are gone when neither has power.
    #[must_use]
    pub const fn crew_alerts(&self) -> &CrewAlerts {
        &self.counted.crew.alerts
    }

    /// Whether this display is in reversion: it shows the flight instruments beside the engine strip.
    #[must_use]
    pub const fn is_in_reversion(&self, which: Display) -> bool {
        self.reversion.mode(which).is_on
    }

    /// The flight display, if it works.
    #[must_use]
    pub fn flight_display(&self) -> Option<Running<'_>> {
        self.flight.running()
    }

    /// The multi-function display while it shows its pages: it works, is not in reversion, and the crew has read the
    /// page that it begins with.
    #[must_use]
    pub fn multi_function_display(&self) -> Option<Running<'_, MultiFunctionUnit>> {
        match self.screen(Display::MultiFunction) {
            Some(Screen::Pages(running)) => Some(running),
            _ => None,
        }
    }

    /// What this display shows, if it works.
    #[must_use]
    pub fn screen(&self, which: Display) -> Option<Screen<'_>> {
        if which == Display::Flight {
            return self.flight.running().map(Screen::Flight);
        }
        let Running { unit, steps } = self.multi_function.running()?;
        Some(unit.screen(steps))
    }
}

#[cfg(test)]
mod tests;
