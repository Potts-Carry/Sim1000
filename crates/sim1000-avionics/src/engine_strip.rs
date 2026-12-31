// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the strip at the left of the multi-function display, and in reversion of either one, shows of engine, fuel
//! and electricity.
//!
//! The aircraft has one engine of four cylinders, two tanks, two buses and two batteries. What is
//! built in and tells nothing has no value here and is crossed out; it is never left out.
//!
//! Not here yet: the range.

use core::num::NonZeroU8;
use core::time::Duration;

use avionics_base::navdata::NavDb;
use avionics_base::readings::{
    Battery, Celsius, Cylinder, Engine, Failure, Message, Quantity, Reading, Readings, State, Tank,
    Told, UnitKind,
};
use avionics_base::time::Time;

use crate::arrival;
use crate::autopilot::Protections;
use crate::crew_alerts::causes::Watched;
use crate::faults::{self, Faults};
use crate::flight_display::HeightUnit;
use crate::flight_plan::FlightPlan;
use crate::gauges::{Gauge, GaugesError, band};
use crate::instruments::Instruments;
use crate::integrity::augmentation::Augmentation;
use crate::map::Maps;
use crate::nearest::airspaces::{Airspaces, Heights};
use crate::setup::Setup;
use crate::setup::profiles::CrewProfiles;
use crate::strip::Strip;
use crate::submenu::Recent;
use crate::system_messages::SystemMessages;
use crate::system_messages::causes::Flown;
use crate::terrain::TerrainSystem;
use crate::totalizer::Totalizer;
use crate::traffic::TrafficSystem;
use crate::transponder;
use crate::turn_ahead;
use crate::unit::{has_broken, told};
use crate::user_points::UserPoints;
use crate::utility::Utility;
use crate::vertical_navigation::VerticalNavigation;

mod copied;

/// What a gallon of the fuel weighs. Basis: assumed; the usual figure for aviation gasoline.
const POUNDS_IN_A_GALLON: f64 = 6.0;
/// A value that is to be heeded is there for so long, and away for as long. Basis: assumed; the
/// original says that it flashes, and not how fast.
const FLASH_US: u64 = 500_000;
/// The number of the unit that hears the sensors, and of the engine.
const FIRST: NonZeroU8 = NonZeroU8::MIN;
/// The left and the right tank, the main and the essential bus, the main and the standby battery.
/// Basis: assumed for the buses and batteries; the originals do not number them.
const BOTH: [NonZeroU8; 2] = [FIRST, FIRST.saturating_add(1)];
/// How many cylinders the engine has.
pub(crate) const CYLINDERS: usize = 4;

/// A value beside a scale.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Pointer {
    /// Where it points, in the unit of the gauge. None when it is not known.
    pub at: Option<f32>,
    /// It is in a band of caution or warning, and in the dark half of its flashing.
    pub is_dark: bool,
}

/// The cylinder with the hottest exhaust.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hottest {
    /// Its number, from one.
    pub cylinder: NonZeroU8,
    /// The temperature of its exhaust in degrees Fahrenheit.
    pub fahrenheit: f32,
}

/// Something of each cylinder, from the first to the last.
pub type OfCylinders<T> = [T; CYLINDERS];

/// How hot a cylinder is, in degrees Fahrenheit.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CylinderHeat {
    /// Its exhaust.
    pub exhaust: Option<f32>,
    /// Its head.
    pub head: Option<f32>,
}

/// Which page the strip has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StripPage {
    /// That of the engine.
    #[default]
    Engine,
    /// That for leaning, with every cylinder.
    Lean,
    /// That of the system, with the fuel that is reckoned.
    System,
}

