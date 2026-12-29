// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The units of this flight deck, which go on together, a step at a time.

use core::time::Duration;

use avionics_base::navdata::NavDb;
use avionics_base::readings::{Feet, PressureUnit, Readings, UnitKind};
use avionics_base::step::{Clock, Event, Gate, HandedOver, Happening, OtherNumber, StepError};
use avionics_base::time::Time;
use avionics_base::transponder::Squawk;
use avionics_base::tuning::Tune;

use crate::altimeter::Altimeter;
use crate::engine_strip::Counted;
use crate::flight_display::HeightUnit;
use crate::flight_plan::{Navigation, Turns, Variation};
use crate::gauges::GaugesError;
use crate::menu::MenusError;
use crate::multi_function_unit::MultiFunctionUnit;
use crate::navigation_source::Source;
use crate::pages::PagesError;
use crate::reach;
use crate::softkeys::{Display, SoftkeysError};
use crate::transponder;
use crate::tuning::Tuning;
use crate::unit::{self, Act, FlightUnit};
use crate::user_page::here;
use crate::user_points::UserPoints;
use crate::waypoint::Index;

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
    /// Where the crew finds a waypoint, those nearest to the aircraft first.
    pub(crate) fn index(&self, points: &'a UserPoints) -> Index<'a> {
        Index::new(points, self.database, here(self.readings, self.now))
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
    /// The step was taken, and no engine gauge flashes.
    #[error(transparent)]
    Gauges(#[from] GaugesError),
    /// The step was taken, and there is no page menu.
    #[error(transparent)]
    Menus(#[from] MenusError),
}

/// The units. A copy goes on as the original does, so a host that takes a flight back keeps copies. The
/// flight plan and the waypoints of the crew make it large, some 175 kilobytes: keep it behind a pointer.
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
    counted: Counted,
    /// The last step on this clock.
    last: Option<Time>,
    /// Installation unit for altitude and vertical speed; outlasts flight display power cycles.
    height_unit: HeightUnit,
    /// The altimeter setting, one for both displays. It outlives a loss of power of the flight display alone,
    /// and is forgotten when both are dark. Basis: assumed for both.
    altimeter: Altimeter,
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

/// Either display sets the one altimeter and selects the one heading, altitude and course, for which the
/// unit of the flight display works. While that is dark the deck sets the altimeter itself.
const fn is_shared_on_flight(act: Act) -> bool {
    matches!(
        act,
        Act::AltimeterSetting(_)
            | Act::SelectAltimeter(_)
            | Act::SelectedCourse(_)
            | Act::SelectCourse { .. }
            | Act::PushCourse
            | Act::SelectedHeading(_)
            | Act::PushHeading
            | Act::SelectHeading(_)
            | Act::LargeAltitude(_)
            | Act::SmallAltitude(_)
            | Act::SelectAltitude(_)
    )
}

/// Runs `hands` in slice order against whichever displays have power.
fn dispatch_hands(
    tuning: &mut Tuning,
    counted: &mut Counted,
    hands: &[Hand],
    given: Given<'_>,
    left: &mut Option<(&mut FlightUnit, unit::FlightStep)>,
    right: &mut Option<(&mut MultiFunctionUnit, Result<(), DeckError>)>,
) {
    for hand in hands {
        let works = match hand.on {
            Display::Flight => left.is_some(),
            Display::MultiFunction => right.is_some(),
        };
        if !works {
            continue;
        }
        if let Act::Radios(does) = hand.act {
            tuning.work(hand.on, does, given.now);
            continue;
        }
        let to_flight = hand.on == Display::Flight
            || (hand.on == Display::MultiFunction && is_shared_on_flight(hand.act));
        // The radio that is the source hears the station before while it goes to another one.
        let goes_away =
            |source| matches!(source, Source::Radio(which) if tuning.goes_to(which).is_some());
        let is_in_vain =
            |unit: &FlightUnit| matches!(hand.act, Act::PushCourse) && goes_away(unit.source());
        if to_flight
            && let Some((unit, step)) = left.as_mut()
            && !is_in_vain(unit)
        {
            unit.work_one(hand.act, given, counted, step);
            tuning.go_by(unit.source());
        }
        if hand.on == Display::MultiFunction
            && let Some((unit, went)) = right.as_mut()
        {
            *went = went.and(unit.work_one(hand.act, given, counted));
            if let Some((window, place)) = unit.take_loaded() {
                tuning.load(window, place, given.now);
            }
        }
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
            counted,
            last,
            height_unit,
            altimeter,
        } = source;
        self.clock.clone_from(clock);
        self.gate.clone_from(gate);
        self.flight.clone_from(flight);
        self.multi_function.clone_from(multi_function);
        self.tuning = *tuning;
        self.transponder = *transponder;
        self.paused = *paused;
        self.counted.copy_from(counted);
        self.last = *last;
        self.height_unit = *height_unit;
        self.altimeter = *altimeter;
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
        let readings = self.gate.take(handed)?;
        let tick = self.clock.tick(now)?;
        self.paused = false;
        let last = self.last.replace(now).unwrap_or(now);
        self.counted.count(last, now, readings);
        let power = Display::ALL.map(|which| reach::has_power(readings, which.number(), now));
        let [flight, multi_function] = power;
        if !flight {
            self.go_without_flight_display(multi_function, hands);
        }
        let altitude = self.altitude(now, readings, flight);
        self.counted.plan.follow(now, readings, altitude, database);
        self.counted
            .utility
            .step(&tick, readings, flight || multi_function);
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
        dispatch_hands(
            &mut self.tuning,
            &mut self.counted,
            hands,
            given,
            &mut left,
            &mut right,
        );
        self.tuning.finish(now, power);
        let mut went = Ok(());
        if let Some((unit, step)) = left {
            went = unit.finish_step(now, readings, &self.counted, step);
            unit.follow(&tick, readings);
            unit.show_plan(given, &self.counted);
            self.transponder = unit.transponder();
            self.altimeter = unit.altimeter();
            self.tuning.go_by(unit.source());
            unit.tune(&self.tuning);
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

    /// The altimeter setting is then in the hands of the other display, and without any the deck forgets what the crew
    /// has entered.
    fn go_without_flight_display(&mut self, has_other: bool, hands: &[Hand]) {
        if has_other {
            self.set_altimeter(hands);
        } else {
            self.counted.plan.clear();
            self.counted.points.lose_power();
            self.altimeter = Altimeter::default();
        }
    }

    /// Does what `hands` do at the altimeter while the flight display is dark and the other one has power,
    /// whose knob sets it too: 02177-03b#s1-2-pfd-mfd-controls. A finished setting stands for a knob of the
    /// simulator, which is on neither bezel. A click is a hundredth of an inch, as on a flight display that
    /// begins. Basis: assumed for the click.
    fn set_altimeter(&mut self, hands: &[Hand]) {
        for hand in hands {
            let is_finished = matches!(hand.act, Act::SelectAltimeter(_));
            if hand.on == Display::MultiFunction || is_finished {
                self.altimeter.work(hand.act, PressureUnit::Inches);
            }
        }
    }

    /// What the altimeter shows, by which a leg ends: what the `flight` display has shown last, if that has
    /// power, so that no leg ends by an altitude the crew has not seen there. While it is dark the altitude
    /// comes from the air data by the setting of the deck.
    fn altitude(&self, now: Time, readings: &Readings<'_>, flight: bool) -> Option<Feet> {
        if flight {
            return self.flight.unit.as_ref()?.shown().altitude.valid();
        }
        let air = unit::told(readings.air, UnitKind::AirData, 1, now);
        unit::altitude(air.pressure_altitude, self.altimeter.setting()).valid()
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

    /// Resets flight-scoped state when a new flight begins, keeping power, engine hours, and user waypoints.
    pub fn new_flight(&mut self) {
        self.transponder.new_flight();
        if let Some(unit) = &mut self.flight.unit {
            unit.new_flight();
        }
        if let Some(unit) = &mut self.multi_function.unit {
            unit.new_flight();
        }
    }

    /// Hears of an event. What was measured before it is no longer taken.
    pub fn hear(&mut self, event: &Event) -> Result<(), OtherNumber> {
        self.gate.hear(event)?;
        // What was asked for before it is not to come after it.
        self.tuning.forget();
        if let Some(unit) = &mut self.multi_function.unit {
            unit.let_go();
        }
        self.transponder.forget();
        if let Some(unit) = &mut self.flight.unit {
            unit.forget();
        }
        if event.what == Happening::ClockSet {
            self.clock = Clock::new();
            self.last = None;
        }
        Ok(())
    }

    /// The active flight plan, which both displays show, and the leg of it that is flown. It is lost when
    /// neither of them has power.
    #[must_use]
    pub const fn navigation(&self) -> &Navigation {
        self.counted.plan.navigation()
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
