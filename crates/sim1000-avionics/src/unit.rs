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
use avionics_base::readings::{AltimeterSetting, Readings};
use avionics_base::time::Time;

use crate::alerts_window::{self, Alerts};
use crate::attitude_notice;
use crate::audio_panel;
use crate::autopilot::AutopilotKey;
use crate::backlight_menu;
use crate::bearings::{self, dme};
use crate::crew_window::{self, Scroll};
use crate::dead_reckoning::Placed;
use crate::deck::{DeckError, Given, Lent};
use crate::engine_strip::{Counted, is_dark};
use crate::flight_display::{FlightDisplay, HeightUnit, Window};
use crate::glideslope;
use crate::instruments::Instruments;
use crate::key_window::KeyWork;
use crate::map::{Map, Room, Subject, Toward};
use crate::menu::MenusError;
use crate::navigation_source::{Course, Source};
use crate::navigation_status::NavigationStatus;
use crate::nearest_window::NearestAirports;
use crate::plan_list::PlanList;
use crate::plan_work::PlanWork;
use crate::setup::Intensity;
use crate::softkeys::levels::Levels;
use crate::softkeys::{Display, NORMAL, REVERSION, SoftkeysError};
use crate::speed_references::References;
use crate::stored_plans::StoredPlans;
use crate::strip;
use crate::transponder::Panel;
use crate::tuning::{self, Tuning};

pub(crate) use readout::{
    altitude, attitude, has_broken, magnetic, marker, nose, once_round, told, true_airspeed,
    variation,
};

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
    /// Turns the knob for the range of the map by so many clicks, clockwise positive: that goes farther out.
    Range(i8),
    /// Pushes that knob, which is also a joystick.
    PushStick,
    /// Pushes it to a side and holds it there.
    TiltStick(Toward),
    /// Lets it go, so that it is in the middle again.
    ReleaseStick,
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
    /// Presses the key for the procedures.
    Procedures,
    /// Works the knobs and the transfer keys of the radios.
    Radios(tuning::Hand),
    /// Presses a key for the autopilot. A deck to which none is bound does nothing.
    Autopilot(AutopilotKey),
    /// Presses the button for the displays on the audio panel, which is on neither bezel. It begins the reversion
    /// of both and ends it.
    DisplayBackup,
    /// Works the audio panel, which is on neither bezel, or a key for talking.
    Audio(audio_panel::Hand),
}

/// Progress of one step on the flight display, kept while the deck dispatches hands in order.
pub(crate) struct FlightStep {
    is_in_reversion: bool,
    keys: Result<(), SoftkeysError>,
    menus: Result<(), MenusError>,
}

/// The unit of the flight display: its keys and its windows, and the picture. What the instruments rest on is the
/// deck's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlightUnit {
    shown: FlightDisplay,
    levels: Levels,
    alerts: Alerts,
    /// What the crew does with the flight plan. Its cursor is on for as long as its window is open.
    plan: PlanWork,
    /// What the keys for a direct course and for procedures have opened.
    key: KeyWork,
    nearest: NearestAirports,
    /// The window that sets what the distance measuring equipment follows.
    dme: dme::Work,
    /// The menu of the display itself.
    backlight: backlight_menu::Work,
    /// The frequency that the crew takes over from a window.
    taken: Option<u32>,
    references: References,
    transponder: Panel,
    crew: Scroll,
}