/// What the deck counts of the engine and its fuel and keeps for the crew on both displays, whether or not a display
/// has power. The default is a new engine and a totalizer that was reset.
#[derive(Debug, PartialEq)]
pub struct Counted {
    /// How long the engine has been in service.
    pub in_service: Duration,
    /// The fuel.
    pub fuel: Totalizer,
    /// The timers and the trip.
    pub utility: Utility,
    /// The waypoints of the crew.
    pub points: UserPoints,
    /// Those that it has taken last.
    pub(crate) recent: Recent,
    /// What the crew has set on the pages for that.
    pub setup: Setup,
    /// The corrections of the satellites, and from which services they may come.
    pub(crate) augmentation: Augmentation,
    /// The profiles of the crew, of which that of the active one is what is set.
    pub(crate) profiles: CrewProfiles,
    /// The active flight plan.
    pub(crate) plan: FlightPlan,
    /// The airspaces around the aircraft.
    pub(crate) airspaces: Airspaces,
    /// The way down to the altitudes of the plan.
    pub(crate) vertical: VerticalNavigation,
    /// Whether there is a memory in which that can be stored.
    pub(crate) can_store: bool,
    /// The crew alerts.
    pub(crate) crew: Watched,
    /// The faults that the units report, but for those that come with the readings.
    pub(crate) faults: Faults,
    /// What the flight instruments rest on.
    pub(crate) instruments: Instruments,
    /// The engine strip.
    pub(crate) strip: Strip,
    /// The transponder. What it has and was asked for outlives the power of both displays.
    pub(crate) transponder: transponder::Shared,
    /// The unit of altitude and vertical speed for which the aircraft is fitted.
    pub(crate) height_unit: HeightUnit,
    /// What the crew has chosen for the maps.
    pub(crate) maps: Maps,
    /// How what the autopilot keeps the aircraft away from its limits with stands.
    pub(crate) protections: Protections,
    /// Traffic advisory tracker and display controls.
    pub(crate) traffic: TrafficSystem,
    /// Terrain, obstacle, and sink-rate alerting state.
    pub(crate) terrain: TerrainSystem,
}

impl Counted {
    /// Goes on from the instant `last` to `now` with what alerts the crew.
    pub(crate) fn watch(
        &mut self,
        [last, now]: [Time; 2],
        readings: &Readings<'_>,
        (has_power, keys_stuck): (bool, [bool; 2]),
    ) -> Result<(), GaugesError> {
        let system = &mut self.utility.messages_mut().system;
        if has_power {
            let ground = self.plan.whereabouts(now, readings);
            let here = ground.either().here();
            let is_told = system.tells_of_an_idle_approach();
            let flown = Flown {
                courses: self.instruments.courses.selected(),
                is_reckoning: self.plan.is_reckoning(),
                arrival: arrival::nearness(&self.plan, here, self.setup.arrival),
                airspaces: self.airspaces.news(),
                turns_steeply: turn_ahead::is_steep(&self.plan, &ground.either()),
                is_out_of_reach: self.vertical.is_out_of_reach(),
                bar: self.vertical.bar(),
                lacks: self
                    .plan
                    .lacks(now, readings, (self.instruments.source(), is_told)),
                loss: self.plan.loss(),
                north: self.setup.units.north,
                keys_stuck,
                hold_expired: crate::hold_window::is_efc_expired(&self.plan, readings, now),
            };
            system.follow([last, now], readings, flown);
            system.hear(&self.faults.and(faults::reported(readings, now)));
        } else {
            *system = SystemMessages::default();
        }
        self.crew
            .follow([last, now], readings, (has_power, &self.protections))
    }
}

impl Default for Counted {
    // Inline so `Deck::default` writes the large fields straight into the caller's slot instead of a stack temp.
    #[inline(always)]
    fn default() -> Self {
        Self {
            in_service: Duration::ZERO,
            fuel: Totalizer::default(),
            utility: Utility::default(),
            points: UserPoints::NONE,
            recent: Recent::default(),
            setup: Setup::default(),
            augmentation: Augmentation::default(),
            profiles: CrewProfiles::default(),
            plan: FlightPlan::NONE,
            airspaces: Airspaces::NONE,
            vertical: VerticalNavigation::default(),
            can_store: false,
            crew: Watched::default(),
            faults: Faults::NONE,
            instruments: Instruments::default(),
            strip: Strip::default(),
            transponder: transponder::Shared::default(),
            height_unit: HeightUnit::default(),
            maps: Maps::default(),
            protections: Protections::default(),
            traffic: TrafficSystem::NONE,
            terrain: TerrainSystem::NONE,
        }
    }
}

