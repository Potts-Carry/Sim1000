// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the unit of the flight display knows and remembers, step by step.
//!
//! It changes in a step and nowhere else, so a picture of it can be drawn twice, late or not at all,
//! and a flight that is taken back repeats itself.
//!
//! Not here yet: the choice of another sensor, what the audio panel says of who transmits, and most of what
//! the softkeys do. Such a key is there and subdued, as one that does nothing now.

use avionics_base::laws;
use avionics_base::readings::{
    AirData, AltimeterSetting, Bearing, Degrees, Feet, Knots, Message, PressureUnit, Range,
    Reading, Readings, Told, UnitKind,
};
use avionics_base::step::Tick;
use avionics_base::time::Time;
use avionics_systems::selected::SelectedHeading;

use crate::airspeed_trend::AirspeedTrend;
use crate::alerts_window::{self, Alerts};
use crate::bearings::{self, Bearings};
use crate::engine_strip::is_dark;
use crate::flight_display::{FlightDisplay, Marker};
use crate::flight_plan::Navigation;
use crate::glideslope;
use crate::messages::Messages;
use crate::navigation_source::{Courses, Source};
use crate::plan_list::PlanList;
use crate::selected_altitude::{Alerter, LARGE, SMALL};
use crate::softkeys::levels::{KeyState, Levels};
use crate::softkeys::{Display, Key, Kind, NORMAL, SoftkeysError};
use crate::speed_references::{self, References};
use crate::temperatures::Temperatures;
use crate::transponder::{self, Panel};
use crate::tuning::{self, Tuning};
use crate::unusual_attitude;
use crate::utility::Utility;
use crate::wind_box::{self, Flown};

/// What a hand does on the bezel of a display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Act {
    /// Presses the softkey in this slot, counted from 1 at the left.
    Softkey(u8),
    /// Turns the large ring of the knob for course and altimeter by so many clicks, to the right positive.
    AltimeterSetting(i8),
    /// Turns the small ring of the knob for course and altimeter by so many clicks of a degree, to the right
    /// positive.
    SelectedCourse(i8),
    /// Pushes this knob.
    PushCourse,
    /// Turns the knob of the selected heading by so many clicks of a degree, to the right positive.
    SelectedHeading(i8),
    /// Pushes this knob.
    PushHeading,
    /// Turns the large ring of the knob for the selected altitude by so many clicks, to the right positive.
    LargeAltitude(i8),
    /// Turns its small ring.
    SmallAltitude(i8),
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

/// What the altitude can be when the altimeter is set. It is no limit of the aircraft. Basis: assumed.
const ALTITUDE_FT: Option<Range<Feet>> = Range::new(-4_000.0, 62_000.0);
/// What fits into the three figures of its box.
const TRUE_AIRSPEED_KT: Option<Range<Knots>> = Range::new(0.0, 999.0);
/// Every direction there is.
const ROUND: Option<Range<Bearing>> = Range::new(0.0, 360.0);

/// The unit of the flight display.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlightUnit {
    shown: FlightDisplay,
    levels: Levels,
    /// It stays while the setting is that of the standard atmosphere.
    pressure: PressureUnit,
    alerts: Alerts,
    /// Whether the window of the flight plan is open.
    has_plan: bool,
    selected: Alerter,
    heading: SelectedHeading,
    courses: Courses,
    bearings: Bearings,
    trend: AirspeedTrend,
    references: References,
    transponder: Panel,
    wind: wind_box::Choice,
}

impl FlightUnit {
    /// A unit that gets its power `now`. It knows nothing yet.
    #[must_use]
    pub fn new(now: Time) -> Self {
        Self {
            shown: FlightDisplay {
                altimeter: AltimeterSetting::Standard.turned(0, PressureUnit::Inches),
                selected_heading: SelectedHeading::NORTH.degrees(),
                ..FlightDisplay::default()
            },
            levels: Levels::new(Display::Flight, NORMAL, now),
            pressure: PressureUnit::Inches,
            alerts: Alerts::default(),
            has_plan: false,
            selected: Alerter::default(),
            heading: SelectedHeading::NORTH,
            courses: Courses::default(),
            bearings: Bearings::default(),
            trend: AirspeedTrend::default(),
            references: References::default(),
            transponder: Panel::default(),
            wind: wind_box::Choice::default(),
        }
    }

