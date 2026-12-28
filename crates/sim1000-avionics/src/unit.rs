// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the unit of the flight display knows and remembers, step by step.
//!
//! It changes in a step and nowhere else, so a picture of it can be drawn twice, late or not at all,
//! and a flight that is taken back repeats itself.
//!
//! Not here yet: the choice of another sensor, what the audio panel says of who transmits, and most of what
//! the softkeys do. Such a key is there and subdued, as one that does nothing now.

use avionics_base::readings::{AltimeterSetting, Bearing, PressureUnit, Readings, UnitKind};
use avionics_base::step::Tick;
use avionics_base::time::Time;
use avionics_plan::Here;
use avionics_systems::selected::SelectedHeading;

use crate::airspeed_trend::AirspeedTrend;
use crate::alerts_window::Alerts;
use crate::bearings::{self, Bearings};
use crate::deck::DeckError;
use crate::engine_strip::{Counted, is_dark};
use crate::flight_display::{FlightDisplay, HeightUnit};
use crate::glideslope;
use crate::integrity::Watch;
use crate::menu::MenusError;
use crate::navigation_source::{Courses, Source};
use crate::navigation_status::NavigationStatus;
use crate::plan_list::PlanList;
use crate::plan_work::PlanWork;
use crate::selected_altitude::{Alerter, LARGE, SMALL};
use crate::softkeys::levels::Levels;
use crate::softkeys::{Display, NORMAL, SoftkeysError};
use crate::speed_references::References;
use crate::temperatures::Temperatures;
use crate::transponder::{self, Panel};
use crate::tuning::{self, Tuning};
use crate::unusual_attitude;
use crate::user_page::here;
use crate::wind_box::{self, Flown};

use readout::{altitude, first, marker};
pub(crate) use readout::{once_round, told, track, true_airspeed, variation};

/// What a hand does on the bezel of a display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Act {
    /// Presses the softkey in this slot, counted from 1 at the left.
    Softkey(u8),
    /// Turns the large ring of the knob for course and altimeter by so many clicks, to the right positive.
    AltimeterSetting(i8),
    /// Selects this altimeter setting as it is, for a simulator cockpit that reports finished values.
    /// Clamped to the knob's range and retained as the canonical setting while shown in the active unit.
    SelectAltimeter(AltimeterSetting),
    /// Turns the small ring of the knob for course and altimeter by so many clicks of a degree, to the right
    /// positive.
    SelectedCourse(i8),
    /// Selects this magnetic course for a navigation radio (`1` or `2`), whole degrees `0..=360`.
    /// Values with `degrees > 360` or `nav` outside `1..=2` change nothing; `0` and `360` are both north.
    SelectCourse {
        /// The navigation radio, counted from one.
        nav: u8,
        /// Whole degrees from magnetic north (`0` and `360` are north).
        degrees: u16,
    },
    /// Pushes this knob.
    PushCourse,
    /// Turns the knob of the selected heading by so many clicks of a degree, to the right positive.
    SelectedHeading(i8),
    /// Pushes this knob.
    PushHeading,
    /// Selects this heading, whole degrees from magnetic north: 0 and 360 are both north. More than that
    /// changes nothing. No bezel does so, but the cockpit of a simulator that tells finished values.
    SelectHeading(u16),
    /// Turns the large ring of the knob for the selected altitude by so many clicks, to the right positive.
    LargeAltitude(i8),
    /// Turns its small ring.
    SmallAltitude(i8),
    /// Selects this altitude in feet as it is, for the same cockpits. One that the knob does not reach
    /// changes nothing.
    SelectAltitude(i32),
    /// Turns the large ring of the knob that chooses among groups and pages, to the right positive.
    LargeFms(i8),
    /// Turns its small ring.
    SmallFms(i8),
    /// Pushes this knob.
    PushFms,
    /// Presses the key that confirms.
    Enter,
    /// Presses the key that takes back.
    Clear,
    /// Lets that key go. How long it was held the unit finds out by its own clock.
    ClearReleased,
    /// Presses the key for the menu.
    Menu,
    /// Presses the key for the flight plan.
    FlightPlan,
    /// Works the knobs and the transfer keys of the radios.
    Radios(tuning::Hand),
}