impl Counted {
    /// Goes on along the plan, with the scale that the crew has chosen.
    pub(crate) fn fly(&mut self, now: Time, readings: &Readings<'_>, database: &dyn NavDb) {
        self.refer_to_the_sea(now);
        let altitude = self.altitude_above_sea(now, readings);
        self.augmentation.step(now, readings);
        let by = (database, self.setup.scale);
        self.plan.follow(now, readings, altitude, by);
        let air = told(readings.air, UnitKind::AirData, 1, now);
        let heights = Heights {
            above_sea: altitude.map(|altitude| altitude.0),
            pressure: air.pressure_altitude.valid().map(|altitude| altitude.0),
        };
        let ground = self.plan.whereabouts(now, readings);
        self.airspaces
            .follow(ground, heights, self.setup.airspaces, (database, now));
        let has_read = self.utility.messages().system.has_read(self.plan.loss());
        self.plan
            .follow_service(now, readings, &self.augmentation, has_read);
    }

    /// Takes the engine strip on to what the units say at `now`, after the hands and once a step, however many
    /// displays show it.
    pub(crate) fn read_strip(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
    ) -> Result<(), GaugesError> {
        self.strip
            .read(now, readings, (self.in_service, &self.fuel))
    }

    /// Counts from the instant `last` to `now`.
    pub(crate) fn count(&mut self, last: Time, now: Time, readings: &Readings<'_>) {
        self.in_service = aged(self.in_service, last, now, readings);
        let flow = engine(readings, now).fuel_flow.valid();
        if let (Some(flow), Some(passed)) = (flow, now.since(last)) {
            self.fuel.flow(flow.0 / POUNDS_IN_A_GALLON, passed);
        }
    }
}

/// Whether what flashes is in the dark half of it.
pub(crate) fn is_dark(now: Time) -> bool {
    !(now.micros() / FLASH_US).is_multiple_of(2)
}

/// What the strip shows. The default knows nothing.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct EngineStrip {
    /// The page that is open.
    pub page: StripPage,
    /// Turns of the propeller in a minute.
    pub speed: Pointer,
    /// Gallons in an hour.
    pub fuel_flow: Pointer,
    /// Pounds on a square inch.
    pub oil_pressure: Pointer,
    /// Degrees Fahrenheit.
    pub oil_temperature: Pointer,
    /// The exhaust gauge.
    pub exhaust: Option<Hottest>,
    /// Every cylinder, for the page for leaning.
    pub cylinders: OfCylinders<CylinderHeat>,
    /// The cylinder that is selected there. None when none was chosen and no exhaust is known.
    pub selected: Option<NonZeroU8>,
    /// While the assistance is on: the peak of each exhaust in degrees Fahrenheit, once it is found.
    pub peaks: Option<OfCylinders<Option<f32>>>,
    /// A value lies in a band of caution or warning, whether or not its pointer is dark.
    pub is_alarming: bool,
    /// Gallons in the left and the right tank.
    pub fuel: [Pointer; 2],
    /// Gallons that were used by the totalizer, and that remain. None while the fuel flow is not known.
    /// Basis: assumed; the original does not say what they show then.
    pub totalizer: Option<[f32; 2]>,
    /// How long the engine has been in service.
    pub in_service: Duration,
    /// The volts of the main and the essential bus.
    pub volts: [Option<f32>; 2],
    /// The amperes into the main and the standby battery.
    pub amperes: [Option<f32>; 2],
}