    /// What its screen shows.
    #[must_use]
    pub const fn shown(&self) -> &FlightDisplay {
        &self.shown
    }

    /// Goes on to what the units say at `now`, after the crew has done `acts`, the first of them first.
    /// What has come of the messages for a later time the crew reads and deletes here, and it sets the timer:
    /// both are in `utility`.
    ///
    /// There is an error only when the table of the softkeys in the build cannot be used. Everything
    /// else is up to date then too, and there are no softkeys.
    pub fn step(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        utility: &mut Utility,
        acts: impl IntoIterator<Item = Act>,
    ) -> Result<(), SoftkeysError> {
        let mut keys = self.levels.advance(now);
        self.transponder.advance(now, self.levels.open());
        for act in acts {
            match act {
                Act::Softkey(slot) => {
                    keys = keys.and(self.press(slot, now, utility.messages_mut()))
                }
                Act::AltimeterSetting(clicks) => {
                    self.shown.altimeter = self.shown.altimeter.turned(clicks, self.pressure);
                }
                Act::SelectedCourse(clicks) => self.courses.turn(clicks),
                Act::PushCourse => self.courses.centre(now, readings),
                Act::SelectedHeading(clicks) => self.heading = self.heading.turned(clicks),
                Act::PushHeading => self.take_heading(now, readings),
                Act::LargeAltitude(clicks) => self.turn_altitude(clicks, LARGE),
                Act::SmallAltitude(clicks) => self.turn_altitude(clicks, SMALL),
                // One of the two windows is open or none, and the other does nothing.
                Act::LargeFms(clicks) => {
                    self.references.go(clicks, utility);
                    self.alerts.turn(clicks, utility.messages());
                }
                Act::SmallFms(clicks) => {
                    self.references.turn(clicks, utility);
                    self.alerts.turn(clicks, utility.messages());
                }
                Act::Enter => self.references.enter(utility),
                // One of the windows is open or none. That it closes the one of the plan is assumed.
                Act::Clear => {
                    self.references.clear();
                    self.has_plan = false;
                }
                // Pressed again it closes the window. Basis: assumed, as with the softkeys of the others.
                Act::FlightPlan => {
                    let opens = !self.has_plan && !self.shown.is_unusual;
                    self.close_windows();
                    self.has_plan = opens;
                }
                Act::Menu => self.references.open_menu(),
                Act::PushFms => self.references.close_menu(),
                // There is no window yet in which this would do anything.
                Act::ClearReleased => {}
                // The deck tunes for both displays.
                Act::Radios(_) => {}
            }
        }
        let messages = utility.messages();
        let was_unusual = self.shown.is_unusual;
        self.read(now, readings);
        if self.shown.is_unusual && !was_unusual {
            self.close_windows();
            self.levels.close(now);
        }
        let row = keys.and_then(|()| self.levels.row(|key| self.state(key, messages)));
        self.shown.softkeys = row.unwrap_or_default();
        Alerts::call(&mut self.shown.softkeys, messages, is_dark(now));
        self.shown.alerts = self.alerts.window(messages);
        self.shown.references = self.references.window();
        self.shown.clocks.timer = utility.timer();
        self.shown.clocks.time_of_day = utility.time_of_day();
        self.shown.settings.speeds = self.references.speeds();
        self.shown.settings.flight_id = self.references.flight_id;
        row.map(|_| ())
    }

    fn read(&mut self, now: Time, readings: &Readings<'_>) {
        let shown = &mut self.shown;
        shown.attitude = first(readings.attitude, UnitKind::Attitude, now);
        shown.is_unusual = unusual_attitude::is_unusual(&shown.attitude, shown.is_unusual);
        shown.heading = first(readings.heading, UnitKind::Attitude, now).magnetic;
        let air = first(readings.air, UnitKind::AirData, now);
        shown.airspeed = air.airspeed;
        shown.vertical_speed = air.vertical_speed;
        shown.altitude = altitude(air.pressure_altitude, shown.altimeter);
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
        shown.bearings = self.bearings.shown(now, readings);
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
        self.has_plan = false;
    }

    /// Shows the flight plan of the deck, if its window is open.
    pub(crate) fn plan(&mut self, now: Time, readings: &Readings<'_>, navigation: &Navigation) {
        let list = || PlanList::now(navigation, readings, now);
        self.shown.plan = self.has_plan.then(list);
    }