/// Progress of one step on the flight display, kept while the deck dispatches hands in order.
pub(crate) struct FlightStep {
    keys: Result<(), SoftkeysError>,
    menus: Result<(), MenusError>,
}

/// The unit of the flight display.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlightUnit {
    shown: FlightDisplay,
    levels: Levels,
    /// It stays while the setting is that of the standard atmosphere.
    pressure: PressureUnit,
    /// Canonical altimeter setting retained across pressure-unit toggles to avoid rounding drift.
    altimeter: AltimeterSetting,
    alerts: Alerts,
    /// What the crew does with the flight plan. Its cursor is on for as long as its window is open.
    plan: PlanWork,
    selected: Alerter,
    heading: SelectedHeading,
    courses: Courses,
    bearings: Bearings,
    trend: AirspeedTrend,
    references: References,
    transponder: Panel,
    wind: wind_box::Choice,
    satellites: Watch,
}

impl FlightUnit {
    /// A unit that gets its power `now`. It knows nothing yet.
    #[must_use]
    pub fn new(now: Time) -> Self {
        let altimeter = AltimeterSetting::Standard.turned(0, PressureUnit::Inches);
        Self {
            shown: FlightDisplay {
                altimeter,
                selected_heading: SelectedHeading::NORTH.degrees(),
                ..FlightDisplay::default()
            },
            levels: Levels::new(Display::Flight, NORMAL, now),
            pressure: PressureUnit::Inches,
            altimeter,
            alerts: Alerts::default(),
            plan: PlanWork::default(),
            selected: Alerter::default(),
            heading: SelectedHeading::NORTH,
            courses: Courses::default(),
            bearings: Bearings::default(),
            trend: AirspeedTrend::default(),
            references: References::default(),
            transponder: Panel::default(),
            wind: wind_box::Choice::default(),
            satellites: Watch::default(),
        }
    }

    /// What its screen shows.
    #[must_use]
    pub const fn shown(&self) -> &FlightDisplay {
        &self.shown
    }

    /// Goes on to what the units say at `now`, after the crew has done `acts`, the first of them first.
    /// What has come of the messages for a later time the crew reads and deletes here, and it sets the timer:
    /// both are `counted`, as is the flight plan.
    ///
    /// There is an error only when a table in the build cannot be used. Everything else is up to date then
    /// too, and there are no softkeys or no menu.
    pub fn step(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        counted: &mut Counted,
        acts: impl IntoIterator<Item = Act>,
    ) -> Result<(), DeckError> {
        let mut step = self.begin_step(now);
        for act in acts {
            self.work_one(act, now, readings, counted, &mut step);
        }
        self.finish_step(now, readings, counted, step)
    }

    pub(crate) fn begin_step(&mut self, now: Time) -> FlightStep {
        let keys = self.levels.advance(now);
        self.transponder.advance(now, self.levels.open());
        FlightStep {
            keys,
            menus: Ok(()),
        }
    }

