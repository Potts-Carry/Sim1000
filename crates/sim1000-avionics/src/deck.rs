// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The units of this flight deck, which go on together, a step at a time.

use core::time::Duration;

use avionics_base::navdata::NavDb;
use avionics_base::readings::Readings;
use avionics_base::step::{
    Clock, Event, Gate, HandedOver, Happening, OtherNumber, StepError, Tick,
};
use avionics_base::time::Time;
use avionics_base::transponder::Squawk;
use avionics_base::tuning::Tune;

use crate::altimeter::Altimeter;
use crate::chimes::{Chime, Sounds};
use crate::crew_alerts::CrewAlerts;
use crate::crew_alerts::causes::Watched;
use crate::engine_strip::Counted;
use crate::faults::Faults;
use crate::flight_display::HeightUnit;
use crate::flight_plan::{FlightPlan, Navigation, Turns, Variation};
use crate::gauges::GaugesError;
use crate::menu::MenusError;
use crate::multi_function_unit::MultiFunctionUnit;
use crate::navigation_source::Source;
use crate::pages::PagesError;
use crate::reach;
use crate::setup::{Qfe, Setup};
use crate::softkeys::{Display, SoftkeysError};
use crate::system_messages::SystemMessages;
use crate::transponder;
use crate::tuning::Tuning;
use crate::unit::{Act, FlightUnit};
use crate::user_points::UserPoints;
use crate::waypoint::Index;
use above_sea::Reference;

mod above_sea;
mod hands;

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
}

/// The units. A copy goes on as the original does, so a host that takes a flight back keeps copies. The
/// flight plan and the waypoints of the crew make it large, some 200 kilobytes: keep it behind a pointer.
/// Handed on by value it goes over the stack, so it is made there once, and all else is written where it
/// lies: see [`copy_from`](Self::copy_from).
#[derive(Debug, PartialEq, Default)]
pub struct Deck {
    clock: Clock,
    gate: Gate,
    flight: Place<FlightUnit>,
    multi_function: Place<MultiFunctionUnit>,
    tuning: Tuning,
    transponder: transponder::Shared,
    paused: bool,
    /// What sounds once has not been told since the last step, and nothing has come between.
    is_fresh: bool,
    counted: Counted,
    /// The last step on this clock.
    last: Option<Time>,
    /// Installation unit for altitude and vertical speed; outlasts flight display power cycles.
    height_unit: HeightUnit,
    /// The altimeter setting, one for both displays. It outlives a loss of power of the flight display alone,
    /// and is forgotten when both are dark. Basis: assumed for both.
    altimeter: Altimeter,
    /// By what the altitude above the sea goes.
    reference: Reference,
}

/// Where a display is built in.
#[derive(Debug, Clone, PartialEq)]
struct Place<U> {
    /// None without power.
    unit: Option<U>,
    steps: u64,
}

impl<U> Default for Place<U> {
    fn default() -> Self {
        let (unit, steps) = (None, 0);
        Self { unit, steps }
    }
}

/// A display that has power.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Running<'a, U = FlightUnit> {
    /// What it knows and shows.
    pub unit: &'a U,
    /// How many steps the units in its place have taken. It goes on when one gets its power back. When
    /// it stands still and the deck is not [paused](Deck::is_paused), nothing works there and the picture
    /// is not to be believed.
    pub steps: u64,
}

impl<U> Place<U> {
    /// The unit that takes the next step: the one that is there, or a `new` one. There is none without
    /// `power`.
    fn next(&mut self, power: bool, new: impl FnOnce() -> U) -> Option<&mut U> {
        if !power {
            self.unit = None;
            return None;
        }
        self.steps = self.steps.wrapping_add(1);
        Some(self.unit.get_or_insert_with(new))
    }

