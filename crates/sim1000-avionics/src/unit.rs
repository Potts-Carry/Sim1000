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
    AirData, AltimeterSetting, Bearing, Degrees, Feet, Knots, Message, Range, Reading, Readings,
    Told, UnitKind,
};
use avionics_base::step::Tick;
use avionics_base::time::Time;

use crate::airspeed_trend::AirspeedTrend;
use crate::alerts_window::{self, Alerts};
use crate::bearings::{self, Bearings};
use crate::engine_strip::is_dark;
use crate::flight_display::{FlightDisplay, Marker};
use crate::glideslope;
use crate::navigation_source::{Courses, Source};
use crate::selected_altitude::{Alerter, LARGE, SMALL};
use crate::softkeys::levels::{KeyState, Levels};
use crate::softkeys::{Display, Key, Kind, NORMAL, SoftkeysError};
use crate::transponder::{self, Panel};
use crate::tuning::{self, Tuning};
use crate::unusual_attitude;
use crate::utility::Scheduler;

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
    /// Works the knobs and the transfer keys of the radios.
    Radios(tuning::Hand),
}

/// What a crew can choose for the altimeter setting, both ends among it, and what it begins with.
/// Basis: assumed; no original says how far the knob goes.
const INCHES: [u16; 2] = [2_600, 3_200];
const HECTOPASCALS: [u16; 2] = [880, 1_084];
const STANDARD_INCHES: u16 = 2_992;
const STANDARD_HECTOPASCALS: u16 = 1_013;
/// Hectopascals in a hundredth of an inch of mercury.
const HECTOPASCALS_IN_ONE: f64 = 0.338_639;

/// What the altitude can be when the altimeter is set. It is no limit of the aircraft. Basis: assumed.
const ALTITUDE_FT: Option<Range<Feet>> = Range::new(-4_000.0, 62_000.0);
/// What fits into the three figures of its box.
const TRUE_AIRSPEED_KT: Option<Range<Knots>> = Range::new(0.0, 999.0);
/// Every direction there is.
const ROUND: Option<Range<Bearing>> = Range::new(0.0, 360.0);

/// The selected heading of a display that has just got its power. Basis: assumed.
const FIRST_HEADING: u16 = 360;

/// The unit in which the altimeter is set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum PressureUnit {
    Inches,
    Hectopascals,
}

/// The unit of the flight display.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlightUnit {
    shown: FlightDisplay,
    levels: Levels,
    /// It stays while the setting is that of the standard atmosphere.
    pressure: PressureUnit,
    alerts: Alerts,
    selected: Alerter,
    courses: Courses,
    bearings: Bearings,
    trend: AirspeedTrend,
    transponder: Panel,
}

impl FlightUnit {
    /// A unit that gets its power `now`. It knows nothing yet.
    #[must_use]
    pub fn new(now: Time) -> Self {
        Self {
            shown: FlightDisplay {
                altimeter: AltimeterSetting::InchesOfMercury {
                    hundredths: STANDARD_INCHES,
                },
                selected_heading: FIRST_HEADING,
                ..FlightDisplay::default()
            },
            levels: Levels::new(Display::Flight, NORMAL, now),
            pressure: PressureUnit::Inches,
            alerts: Alerts::default(),
            selected: Alerter::default(),
            courses: Courses::default(),
            bearings: Bearings::default(),
            trend: AirspeedTrend::default(),
            transponder: Panel::default(),
        }
    }

    /// What its screen shows.
    #[must_use]
    pub const fn shown(&self) -> &FlightDisplay {
        &self.shown
    }

    /// Goes on to what the units say at `now`, after the crew has done `acts`, the first of them first.
    /// What has come of the messages of the `scheduler` the crew reads and deletes here.
    ///
    /// There is an error only when the table of the softkeys in the build cannot be used. Everything
    /// else is up to date then too, and there are no softkeys.
    pub fn step(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        scheduler: &mut Scheduler,
        acts: impl IntoIterator<Item = Act>,
    ) -> Result<(), SoftkeysError> {
        let mut keys = self.levels.advance(now);
        self.transponder.advance(now, self.levels.open());
        for act in acts {
            match act {
                Act::Softkey(slot) => keys = keys.and(self.press(slot, now, scheduler)),
                Act::AltimeterSetting(clicks) => self.turn_setting(clicks),
                Act::SelectedCourse(clicks) => self.courses.turn(clicks),
                Act::PushCourse => self.courses.centre(now, readings),
                Act::SelectedHeading(clicks) => self.turn_heading(clicks),
                Act::PushHeading => self.take_heading(now, readings),
                Act::LargeAltitude(clicks) => self.turn_altitude(clicks, LARGE),
                Act::SmallAltitude(clicks) => self.turn_altitude(clicks, SMALL),
                Act::LargeFms(clicks) | Act::SmallFms(clicks) => {
                    self.alerts.turn(clicks, scheduler);
                }
                // There is no window yet in which these would do anything.
                Act::PushFms | Act::Enter | Act::Clear | Act::ClearReleased | Act::Menu => {}
                // The deck tunes for both displays.
                Act::Radios(_) => {}
            }
        }
        let was_unusual = self.shown.is_unusual;
        self.read(now, readings);
        if self.shown.is_unusual && !was_unusual {
            self.alerts.close();
            self.levels.close(now);
        }
        let row = keys.and_then(|()| self.levels.row(|key| self.state(key, scheduler)));
        self.shown.softkeys = row.unwrap_or_default();
        Alerts::call(&mut self.shown.softkeys, scheduler, is_dark(now));
        self.shown.alerts = self.alerts.window(scheduler);
        row.map(|_| ())
    }