    pub(crate) fn work_one(
        &mut self,
        act: Act,
        now: Time,
        readings: &Readings<'_>,
        counted: &mut Counted,
        step: &mut FlightStep,
    ) {
        match act {
            Act::Softkey(slot) => {
                step.keys = step.keys.and(self.press(slot, now, counted));
            }
            Act::AltimeterSetting(clicks) => {
                self.altimeter = self.altimeter.turned(clicks, self.pressure);
                self.shown.altimeter = self.altimeter;
            }
            Act::SelectAltimeter(setting) => {
                let clamped = match setting {
                    AltimeterSetting::Standard => AltimeterSetting::Standard,
                    AltimeterSetting::InchesOfMercury { .. } => {
                        setting.turned(0, PressureUnit::Inches)
                    }
                    AltimeterSetting::Hectopascals { .. } => {
                        setting.turned(0, PressureUnit::Hectopascals)
                    }
                };
                self.altimeter = clamped;
                self.shown.altimeter = clamped.in_unit(self.pressure);
            }
            Act::SelectedCourse(clicks) => self.turn_course(clicks, counted),
            Act::SelectCourse { nav, degrees } => self.courses.select(nav, degrees),
            Act::PushCourse => self.centre_course(now, readings, counted),
            Act::SelectedHeading(clicks) => self.heading = self.heading.turned(clicks),
            Act::PushHeading => self.take_heading(now, readings),
            Act::SelectHeading(degrees) => self.select_heading(degrees),
            Act::LargeAltitude(clicks) => self.turn_altitude(clicks, LARGE),
            Act::SmallAltitude(clicks) => self.turn_altitude(clicks, SMALL),
            Act::SelectAltitude(feet) => self.selected.select(feet),
            Act::LargeFms(_) | Act::SmallFms(_) | Act::PushFms => {
                self.work_window(act, now, readings, counted);
            }
            Act::Enter | Act::Clear | Act::FlightPlan => {
                self.work_window(act, now, readings, counted);
            }
            Act::Menu => step.menus = step.menus.and(self.open_menu(counted)),
            // There is no window yet in which this would do anything.
            Act::ClearReleased => {}
            // The deck tunes for both displays.
            Act::Radios(_) => {}
        }
    }

    pub(crate) fn finish_step(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        counted: &Counted,
        step: FlightStep,
    ) -> Result<(), DeckError> {
        let messages = counted.utility.messages();
        let was_unusual = self.shown.is_unusual;
        self.read(now, readings, &counted.plan);
        if self.shown.is_unusual && !was_unusual {
            self.close_windows();
            self.levels.close(now);
        }
        let row = step
            .keys
            .and_then(|()| self.levels.row(|key| self.state(key, counted)));
        self.shown.softkeys = row.unwrap_or_default();
        Alerts::call(&mut self.shown.softkeys, messages, is_dark(now));
        counted.plan.name_key(&mut self.shown.softkeys);
        self.shown.alerts = self.alerts.window(messages);
        self.shown.references = self.references.window();
        self.shown.clocks.timer = counted.utility.timer();
        self.shown.clocks.time_of_day = counted.utility.time_of_day();
        self.shown.settings.speeds = self.references.speeds();
        self.shown.settings.flight_id = self.references.flight_id;
        row.map(|_| ())?;
        Ok(step.menus?)
    }

    /// Opens the menu of the window that is open.
    fn open_menu(&mut self, counted: &Counted) -> Result<(), MenusError> {
        self.references.open_menu();
        self.plan.open_menu(counted.plan.navigation())
    }

    /// Works the window that is open at the lower right, of which there is one at a time or none: the others
    /// do nothing then.
    fn work_window(&mut self, act: Act, now: Time, readings: &Readings<'_>, counted: &mut Counted) {
        let utility = &mut counted.utility;
        match act {
            Act::LargeFms(clicks) => {
                self.plan.large(clicks, counted.plan.navigation());
                self.references.go(clicks, utility);
                self.alerts.turn(clicks, utility.messages());
            }
            Act::SmallFms(clicks) => {
                self.plan.small(clicks, counted.plan.navigation());
                self.references.turn(clicks, utility);
                self.alerts.turn(clicks, utility.messages());
            }
            Act::Enter => {
                self.references.enter(utility);
                let here = Here {
                    at: here(readings, now),
                };
                self.plan
                    .enter(&mut counted.points, &mut counted.plan, here);
            }
            // That it closes the one of the plan where it has nothing else to do there is assumed.
            Act::Clear => {
                self.references.clear();
                if !self.plan.clear(counted.plan.navigation()) {
                    self.plan.leave();
                }
            }
            // Pressed again it closes the window. Basis: assumed, as with the softkeys of the others.
            Act::FlightPlan => {
                let opens = !self.plan.has_cursor() && !self.shown.is_unusual;
                self.close_windows();
                if opens {
                    self.plan.open();
                }
            }
            Act::PushFms => {
                self.references.close_menu();
                self.plan.close_menu();
            }
            _ => {}
        }
    }

