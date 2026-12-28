// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the unit of the flight display knows and remembers, step by step.
//!
//! It changes in a step and nowhere else, so a picture of it can be drawn twice, late or not at all,
//! and a flight that is taken back repeats itself.
//!
//! Not here yet: the choice of another sensor, and most of what
//! the softkeys do. Such a key is there and subdued, as one that does nothing now.

use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{AltimeterSetting, Bearing, PressureUnit, Readings, UnitKind};
use avionics_base::step::Tick;
use avionics_base::time::Time;
use avionics_systems::selected::SelectedHeading;

use crate::airspeed_trend::AirspeedTrend;
use crate::alerts_window::{self, Alerts};
use crate::altimeter::Altimeter;
use crate::bearings::{self, Bearings};
use crate::chimes::Sounds;
use crate::crew_window::{self, Scroll};
use crate::dead_reckoning::Placed;
use crate::deck::{DeckError, Given};
use crate::direct_to::DirectTo;
use crate::engine_strip::{Counted, is_dark};
use crate::flight_display::{FlightDisplay, HeightUnit, Window};
use crate::glideslope;
use crate::integrity::Watch;
use crate::menu::MenusError;
use crate::navigation_source::{Course, Courses, Source};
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
use crate::voices::Saying;
use crate::wind_box::{self, Flown};

pub(crate) use readout::{altitude, magnetic, once_round, told, true_airspeed, variation};
use readout::{first, marker};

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
    /// Presses the key for the direct course to a waypoint.
    DirectTo,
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
    /// The deck lends it for each step.
    altimeter: Altimeter,
    alerts: Alerts,
    /// What the crew does with the flight plan. Its cursor is on for as long as its window is open.
    plan: PlanWork,
    direct: DirectTo,
    selected: Alerter,
    heading: SelectedHeading,
    courses: Courses,
    bearings: Bearings,
    trend: AirspeedTrend,
    references: References,
    transponder: Panel,
    wind: wind_box::Choice,
    satellites: Watch,
    crew: Scroll,
}