    fn read(&mut self, now: Time, readings: &Readings<'_>) {
        let shown = &mut self.shown;
        shown.attitude = first(readings.attitude, UnitKind::Attitude, now);
        shown.is_unusual = unusual_attitude::is_unusual(&shown.attitude);
        shown.heading = first(readings.heading, UnitKind::Attitude, now).magnetic;
        let air = first(readings.air, UnitKind::AirData, now);
        shown.airspeed = air.airspeed;
        shown.vertical_speed = air.vertical_speed;
        shown.altitude = altitude(air.pressure_altitude, shown.altimeter);
        (shown.track, shown.ground_speed) = track(readings, now);
        shown.true_airspeed = true_airspeed(&air);
        let altitude = shown.altitude.valid().map(|altitude| altitude.0);
        self.selected.step(now, altitude);
        shown.selected_altitude = self.selected.shown(now);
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

    fn press(
        &mut self,
        slot: u8,
        now: Time,
        scheduler: &mut Scheduler,
    ) -> Result<(), SoftkeysError> {
        let before = *self;
        let Some(key) = self
            .levels
            .press(slot, now, |key| before.state(key, scheduler))?
        else {
            return Ok(());
        };
        if self.transponder.press(&key, self.levels.open(), now) {
            self.levels.close(now);
        }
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
            alerts_window::KEY => self.alerts.press(scheduler),
            _ => {}
        }
        Ok(())
    }

    /// How a key stands.
    fn state(&self, key: &Key<'_>, scheduler: &Scheduler) -> KeyState {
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
        match (key.label, key.kind) {
            // Nothing that is an option is installed yet.
            _ if key.needs.is_some() => KeyState::Missing,
            (INCHES_KEY, _) => chosen(PressureUnit::Inches),
            (HECTOPASCALS_KEY, _) => chosen(PressureUnit::Hectopascals),
            (METERS_KEY, _) if self.shown.has_other_unit => KeyState::On,
            (STANDARD_KEY | SOURCE_KEY | METERS_KEY, _) => KeyState::Ready,
            (label, _) if bearings::KEYS.contains(&label) => KeyState::Ready,
            (alerts_window::KEY, _) => self.alerts.state(scheduler),
            // It needs more messages than its window holds, and there are none.
            (MESSAGES_KEY, _) => KeyState::Unavailable,
            (_, Kind::Level(_)) => KeyState::Ready,
            _ => KeyState::Unavailable,
        }
    }

    /// Turns the selected heading, round and round.
    fn turn_heading(&mut self, clicks: i8) {
        let from = i32::from(self.shown.selected_heading);
        self.shown.selected_heading = once_round(from.saturating_add(i32::from(clicks)));
    }

    /// Makes the present heading the selected one. Without a heading that stays as it is.
    fn take_heading(&mut self, now: Time, readings: &Readings<'_>) {
        let heading = first(readings.heading, UnitKind::Attitude, now).magnetic;
        if let Some(heading) = heading.valid() {
            self.shown.selected_heading = once_round((heading.0 + 0.5) as i32);
        }
    }

    /// Turns the selected altitude. The first click is counted from the altitude that is shown.
    fn turn_altitude(&mut self, clicks: i8, step: i32) {
        let altitude = self.shown.altitude.valid().map(|altitude| altitude.0);
        self.selected.turn(clicks, step, altitude);
    }

    /// Goes over to another unit, with the setting as near to what it was as that unit has it.
    fn choose(&mut self, unit: PressureUnit) {
        self.pressure = unit;
        self.shown.altimeter = match (self.shown.altimeter, unit) {
            (AltimeterSetting::InchesOfMercury { hundredths }, PressureUnit::Hectopascals) => {
                let whole = f64::from(hundredths) * HECTOPASCALS_IN_ONE + 0.5;
                AltimeterSetting::Hectopascals {
                    whole: whole as u16,
                }
            }
            (AltimeterSetting::Hectopascals { whole }, PressureUnit::Inches) => {
                let hundredths = f64::from(whole) / HECTOPASCALS_IN_ONE + 0.5;
                AltimeterSetting::InchesOfMercury {
                    hundredths: hundredths as u16,
                }
            }
            (as_it_was, _) => as_it_was,
        };
    }

    /// Turns the setting. From that of the standard atmosphere it goes on from there. Basis: assumed.
    fn turn_setting(&mut self, clicks: i8) {
        let turned = |from: u16, [least, greatest]: [u16; 2]| {
            from.saturating_add_signed(i16::from(clicks))
                .clamp(least, greatest)
        };
        self.shown.altimeter = match (self.shown.altimeter, self.pressure) {
            (AltimeterSetting::InchesOfMercury { hundredths }, _) => {
                AltimeterSetting::InchesOfMercury {
                    hundredths: turned(hundredths, INCHES),
                }
            }
            (AltimeterSetting::Hectopascals { whole }, _) => AltimeterSetting::Hectopascals {
                whole: turned(whole, HECTOPASCALS),
            },
            (AltimeterSetting::Standard, PressureUnit::Inches) => {
                AltimeterSetting::InchesOfMercury {
                    hundredths: turned(STANDARD_INCHES, INCHES),
                }
            }
            (AltimeterSetting::Standard, PressureUnit::Hectopascals) => {
                AltimeterSetting::Hectopascals {
                    whole: turned(STANDARD_HECTOPASCALS, HECTOPASCALS),
                }
            }
        };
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
    let variation = readings.variation.map(|told| told.read_at(now));
    let east = variation.unwrap_or_default().east;
    (magnetic(track.true_track, east), track.ground_speed)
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