    fn read(&mut self, now: Time, readings: &Readings<'_>, plan: &crate::flight_plan::FlightPlan) {
        let shown = &mut self.shown;
        shown.attitude = first(readings.attitude, UnitKind::Attitude, now);
        shown.is_unusual = unusual_attitude::is_unusual(&shown.attitude, shown.is_unusual);
        shown.heading = first(readings.heading, UnitKind::Attitude, now).magnetic;
        let air = first(readings.air, UnitKind::AirData, now);
        shown.airspeed = air.airspeed;
        shown.vertical_speed = air.vertical_speed;
        // By the setting as it was made: the one that is shown is rounded to the unit that is chosen.
        shown.altitude = altitude(air.pressure_altitude, self.altimeter);
        (shown.track, shown.ground_speed) = track(readings, now);
        shown.true_airspeed = true_airspeed(&air);
        shown.outside.temperatures = Temperatures::of(&air);
        shown.outside.wind = self.wind.shown(&Flown {
            heading: shown.heading,
            true_airspeed: shown.true_airspeed,
            track: shown.track,
            ground_speed: shown.ground_speed,
        });
        self.selected.step(now, shown.altitude.valid());
        shown.selected_altitude = self.selected.shown(now);
        shown.selected_heading = self.heading.degrees();
        let airframe = readings.airframe.map(|told| told.read_at(now));
        let on_ground = airframe.unwrap_or_default().on_ground.known();
        let altitude = shown.altitude.valid().map(|altitude| altitude.0);
        let minimum = &mut self.references.minimum;
        minimum.step(altitude, on_ground == Some(true));
        shown.settings.minimum = minimum.shown();
        shown.course = self.courses.shown(now, readings);
        shown.bearings = self.bearings.shown(now, readings, plan);
        let signal = self.courses.signal(now, readings);
        shown.glideslope = glideslope::beside(&shown.course, signal, shown.heading);
        shown.marker = marker(readings, now);
        shown.transponder = self.transponder.shown();
    }

    /// Goes on with what needs to see every step of the deck.
    pub(crate) fn follow(&mut self, tick: &Tick, readings: &Readings<'_>) {
        self.shown.airspeed_trend = self.trend.step(tick, readings.air);
    }

    /// Closes whichever window of the lower right corner is open.
    fn close_windows(&mut self) {
        self.alerts.close();
        self.references.close();
        self.plan.leave();
    }

    /// Shows where the flight plan of the deck leads, and the plan itself if its window is open.
    pub(crate) fn show_plan(&mut self, now: Time, readings: &Readings<'_>, counted: &Counted) {
        self.plan.lose_entry(counted.plan.navigation());
        let list = || PlanList::now(counted, readings, now, &self.plan);
        self.shown.plan = self.plan.has_cursor().then(list);
        let here = Here {
            at: here(readings, now),
        };
        let east = variation(readings, now).valid();
        let integrity = self.satellites.step(now, here.at.is_some());
        self.shown.navigation = NavigationStatus {
            integrity,
            ..NavigationStatus::of(&counted.plan, here, east)
        };
        if self.source() == Source::Satellites {
            self.shown.course = counted.plan.course(here.at, east).unwrap_or_default();
        }
    }

    /// What the navigation goes by.
    pub(crate) const fn source(&self) -> Source {
        self.courses.source()
    }