impl FlightUnit {
    /// A unit that gets its power `now`. It knows nothing yet.
    #[must_use]
    pub fn new(now: Time) -> Self {
        Self {
            shown: FlightDisplay::default(),
            levels: Levels::new(Display::Flight, NORMAL, now),
            alerts: Alerts::default(),
            plan: PlanWork::default(),
            key: KeyWork::default(),
            nearest: NearestAirports::default(),
            dme: dme::Work::default(),
            backlight: backlight_menu::Work::default(),
            taken: None,
            references: References::default(),
            transponder: Panel::default(),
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
    /// both are `counted`, as is the flight plan and all that the crew selects for the instruments.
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
        let mut step = self.begin_step(now, counted, false);
        let given = Given {
            now,
            readings,
            database: &EmptyNavDb,
        };
        for act in acts {
            if !counted.select(act, given) {
                self.work_one(act, given, counted, &mut step);
            }
        }
        counted.follow_instruments(now, readings);
        self.finish_step(now, readings, counted, step)
    }

    /// In reversion it has the engine strip beside the instruments, and the softkeys of that. What is open stays
    /// open when that begins or ends, and a code that is being entered goes on, but for the levels of the strip,
    /// which go with it. Basis of that: assumed, requirement SYS-451.
    pub(crate) fn begin_step(
        &mut self,
        now: Time,
        counted: &mut Counted,
        is_in_reversion: bool,
    ) -> FlightStep {
        let keys = self.levels.advance(now);
        if !is_in_reversion && strip::LEVELS.contains(&self.levels.open()) {
            self.levels.close(now);
        }
        self.levels
            .show_on(if is_in_reversion { REVERSION } else { NORMAL });
        let open = self.levels.open();
        self.transponder
            .advance(now, open, &mut counted.transponder);
        FlightStep {
            is_in_reversion,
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
        match act {
            Act::Softkey(slot) => {
                step.keys = step.keys.and(self.press(slot, given.now, counted));
                // The next hand may come before the next picture, and works on the airports all the same.
                self.nearest.follow(given, counted);
            }
            Act::LargeFms(_) | Act::SmallFms(_) | Act::PushFms => {
                self.work_window(act, given, counted);
            }
            Act::Enter | Act::Clear | Act::FlightPlan | Act::DirectTo | Act::Procedures => {
                self.work_window(act, given, counted);
            }
            // Without a map nobody would see what was chosen.
            Act::Range(clicks) if self.room(counted).is_some() => counted.maps.flight.turn(clicks),
            Act::Range(_) => {}
            Act::PushStick | Act::TiltStick(_) | Act::ReleaseStick => {
                let map = self.shown.over_ground.map.as_ref();
                counted.maps.flight.work_stick(act, map, given.now);
            }
            Act::Menu if self.key.is_open() || self.backlight.is_open() => {
                self.work_window(act, given, counted);
            }
            Act::Menu => {
                step.menus = step
                    .menus
                    .and(self.open_menu(given.now, given.readings, counted))
            }
            // There is no window yet in which this would do anything.
            Act::ClearReleased => {}
            // The deck does these for both displays.
            Act::Radios(_) | Act::Autopilot(_) | Act::DisplayBackup | Act::Audio(_) => {}
            Act::AltimeterSetting(_) | Act::SelectAltimeter(_) => {}
            Act::SelectedHeading(_) | Act::PushHeading | Act::SelectHeading(_) => {}
            Act::SelectedCourse(_) | Act::PushCourse | Act::SelectCourse { .. } => {}
            Act::LargeAltitude(_) | Act::SmallAltitude(_) | Act::SelectAltitude(_) => {}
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
        self.read(now, readings, counted);
        self.shown.attitude_notice = attitude_notice::notice(readings, counted.faults, now);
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
        let has_adf = counted.instruments.adf.is_installed();
        counted
            .instruments
            .dme
            .name_key(has_adf, &mut self.shown.softkeys);
        let setup = &counted.setup.map;
        counted
            .maps
            .flight
            .name_key(&mut self.shown.softkeys, setup);
        for key in self.shown.softkeys.iter_mut().flatten() {
            if key.label == crate::terrain::TER_KEY {
                key.choice = Some(setup.terrain.overlay.label());
            }
        }
        let north = counted.setup.units.north;
        let east = counted.plan.whereabouts(now, readings).either().east;
        let messages = self.alerts.window(messages, north, east.valid());
        let references = self.references.window(&counted.instruments);
        let references = references.map(Window::References);
        let menu = self.backlight.window(&counted.setup.backlights);
        let menu = menu.map(Window::Backlight);
        let dme = self
            .dme
            .window(
                counted.setup.dme,
                &counted.instruments.adf,
                counted.instruments.dme.is_installed(),
            )
            .map(Window::Dme);
        self.shown.window = references.or(messages.map(Window::Alerts)).or(menu).or(dme);
        self.shown.engine = step.is_in_reversion.then(|| *counted.strip.shown());
        self.shown.units = counted.setup.units;
        self.shown.clocks.timer = counted.utility.timer();
        let (utc, time) = (counted.utility.time_of_day(), counted.setup.time);
        self.shown.clocks.time_of_day = utc.and_then(|utc| time.time_of_day(utc));
        self.shown.clocks.format = time.format;
        row.map(|_| ())?;
        Ok(step.menus?)
    }

    /// How much room the map has here. None: there is none.
    fn room(&self, counted: &Counted) -> Option<Room> {
        let (is_in_reversion, is_unusual) = (self.shown.engine.is_some(), self.shown.is_unusual);
        counted.maps.on_flight.room(is_in_reversion, is_unusual)
    }

    /// Shows the map if the crew wants one on this display, and goes on with what lies on it.
    pub(crate) fn show_map(&mut self, given: Given<'_>, counted: &mut Counted, lent: Lent<'_>) {
        let room = self.room(counted);
        counted.maps.flight.follow_pointer(given.now, room);
        if room.is_some() {
            counted.maps.flight.follow_elev(given.database);
        }
        self.shown.over_ground.map = room.map(|room| {
            let of = (counted.maps.flight, room, Subject::Aircraft);
            let is_reviewed = self.plan.leg(counted.plan.navigation()).is_some();
            let traffic_prefs = counted.setup.map.traffic;
            let traffic_badge = counted.traffic.badge(traffic_prefs);
            let terrain_badge = counted.terrain.badge(counted.setup.map.terrain);
            let map = Map::of(of, given.now, given.readings, counted).reviewed(is_reviewed);
            if counted.maps.on_flight.is_traffic() {
                map.as_traffic(traffic_badge).with_terrain(terrain_badge)
            } else {
                map.with_traffic(traffic_prefs.overlay_on.then_some(traffic_badge))
                    .with_terrain(terrain_badge)
            }
        });
        if let Some(layers) = lent.layers {
            layers.look_on_flight(given, self.shown.over_ground.map.as_ref(), counted);
            if let Some(map) = &mut self.shown.over_ground.map {
                map.point_at(layers, true);
            }
        }
    }

    /// Opens the menu of the window that is open, or that of the display if none is. Basis of the first: assumed,
    /// requirement SYS-464.
    fn open_menu(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        counted: &Counted,
    ) -> Result<(), MenusError> {
        if !self.has_window() && !self.shown.is_unusual {
            self.transponder.release_knob();
            self.backlight.open();
        }
        self.references.open_menu();
        let has_position = crate::user_page::here(readings, now).is_some();
        self.plan
            .open_menu(&counted.plan, counted.can_store, has_position)
    }

    /// Stores the active flight plan if the crew has just confirmed that.
    pub(crate) fn store_plan(&mut self, counted: &Counted, stored: Option<&mut StoredPlans>) {
        self.plan.store(&counted.plan, stored);
    }

    /// Shows where the flight plan of the deck leads, and the plan itself if its window is open.
    pub(crate) fn show_plan(&mut self, given: Given<'_>, counted: &Counted) {
        let Given { now, readings, .. } = given;
        self.plan.keep_up(&counted.plan);
        self.plan.notice(&counted.plan);
        self.plan.renew(given.index(&counted.points, &counted.plan));
        if self.plan.has_cursor() {
            let list = PlanList::now((&counted.plan, counted), readings, now, &self.plan);
            self.shown.window = Some(Window::Plan(list));
        }
        let north = counted.setup.units.north;
        let ground = counted.plan.whereabouts(now, readings);
        let key = self.key.shown(counted, &ground, now);
        self.shown.window = key.map(Window::from).or(self.shown.window);
        if let Some(nearest) = self.nearest.follow(given, counted) {
            self.shown.window = Some(nearest);
        }
        self.shown.navigation = NavigationStatus {
            integrity: counted.instruments.integrity,
            arrival: counted.arrival(&ground.either()),
            announced: counted.announced(now, &ground.either()),
            way_down: counted.vertical.shown(),
            begins_descent: counted.vertical.begins_soon(),
            is_low: counted.plan.has_low_sign(now),
            ..NavigationStatus::of(&counted.plan, &ground, north)
        };
        if counted.instruments.source() == Source::Satellites {
            let altitude = counted.altitude_above_sea(now, readings);
            self.shown.navigation.glidepath =
                counted
                    .plan
                    .glidepath(now, readings, altitude, &counted.augmentation);
            let course = counted.plan.course_from(&ground, north);
            let nothing = || Placed::Measured(Course::without_a_leg());
            self.shown.course = course.unwrap_or_else(nothing);
        }
    }

    /// Sets the unit for altitude and vertical speed on this display.
    pub(crate) const fn set_height_unit(&mut self, unit: HeightUnit) {
        self.shown.height_unit = unit;
    }

    /// Shows it so light.
    pub(crate) const fn light(&mut self, intensity: Intensity) {
        self.shown.settings.intensity = intensity;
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
        for pointer in &mut shown.stations.pointers {
            if let Some(its) = *pointer
                && let Some(khz) = goes_to(its.source)
            {
                *pointer = bearings::retuned(khz, its);
            }
        }
    }

    /// Shows what the crew is told of the altitudes that it has set.
    pub(crate) fn show_told(&mut self, now: Time, instruments: &Instruments) {
        self.shown.settings.minimum = instruments.minimum.shown();
        self.shown.selected_altitude = instruments.selected.shown(now);
    }

    /// Forgets what the crew has begun and not finished.
    pub(crate) const fn forget(&mut self) {
        self.transponder.forget();
    }
}

mod keys;
mod reading;
mod readout;
#[cfg(test)]
mod tests;
mod windows;