    /// What the navigation goes by.
    pub(crate) const fn source(&self) -> Source {
        self.courses.source()
    }

    /// Shows what the radios are tuned to.
    pub(crate) fn tune(&mut self, tuning: &Tuning) {
        let shown = &mut self.shown;
        tuning.show(&mut shown.navigation_radios, &mut shown.com_radios);
    }

    /// Takes over what the deck knows of the transponder.
    pub(crate) const fn lend(&mut self, transponder: transponder::Shared) {
        self.transponder.shared = transponder;
    }

    /// Gives it back, with what the crew has done here.
    pub(crate) const fn transponder(&self) -> transponder::Shared {
        self.transponder.shared
    }

    /// Forgets what the crew has begun and not finished.
    pub(crate) const fn forget(&mut self) {
        self.transponder.forget();
    }

    fn press(&mut self, slot: u8, now: Time, messages: &mut Messages) -> Result<(), SoftkeysError> {
        let before = *self;
        let Some(key) = self
            .levels
            .press(slot, now, |key| before.state(key, messages))?
        else {
            return Ok(());
        };
        if self.transponder.press(&key, self.levels.open(), now) {
            self.levels.close(now);
        }
        self.wind.press(self.levels.open(), key.label);
        match key.label {
            INCHES_KEY => self.choose(PressureUnit::Inches),
            HECTOPASCALS_KEY => self.choose(PressureUnit::Hectopascals),
            STANDARD_KEY => {
                self.shown.altimeter = AltimeterSetting::Standard;
                self.levels.close(now);
            }
            METERS_KEY => self.shown.has_other_unit = !self.shown.has_other_unit,
            SOURCE_KEY => self.courses.choose(),
            label if bearings::KEYS.contains(&label) => self.bearings.press(label),
            alerts_window::KEY => {
                self.references.close();
                self.has_plan = false;
                self.alerts.press(messages);
            }
            speed_references::KEY => {
                self.alerts.close();
                self.has_plan = false;
                self.references.press();
            }
            _ => {}
        }
        Ok(())
    }

    /// How a key stands.
    fn state(&self, key: &Key<'_>, messages: &Messages) -> KeyState {
        let chosen = |unit| {
            if self.pressure == unit {
                KeyState::On
            } else {
                KeyState::Ready
            }
        };
        if self.shown.is_unusual && unusual_attitude::DISABLED.contains(&key.label) {
            return KeyState::Unavailable;
        }
        if let Some(state) = self.transponder.state(key) {
            return state;
        }
        if let Some(state) = self.wind.state(self.levels.open(), key.label) {
            return state;
        }
        match (key.label, key.kind) {
            // Nothing that is an option is installed yet.
            _ if key.needs.is_some() => KeyState::Missing,
            (INCHES_KEY, _) => chosen(PressureUnit::Inches),
            (HECTOPASCALS_KEY, _) => chosen(PressureUnit::Hectopascals),
            (METERS_KEY, _) if self.shown.has_other_unit => KeyState::On,
            (STANDARD_KEY | SOURCE_KEY | METERS_KEY | speed_references::KEY, _) => KeyState::Ready,
            (label, _) if bearings::KEYS.contains(&label) => KeyState::Ready,
            (alerts_window::KEY, _) => self.alerts.state(messages),
            // It needs more messages than its window holds, and there are none.
            (MESSAGES_KEY, _) => KeyState::Unavailable,
            (_, Kind::Level(_)) => KeyState::Ready,
            _ => KeyState::Unavailable,
        }
    }

    /// Goes over to another unit for the setting.
    fn choose(&mut self, unit: PressureUnit) {
        self.pressure = unit;
        self.shown.altimeter = self.shown.altimeter.in_unit(unit);
    }