    fn running(&self) -> Option<Running<'_, U>> {
        let steps = self.steps;
        self.unit.as_ref().map(|unit| Running { unit, steps })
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
            tuning,
            transponder,
            paused,
            is_fresh,
            counted,
            last,
            height_unit,
            altimeter,
            reference,
        } = source;
        self.clock.clone_from(clock);
        self.gate.clone_from(gate);
        self.flight.clone_from(flight);
        self.multi_function.clone_from(multi_function);
        self.tuning = *tuning;
        self.transponder = *transponder;
        self.paused = *paused;
        self.is_fresh = *is_fresh;
        self.counted.copy_from(counted);
        self.last = *last;
        self.height_unit = *height_unit;
        self.altimeter = *altimeter;
        self.reference = *reference;
    }

    /// Sets the installation unit for altitude and vertical speed. Applies immediately if powered and
    /// persists across flight display power cycles.
    pub const fn set_height_unit(&mut self, unit: HeightUnit) {
        self.height_unit = unit;
        if let Some(flight) = &mut self.flight.unit {
            flight.set_height_unit(unit);
        }
    }

    /// The installation unit for altitude and vertical speed.
    #[must_use]
    pub const fn height_unit(&self) -> HeightUnit {
        self.height_unit
    }

    /// Puts it into an aircraft whose engine has been in service for so long. The default has a new one.
    pub const fn set_engine_in_service(&mut self, in_service: Duration) {
        self.counted.in_service = in_service;
    }

    /// Lets it know by this how far magnetic north is from true north at any place. Without it no leg of the
    /// flight plan has a course.
    pub const fn set_variation(&mut self, variation: Variation) {
        self.counted.plan.variation = variation;
    }

    /// Puts it into an aircraft that turns so from one leg to the next. The default is [`Turns::USUAL`].
    pub const fn set_turns(&mut self, turns: Turns) {
        self.counted.plan.turns = turns;
    }

    /// How far magnetic north is from true north, by what the host has given.
    #[must_use]
    pub const fn variation(&self) -> Variation {
        self.counted.plan.variation
    }

    /// Gives it these waypoints of the crew in place of its own. The temporary ones among them went with the
    /// power.
    pub fn take_user_points(&mut self, points: &UserPoints) {
        self.counted.points.clone_from(points);
        self.counted.points.lose_power();
    }

    /// The waypoints of the crew. A host keeps those that are not temporary from one flight to the next.
    #[must_use]
    pub const fn user_points(&self) -> &UserPoints {
        &self.counted.points
    }

    /// Gives it what the crew has set on the pages for that, in place of its own. What says that the altimeter shows
    /// heights above a field stays its own, because its altimeter setting does.
    pub const fn take_setup(&mut self, setup: Setup) {
        let qfe = self.counted.setup.qfe;
        self.counted.setup = Setup { qfe, ..setup };
    }

    /// What the crew has set on the pages for that. A host keeps it from one flight to the next.
    #[must_use]
    pub const fn setup(&self) -> &Setup {
        &self.counted.setup
    }

    /// Takes what the units report of themselves from now on: whoever hands over the readings knows it. It stays
    /// until something else is reported, also over a loss of power, and with a new flight.
    pub const fn take_faults(&mut self, faults: Faults) {
        self.counted.faults = faults;
    }

    /// How long the engine has been in service. A host keeps it from one flight to the next.
    #[must_use]
    pub const fn engine_in_service(&self) -> Duration {
        self.counted.in_service
    }

    /// Goes on to `now`: with what the units of the aircraft say, handed over since the last event, and
    /// with what the crew has done since the last step, the first of it first. In the `database` it looks for
    /// the waypoints that the crew enters; a flight plan has what it took from there and does not ask again.
    /// The same flight needs the same database to go the same way.
    ///
    /// A display without power forgets what is its own and begins anew when the power is back. What a hand
    /// does on it is lost. The altimeter setting is that of the deck, and stays while either has power.
    pub fn step(
        &mut self,
        now: Time,
        handed: HandedOver<&Readings<'_>>,
        hands: &[Hand],
        database: &dyn NavDb,
    ) -> Result<(), DeckError> {
        let (tick, readings) = self.begin(now, handed)?;
        let last = self.last.replace(now).unwrap_or(now);
        self.counted.count(last, now, readings);
        let power = Display::ALL.map(|which| reach::has_power(readings, which.number(), now));
        let [flight, multi_function] = power;
        let has_power = flight || multi_function;
        if !flight {
            self.go_without_flight_display(multi_function, hands);
        }
        let altitude = self.altitude_above_sea(now, readings, flight);
        self.counted.fly(now, readings, altitude, database);
        self.counted.utility.step(&tick, readings, has_power);
        self.tuning.hear(now, readings, power);
        self.transponder.hear(now, readings);
        let height_unit = self.height_unit;
        let mut left = self
            .flight
            .next(flight, || {
                let mut unit = FlightUnit::new(now);
                unit.set_height_unit(height_unit);
                unit
            })
            .map(|u| {
                u.lend(self.transponder, self.altimeter);
                let step = u.begin_step(now);
                (u, step)
            });
        let mut right = self
            .multi_function
            .next(multi_function, || MultiFunctionUnit::new(now))
            .map(|u| {
                let went = u.begin_step(now);
                (u, went)
            });
        let given = Given {
            now,
            readings,
            database,
        };
        hands::dispatch(
            &mut self.tuning,
            &mut self.counted,
            hands,
            given,
            &mut left,
            &mut right,
        );
        self.tuning.finish(now, power);
        // After the hands: what the crew acknowledges is what it has seen.
        let courses = left.as_ref().map(|(unit, _)| unit.selected_courses());
        let counted = &mut self.counted;
        let watched = counted.watch([last, now], readings, courses, has_power);
        let mut went = watched.map_err(DeckError::from);
        if let Some((unit, step)) = left {
            went = went.and(unit.finish_step(now, readings, &mut self.counted, step));
            unit.follow(&tick, readings);
            unit.show_plan(given, &self.counted);
            self.transponder = unit.transponder();
            self.altimeter = unit.altimeter();
            self.tuning.go_by(unit.source());
            unit.tune(&self.tuning, given, &self.counted);
        } else {
            self.tuning.go_by(Source::Satellites);
        }
        if let Some((unit, mfd_went)) = right {
            went = went.and(unit.finish_step(now, readings, &mut self.counted, mfd_went));
            unit.show_plan(given, &self.counted);
            unit.tune(&self.tuning);
        }
        went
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

    /// The altimeter setting is then in the hands of the other display, and without any the deck forgets what the crew
    /// has entered.
    fn go_without_flight_display(&mut self, has_other: bool, hands: &[Hand]) {
        if has_other {
            self.set_altimeter(hands);
        } else {
            self.counted.plan.clear();
            self.counted.points.lose_power();
            self.altimeter = Altimeter::default();
            self.counted.setup.qfe = Qfe::NONE;
        }
    }

    /// What the last step asks of the radios. Only a hand on a knob or a transfer key makes it ask. A
    /// host hands this on after each step, once: what is lost is not asked for again.
    pub fn asks(&self) -> impl Iterator<Item = Tune> + use<> {
        self.tuning.asks()
    }

    /// What the last step asks of the transponder. A host hands it on as it does with what
    /// [`asks`](Self::asks) gives, once.
    #[must_use]
    pub fn squawks(&self) -> Option<Squawk> {
        self.transponder.squawks()
    }

    /// What the crew is to hear after the last step. A host tells it to whatever makes sounds, after each step taken:
    /// a chime that repeats goes on until this no longer tells it, as it is while the simulation stands still. What
    /// sounds once is not told after an event. A host without sound leaves it.
    #[must_use]
    pub fn sounds(&self) -> Sounds {
        if self.paused || self.counted.utility.messages().system.is_mute() {
            return Sounds::default();
        }
        let flight = self.flight.unit.as_ref().filter(|_| self.is_fresh);
        let flight = flight.map(FlightUnit::sounds);
        let tests = self.multi_function.unit.as_ref();
        let chime = Chime::of(&self.counted.crew.alerts)
            .or_else(|| tests?.tests_tone().then_some(Chime::Once));
        Sounds {
            chime: chime.filter(|chime| self.is_fresh || *chime == Chime::Repeats),
            ..flight.unwrap_or_default()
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
    /// setting, and what is set on the pages for that. The crew alerts are watched as after new power: ANN-337.
    pub fn new_flight(&mut self) {
        self.counted.plan.new_flight();
        self.transponder.new_flight();
        self.counted.crew = Watched::default();
        if let Some(unit) = &mut self.flight.unit {
            unit.new_flight();
        }
        if let Some(unit) = &mut self.multi_function.unit {
            unit.new_flight();
        }
        // What the units say is watched as after new power: ANN-343.
        self.counted.utility.messages_mut().system = SystemMessages::default();
    }

    /// Hears of an event. What was measured before it is no longer taken.
    pub fn hear(&mut self, event: &Event) -> Result<(), OtherNumber> {
        self.gate.hear(event)?;
        self.is_fresh = false;
        // What was asked for before it is not to come after it.
        self.tuning.forget();
        if let Some(unit) = &mut self.multi_function.unit {
            unit.let_go();
        }
        self.transponder.forget();
        self.counted.crew.alerts.forget();
        self.counted.utility.messages_mut().system.forget();
        if let Some(unit) = &mut self.flight.unit {
            unit.forget();
        }
        if event.what == Happening::ClockSet {
            self.clock = Clock::new();
            self.last = None;
            self.counted.plan.hear_clock_set();
            self.reference.hear_clock_set();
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

    /// The flight display, if it has power.
    #[must_use]
    pub fn flight_display(&self) -> Option<Running<'_>> {
        self.flight.running()
    }

    /// The multi-function display, if it has power.
    #[must_use]
    pub fn multi_function_display(&self) -> Option<Running<'_, MultiFunctionUnit>> {
        self.multi_function.running()
    }
}

#[cfg(test)]
mod tests;