impl EngineStrip {
    /// What the units say at `now`, and what was counted: how long the engine was `in_service`, and its `fuel`.
    ///
    /// There is an error only when the table of the gauges cannot be used. Then nothing flashes.
    pub(crate) fn read(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        (in_service, fuel): (Duration, &Totalizer),
    ) -> Result<(), GaugesError> {
        let engine = engine(readings, now);
        let flow = engine.fuel_flow.valid();
        let of_oil = engine.oil_temperature.valid();
        let cylinders = cylinders(readings, now);
        *self = Self {
            page: self.page,
            speed: pointer(figure(engine.speed)),
            fuel_flow: pointer(flow.map(|flow| gallons(flow.0))),
            oil_pressure: pointer(oil_pressure(readings, now)),
            oil_temperature: pointer(of_oil.map(fahrenheit)),
            exhaust: hottest(&cylinders),
            cylinders,
            selected: self.selected,
            peaks: self.peaks,
            is_alarming: false,
            fuel: self::fuel(readings, now).map(pointer),
            totalizer: flow.map(|_| [fuel.used(), fuel.remaining()].map(|gallons| gallons as f32)),
            in_service,
            volts: volts(readings, now),
            amperes: amperes(readings, now),
        };
        self.flash(now)
    }

    /// Finds what is in a band of caution or warning, and puts it out in the dark half of the time.
    fn flash(&mut self, now: Time) -> Result<(), GaugesError> {
        let is_dark = is_dark(now);
        let [left, right] = &mut self.fuel;
        for (gauge, pointer) in [
            (Gauge::Rpm, &mut self.speed),
            (Gauge::FuelFlow, &mut self.fuel_flow),
            (Gauge::OilPressure, &mut self.oil_pressure),
            (Gauge::OilTemperature, &mut self.oil_temperature),
            (Gauge::FuelQuantity, left),
            (Gauge::FuelQuantity, right),
        ] {
            if let Some(at) = pointer.at {
                let alarming = band(gauge, at)?.is_some();
                pointer.is_dark = alarming && is_dark;
                self.is_alarming |= alarming;
            }
        }
        Ok(())
    }
}

/// How long an engine has been in service at `now`, when it was `before` at the instant `last`. It
/// ages while it turns. Basis: assumed; the original does not say when the hours are counted.
fn aged(before: Duration, last: Time, now: Time, readings: &Readings<'_>) -> Duration {
    let turns = is_turning(readings, now);
    let passed = now.since(last).filter(|_| turns).unwrap_or_default();
    before.saturating_add(passed)
}

/// Whether the engine is known to turn.
pub(crate) fn is_turning(readings: &Readings<'_>, now: Time) -> bool {
    let speed = engine(readings, now).speed.valid();
    speed.is_some_and(|speed| speed.0 >= 1.0)
}

const fn pointer(at: Option<f32>) -> Pointer {
    Pointer { at, is_dark: false }
}

fn figure<Q: Quantity>(reading: Reading<Q>) -> Option<f32> {
    reading.valid().map(|value| value.value() as f32)
}

fn fahrenheit(of: Celsius) -> f32 {
    (of.0 * 1.8 + 32.0) as f32
}

fn gallons(pounds: f64) -> f32 {
    (pounds / POUNDS_IN_A_GALLON) as f32
}

/// What the unit that hears the sensors says at `now` of the thing that `is_it`.
fn heard<T: Told>(messages: &[Message<T>], is_it: impl Fn(&T) -> bool, now: Time) -> Option<T> {
    let of_unit = messages.iter().filter(|message| {
        let unit = message.from().unit();
        unit.kind == UnitKind::EngineInterface && unit.number == FIRST.get()
    });
    of_unit.map(|told| told.read_at(now)).find(is_it)
}

fn engine(readings: &Readings<'_>, now: Time) -> Engine {
    let its = heard(readings.engines, |engine| engine.engine == FIRST, now);
    its.unwrap_or(Engine::of(FIRST))
}