    /// Sets the unit for altitude and vertical speed on this display.
    pub(crate) const fn set_height_unit(&mut self, unit: HeightUnit) {
        self.shown.height_unit = unit;
    }

    /// Shows what the radios are tuned to.
    pub(crate) fn tune(&mut self, tuning: &Tuning) {
        let shown = &mut self.shown;
        tuning.show(&mut shown.navigation_radios, &mut shown.com_radios);
        // A needle of the station before is not to stand beside the frequency of the next one.
        let goes_to = |source| match source {
            Source::Radio(which) => tuning.goes_to(which),
            Source::Satellites => None,
        };
        if let Some(khz) = goes_to(shown.course.source) {
            shown.course.retune(khz);
            // Nor its glideslope: 02177-03b#s2-1-vertical-deviation has a word for a localizer without one.
            shown.glideslope = glideslope::beside(&shown.course, None, shown.heading);
        }
        for pointer in &mut shown.bearings {
            if let Some(its) = *pointer
                && let Some(khz) = goes_to(its.source)
            {
                *pointer = bearings::retuned(khz, its);
            }
        }
    }

    /// Takes over what the deck knows of the transponder.
    pub(crate) const fn lend(&mut self, transponder: transponder::Shared) {
        self.transponder.shared = transponder;
    }

    /// Gives it back, with what the crew has done here.
    pub(crate) const fn transponder(&self) -> transponder::Shared {
        self.transponder.shared
    }

    /// Resets flight-scoped minimum arming and altitude alerter state when a new flight begins.
    pub(crate) fn new_flight(&mut self) {
        self.references.minimum.new_flight();
        self.selected.new_flight();
        self.shown.settings.minimum = self.references.minimum.shown();
        self.shown.selected_altitude = self.selected.shown(Time::START);
    }

    /// Forgets what the crew has begun and not finished.
    pub(crate) const fn forget(&mut self) {
        self.transponder.forget();
    }

    /// Turns the course of what the navigation goes by.
    fn turn_course(&mut self, clicks: i8, counted: &mut Counted) {
        match self.source() {
            Source::Satellites => counted.plan.turn(clicks),
            Source::Radio(_) => self.courses.turn(clicks),
        }
    }

    /// Selects the course straight to its station or waypoint.
    fn centre_course(&mut self, now: Time, readings: &Readings<'_>, counted: &mut Counted) {
        match self.source() {
            Source::Satellites => counted.plan.centre(),
            Source::Radio(_) => self.courses.centre(now, readings),
        }
    }

    /// Goes over to another unit for the setting.
    fn choose(&mut self, unit: PressureUnit) {
        self.pressure = unit;
        self.shown.altimeter = self.altimeter.in_unit(unit);
    }

    /// Makes the present heading the selected one. Without a heading that stays as it is.
    fn take_heading(&mut self, now: Time, readings: &Readings<'_>) {
        let heading = first(readings.heading, UnitKind::Attitude, now).magnetic;
        let present = heading.valid().and_then(SelectedHeading::next_to);
        self.heading = present.unwrap_or(self.heading);
    }

    fn select_heading(&mut self, degrees: u16) {
        // A whole turn is no direction of its own.
        let into = (degrees <= 360).then_some(degrees % 360);
        let heading = into.and_then(|degrees| SelectedHeading::next_to(Bearing(degrees.into())));
        self.heading = heading.unwrap_or(self.heading);
    }

    /// Turns the selected altitude. The first click is counted from the altitude that is shown.
    fn turn_altitude(&mut self, clicks: i8, step: i32) {
        let altitude = self.shown.altitude.valid();
        let minimum = self.references.minimum.shown();
        let minimum = minimum.map(|minimum| i32::from(minimum.feet));
        let unit = self.shown.height_unit;
        self.selected.turn(clicks, step, unit, altitude, minimum);
    }
}

mod keys;
mod readout;
#[cfg(test)]
mod tests;