    /// Makes the present heading the selected one. Without a heading that stays as it is.
    fn take_heading(&mut self, now: Time, readings: &Readings<'_>) {
        let heading = first(readings.heading, UnitKind::Attitude, now).magnetic;
        let present = heading.valid().and_then(SelectedHeading::next_to);
        self.heading = present.unwrap_or(self.heading);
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

const METERS_KEY: &str = "Meters";
const INCHES_KEY: &str = "IN";
const HECTOPASCALS_KEY: &str = "HPA";
const STANDARD_KEY: &str = "STD Baro";
const MESSAGES_KEY: &str = "CAS";
const SOURCE_KEY: &str = "CDI";

/// What unit `number` of its `kind` says at `now`. Without a message nothing is known.
pub(crate) fn told<T: Told + Default>(
    messages: &[Message<T>],
    kind: UnitKind,
    number: u8,
    now: Time,
) -> T {
    let mut messages = messages.iter();
    let its = messages.find(|told| {
        let unit = told.from().unit();
        unit.kind == kind && unit.number == number
    });
    its.map(|told| told.read_at(now)).unwrap_or_default()
}

/// What the first unit of its `kind` says, which this display goes by. The standby instrument
/// measures the same and is none of them.
fn first<T: Told + Default>(messages: &[Message<T>], kind: UnitKind, now: Time) -> T {
    told(messages, kind, 1, now)
}

/// The track over the ground from magnetic north, and the speed along it.
pub(crate) fn track(readings: &Readings<'_>, now: Time) -> (Reading<Bearing>, Reading<Knots>) {
    let track = first(readings.track, UnitKind::SatelliteReceiver, now);
    let east = variation(readings, now);
    (magnetic(track.true_track, east), track.ground_speed)
}

/// How far magnetic north lies to the east of true north where the aircraft is.
pub(crate) fn variation(readings: &Readings<'_>, now: Time) -> Reading<Degrees> {
    let told = readings.variation.map(|told| told.read_at(now));
    told.unwrap_or_default().east
}

/// The marker beacon that is heard. Of two that are heard it is the one nearer to the runway. Basis: assumed.
fn marker(readings: &Readings<'_>, now: Time) -> Option<Marker> {
    let markers = first(readings.markers, UnitKind::MarkerReceiver, now);
    let heard = [
        (markers.inner, Marker::Inner),
        (markers.middle, Marker::Middle),
        (markers.outer, Marker::Outer),
    ];
    let mut heard = heard.into_iter().filter(|(is, _)| is.known() == Some(true));
    heard.next().map(|(_, marker)| marker)
}

/// The true airspeed, which needs the Mach number and the temperature of the air outside.
fn true_airspeed(air: &AirData) -> Reading<Knots> {
    let Some(range) = TRUE_AIRSPEED_KT else {
        return Reading::no_data();
    };
    let Some(outside) = air.outside_temperature.valid() else {
        // It is missing for the reason for which the temperature is.
        return air.outside_temperature.map(range, |_| f64::NAN);
    };
    air.mach.map(range, |mach| {
        laws::true_airspeed(mach, outside).map_or(f64::NAN, |speed| speed.0)
    })
}

/// The altitude at the pressure altitude `pressure`, when the altimeter is set to `setting`.
fn altitude(pressure: Reading<Feet>, setting: AltimeterSetting) -> Reading<Feet> {
    let Some(range) = ALTITUDE_FT else {
        return Reading::no_data();
    };
    pressure.map(range, |pressure| {
        laws::altitude(pressure, setting).map_or(f64::NAN, |altitude| altitude.0)
    })
}

/// The same direction from 1 to 360 degrees.
pub(crate) fn once_round(degrees: i32) -> u16 {
    let into = degrees.saturating_sub(1).checked_rem_euclid(360);
    let into = u16::try_from(into.unwrap_or_default()).unwrap_or_default();
    into.saturating_add(1)
}

/// A direction from magnetic north, which lies `variation` to the east of true north.
fn magnetic(direction: Reading<Bearing>, variation: Reading<Degrees>) -> Reading<Bearing> {
    let (Some(range), Some(variation)) = (ROUND, variation.valid()) else {
        // Without the variation a direction from the other north is not known.
        return match direction.valid() {
            Some(_) => Reading::no_data(),
            None => direction,
        };
    };
    direction.map(range, |direction| {
        let turned = direction.0 - variation.0;
        if turned < 0.0 {
            // Next to a whole turn the sum may be rounded up to it.
            let whole = turned + 360.0;
            if whole < 360.0 { whole } else { 0.0 }
        } else if turned >= 360.0 {
            turned - 360.0
        } else {
            turned
        }
    })
}

#[cfg(test)]
mod tests;