/// How hot each cylinder is, as far as its sensors tell.
fn cylinders(readings: &Readings<'_>, now: Time) -> OfCylinders<CylinderHeat> {
    let mut all = OfCylinders::default();
    for (number, heat) in (1..=u8::MAX).filter_map(NonZeroU8::new).zip(&mut all) {
        let is_it = |told: &Cylinder| told.engine == FIRST && told.cylinder == number;
        if let Some(told) = heard(readings.cylinders, is_it, now) {
            *heat = CylinderHeat {
                exhaust: told.exhaust.valid().map(fahrenheit),
                head: told.head.valid().map(fahrenheit),
            };
        }
    }
    all
}

/// The cylinder with the hottest exhaust of those whose sensors tell something. Basis: derived;
/// 02177-03b#s3-1-monitoring-the-desired-cylinders-egt-and-cht says that the hottest one is sought
/// when none is chosen.
pub(crate) fn hottest(cylinders: &OfCylinders<CylinderHeat>) -> Option<Hottest> {
    // Of two that are as hot the first one stays.
    let hotter = |best: Option<Hottest>, next: Hottest| match best {
        Some(best) if best.fahrenheit >= next.fahrenheit => Some(best),
        _ => Some(next),
    };
    let numbers = (1..=u8::MAX).filter_map(NonZeroU8::new);
    let known = numbers.zip(cylinders).filter_map(|(cylinder, heat)| {
        let fahrenheit = heat.exhaust?;
        Some(Hottest {
            cylinder,
            fahrenheit,
        })
    });
    known.fold(None, hotter)
}

/// The oil pressure in pounds on a square inch.
pub(crate) fn oil_pressure(readings: &Readings<'_>, now: Time) -> Option<f32> {
    figure(engine(readings, now).oil_pressure)
}

/// The gallons in the left and the right tank.
pub(crate) fn fuel(readings: &Readings<'_>, now: Time) -> [Option<f32>; 2] {
    BOTH.map(|number| {
        let its = heard(readings.tanks, |tank: &Tank| tank.tank == number, now)?;
        its.fuel.valid().map(|fuel| gallons(fuel.0))
    })
}

/// The amperes into the main and the standby battery.
pub(crate) fn amperes(readings: &Readings<'_>, now: Time) -> [Option<f32>; 2] {
    BOTH.map(|number| {
        let is_it = |battery: &Battery| battery.battery == number;
        figure(heard(readings.batteries, is_it, now)?.current)
    })
}

/// Whether the unit that hears the sensors is silent. None when it never was there.
fn is_mute(readings: &Readings<'_>, now: Time) -> Option<bool> {
    let silent = State::Failed(Failure::Silent);
    let engine = heard(readings.engines, |engine| engine.engine == FIRST, now)?;
    Some(engine.speed.state() == silent)
}

/// Whether the unit that hears the sensors was heard and no longer is.
pub(crate) fn is_silent(readings: &Readings<'_>, now: Time) -> bool {
    is_mute(readings, now) == Some(true)
}

/// Whether the unit that hears the sensors works: it is there, not silent, and reports no fault of its own.
pub(crate) fn hears_sensors(readings: &Readings<'_>, now: Time) -> bool {
    is_mute(readings, now) == Some(false)
        && !has_broken(readings, UnitKind::EngineInterface, FIRST.get(), now)
}

/// The volts of the main and the essential bus. A bus tells them itself, but here they come through the
/// unit that hears the sensors: when that has failed or is silent, they are not known here.
pub(crate) fn volts(readings: &Readings<'_>, now: Time) -> [Option<f32>; 2] {
    if !hears_sensors(readings, now) {
        return [None; 2];
    }
    BOTH.map(|number| figure(told(readings.buses, UnitKind::Bus, number.get(), now).volts))
}

#[cfg(test)]
mod tests;