impl FlightUnit {
    /// A unit that gets its power `now`. It knows nothing yet.
    #[must_use]
    pub fn new(now: Time) -> Self {
        let altimeter = Altimeter::default();
        Self {
            shown: FlightDisplay {
                altimeter: altimeter.setting(),
                selected_heading: SelectedHeading::NORTH.degrees(),
                ..FlightDisplay::default()
            },
            levels: Levels::new(Display::Flight, NORMAL, now),
            pressure: PressureUnit::Inches,
            altimeter,
            alerts: Alerts::default(),
            plan: PlanWork::default(),
            direct: DirectTo::default(),
            selected: Alerter::default(),
            heading: SelectedHeading::NORTH,
            courses: Courses::default(),
            bearings: Bearings::default(),
            trend: AirspeedTrend::default(),
            references: References::default(),
            transponder: Panel::default(),
            wind: wind_box::Choice::default(),
            satellites: Watch::default(),
            crew: Scroll::default(),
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
    /// There is no database here: the [deck](crate::deck::Deck::step) is given one for both displays.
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
        let given = Given {
            now,
            readings,
            database: &EmptyNavDb,
        };
        for act in acts {
            self.work_one(act, given, counted, &mut step);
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
        given: Given<'_>,
        counted: &mut Counted,
        step: &mut FlightStep,
    ) {
        let Given { now, readings, .. } = given;
        match act {
            Act::Softkey(slot) => {
                step.keys = step.keys.and(self.press(slot, now, counted));
            }
            Act::AltimeterSetting(_) | Act::SelectAltimeter(_) => {
                self.altimeter.work(act, self.pressure);
                self.show_setting();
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
                self.work_window(act, given, counted);
            }
            Act::Enter | Act::Clear | Act::FlightPlan | Act::DirectTo => {
                self.work_window(act, given, counted);
            }
            Act::Menu if self.direct.is_open() => self.work_window(act, given, counted),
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
        counted: &mut Counted,
        step: FlightStep,
    ) -> Result<(), DeckError> {
        self.alerts.follow(counted.utility.messages_mut());
        let messages = counted.utility.messages();
        let alerts = &counted.crew.alerts;
        self.crew.follow(alerts);
        self.shown.crew = self.crew.window(alerts, is_dark(now));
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
        let key = alerts_window::KEY;
        crew_window::call(&mut self.shown.softkeys, key, alerts, is_dark(now));
        Alerts::call(&mut self.shown.softkeys, messages, is_dark(now));
        counted.plan.name_key(&mut self.shown.softkeys);
        let messages = || self.alerts.window(messages).map(Window::Alerts);
        let references = self.references.window().map(Window::References);
        self.shown.window = references.or_else(messages);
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

    fn read(&mut self, now: Time, readings: &Readings<'_>, plan: &crate::flight_plan::FlightPlan) {
        let shown = &mut self.shown;
        shown.attitude = first(readings.attitude, UnitKind::Attitude, now);
        shown.is_unusual = unusual_attitude::is_unusual(&shown.attitude, shown.is_unusual);
        shown.heading = first(readings.heading, UnitKind::Attitude, now).magnetic;
        let air = first(readings.air, UnitKind::AirData, now);
        shown.airspeed = air.airspeed;
        shown.vertical_speed = air.vertical_speed;
        // By the setting as it was made: the one that is shown is rounded to the unit that is chosen.
        shown.altitude = altitude(air.pressure_altitude, self.altimeter.setting());
        let ground = plan.whereabouts(now, readings);
        shown.track = ground.map(|ground| ground.magnetic_track());
        shown.ground_speed = ground.map(|ground| ground.ground_speed);
        shown.true_airspeed = true_airspeed(&air);
        shown.outside.temperatures = Temperatures::of(&air);
        let flown = ground.map(|ground| Flown {
            heading: shown.heading,
            true_airspeed: shown.true_airspeed,
            track: ground.magnetic_track(),
            ground_speed: ground.ground_speed,
        });
        shown.outside.wind = self.wind.shown(plan.tells_wind().then_some(flown));
        self.selected.step(now, shown.altitude.valid());
        shown.selected_altitude = self.selected.shown(now);
        shown.selected_heading = self.heading.degrees();
        let airframe = readings.airframe.map(|told| told.read_at(now));
        let on_ground = airframe.unwrap_or_default().on_ground.known();
        let altitude = shown.altitude.valid().map(|altitude| altitude.0);
        let minimum = &mut self.references.minimum;
        minimum.step(altitude, on_ground == Some(true), plan.destination_air());
        shown.settings.minimum = minimum.shown();
        let course = self.courses.shown(now, readings);
        shown.bearings = self.bearings.shown(now, readings, plan);
        let signal = self.courses.signal(now, readings);
        shown.glideslope = glideslope::beside(&course, signal, shown.heading);
        shown.course = Placed::Measured(course);
        shown.marker = marker(readings, now);
        shown.transponder = self.transponder.shown();
    }

    /// Goes on with what needs to see every step of the deck.
    pub(crate) fn follow(&mut self, tick: &Tick, readings: &Readings<'_>) {
        self.shown.airspeed_trend = self.trend.step(tick, readings.air);
    }

    /// Shows where the flight plan of the deck leads, and the plan itself if its window is open.
    pub(crate) fn show_plan(&mut self, given: Given<'_>, counted: &Counted) {
        let Given { now, readings, .. } = given;
        self.plan.lose_entry(counted.plan.navigation());
        self.plan.renew(given.index(&counted.points, &counted.plan));
        if self.plan.has_cursor() {
            let list = PlanList::now(counted, readings, now, &self.plan);
            self.shown.window = Some(Window::Plan(list));
        }
        let ground = counted.plan.whereabouts(now, readings);
        let direct = self.direct.window(&counted.plan, &ground, is_dark(now));
        self.shown.window = direct.map(Window::Direct).or(self.shown.window);
        // By what the satellites say themselves: they are lost also while the place is reckoned.
        let integrity = self.satellites.step(now, readings);
        self.shown.navigation = NavigationStatus {
            integrity,
            ..NavigationStatus::of(&counted.plan, &ground)
        };
        if self.source() == Source::Satellites {
            let course = counted.plan.course_from(&ground);
            let nothing = || Placed::Measured(Course::without_a_leg());
            self.shown.course = course.unwrap_or_else(nothing);
        }
    }

    /// What the crew is to hear from the flight instruments after the last step.
    pub(crate) fn sounds(&self) -> Sounds {
        let speaks = self.references.minimum.speaks();
        Sounds {
            chime: None,
            altitude_tone: self.selected.sounds(),
            says: speaks.then_some(Saying::Minimums),
        }
    }

    /// The courses that the crew has selected for both radios.
    pub(crate) const fn selected_courses(&self) -> [u16; 2] {
        self.courses.selected()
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
        if let Placed::Measured(course) = &mut shown.course
            && let Some(khz) = goes_to(course.source)
        {
            course.retune(khz);
            // Nor its glideslope: 02177-03b#s2-1-vertical-deviation has a word for a localizer without one.
            shown.glideslope = glideslope::beside(course, None, shown.heading);
        }
        for pointer in &mut shown.bearings {
            if let Some(its) = *pointer
                && let Some(khz) = goes_to(its.source)
            {
                *pointer = bearings::retuned(khz, its);
            }
        }
    }

    /// Takes over what the deck knows of the transponder, and its altimeter setting.
    pub(crate) fn lend(&mut self, transponder: transponder::Shared, altimeter: Altimeter) {
        self.transponder.shared = transponder;
        self.altimeter = altimeter;
        self.show_setting();
    }

    /// Gives the transponder back, with what the crew has done here.
    pub(crate) const fn transponder(&self) -> transponder::Shared {
        self.transponder.shared
    }

    /// Gives the altimeter setting back in the same way.
    pub(crate) const fn altimeter(&self) -> Altimeter {
        self.altimeter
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
        self.show_setting();
    }

    fn show_setting(&mut self) {
        self.shown.altimeter = self.altimeter.setting().in_unit(self.pressure);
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
        let minimum = minimum.and_then(|minimum| minimum.told_at()).map(i32::from);
        let unit = self.shown.height_unit;
        self.selected.turn(clicks, step, unit, altitude, minimum);
    }
}

mod keys;
mod readout;
#[cfg(test)]
mod tests;
mod windows;
