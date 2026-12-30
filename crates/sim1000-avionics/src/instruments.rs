// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the flight instruments rest on: what the crew has selected for them, and what has to see every step.
//!
//! There is one for the whole deck, worked by the hands on either display and taken on once a step, and a display
//! that has the instruments shows it. So it outlives a display that goes dark, and is forgotten when both are.
//! Basis: assumed, requirement PFD-292.

use avionics_base::readings::{
    AltimeterSetting, Bearing, Feet, Knots, PressureUnit, Reading, Readings, UnitKind,
};
use avionics_base::step::Tick;
use avionics_base::time::Time;
use avionics_systems::selected::SelectedHeading;

use crate::airspeed_trend::AirspeedTrend;
use crate::altimeter::Altimeter;
use crate::autopilot::Autopilot;
use crate::bearings::Bearings;
use crate::bearings::adf::Adf;
use crate::bearings::dme::Dme;
use crate::chimes::Sounds;
use crate::deck::Given;
use crate::engine_strip::Counted;
use crate::facility;
use crate::flight_display::HeightUnit;
use crate::flight_id::Letters;
use crate::integrity::augmentation::Augmentation;
use crate::integrity::{self, Integrity};
use crate::map::Maps;
use crate::minimum_altitude::{Minimum, MinimumOf};
use crate::navigation_source::{Courses, Source};
use crate::nearest::airspaces::Airspaces;
use crate::selected_altitude::{Alerter, LARGE, SMALL};
use crate::speed_references::{Reference, SPEEDS, first_speeds};
use crate::strip::Strip;
use crate::transition_alert::{self, By, Height};
use crate::tuning::Tuning;
use crate::unit::{self, Act, attitude, nose, told};
use crate::unusual_attitude;
use crate::vertical_navigation::VerticalNavigation;
use crate::voices::Saying;
use crate::wind_box;

mod above_sea;
pub(crate) use above_sea::Sea;

/// The one that both displays show. The default is what the crew finds after both have got their power.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Instruments {
    pub(crate) altimeter: Altimeter,
    /// It stays while the setting is that of the standard atmosphere.
    pub(crate) pressure: PressureUnit,
    pub(crate) selected: Alerter,
    pub(crate) heading: SelectedHeading,
    pub(crate) courses: Courses,
    pub(crate) bearings: Bearings,
    pub(crate) dme: Dme,
    pub(crate) adf: Adf,
    pub(crate) speeds: [Reference; SPEEDS],
    pub(crate) minimum: Minimum,
    /// For which approach that is.
    pub(crate) minimum_of: MinimumOf,
    pub(crate) flight_id: Letters,
    pub(crate) wind: wind_box::Choice,
    /// Whether the altitude and the selected one are shown in the other unit too.
    pub(crate) has_other_unit: bool,
    transition: transition_alert::Watch,
    trend: AirspeedTrend,
    /// How much faster the aircraft will be in six seconds.
    pub(crate) airspeed_trend: Option<Knots>,
    satellites: integrity::Watch,
    pub(crate) integrity: Integrity,
    pub(crate) is_unusual: bool,
    /// The altitude by the setting, as the last step has shown it.
    pub(crate) altitude: Reading<Feet>,
    /// By what the altitude above the sea goes.
    reference: above_sea::Reference,
    /// Who answers on the frequency on which the crew talks.
    pub(crate) facility: facility::Watch,
    /// What there is to show of the autopilot.
    pub(crate) autopilot: Autopilot,
}

impl Default for Instruments {
    fn default() -> Self {
        Self {
            altimeter: Altimeter::default(),
            pressure: PressureUnit::Inches,
            selected: Alerter::default(),
            heading: SelectedHeading::NORTH,
            courses: Courses::default(),
            bearings: Bearings::default(),
            dme: Dme::default(),
            adf: Adf::default(),
            speeds: first_speeds(),
            minimum: Minimum::default(),
            minimum_of: MinimumOf::default(),
            flight_id: Letters::default(),
            wind: wind_box::Choice::default(),
            has_other_unit: false,
            transition: transition_alert::Watch::default(),
            trend: AirspeedTrend::default(),
            airspeed_trend: None,
            satellites: integrity::Watch::default(),
            integrity: Integrity::default(),
            is_unusual: false,
            altitude: Reading::no_data(),
            reference: above_sea::Reference::default(),
            facility: facility::Watch::default(),
            autopilot: Autopilot::default(),
        }
    }
}

impl Instruments {
    /// What the navigation goes by.
    pub(crate) const fn source(&self) -> Source {
        self.courses.source()
    }

    /// The altimeter setting as it is shown, in the unit that the crew has chosen.
    pub(crate) fn setting_shown(&self) -> AltimeterSetting {
        self.altimeter.setting().in_unit(self.pressure)
    }

    /// Whether the altimeter setting flashes.
    pub(crate) const fn setting_flashes(&self) -> bool {
        self.transition.flashes()
    }

    /// What the crew is to hear of them after the last step.
    pub(crate) fn sounds(&self) -> Sounds {
        Sounds {
            altitude_tone: self.selected.sounds(),
            says: self.minimum.speaks().then_some(Saying::Minimums),
            ..Sounds::default()
        }
    }

    /// Goes on with what looks at how fast something changes.
    pub(crate) fn follow(&mut self, tick: &Tick, readings: &Readings<'_>) {
        self.airspeed_trend = self.trend.step(tick, readings.air);
    }

    /// Forgets the flight before. What the crew has selected stays.
    pub(crate) fn new_flight(&mut self) {
        self.minimum.new_flight();
        self.selected.new_flight();
        self.transition.new_flight();
    }

    /// The clock is set, so that nothing is known of how long something stands.
    pub(crate) fn hear_clock_set(&mut self) {
        self.reference.hear_clock_set();
    }

    /// Makes the present heading the selected one. Without a heading that stays as it is.
    fn take_heading(&mut self, now: Time, readings: &Readings<'_>) {
        let heading = nose(readings, now).magnetic;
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
    fn turn_altitude(&mut self, clicks: i8, step: i32, unit: HeightUnit) {
        let minimum = self.minimum.shown();
        let minimum = minimum.and_then(|minimum| minimum.told_at()).map(i32::from);
        let altitude = self.altitude.valid();
        self.selected.turn(clicks, step, unit, altitude, minimum);
    }
}

/// Whether this is what the cockpit of a simulator tells of a dial of its own, which is on neither bezel. It
/// counts while either display works.
pub(crate) const fn is_dial(act: Act) -> bool {
    matches!(
        act,
        Act::SelectAltimeter(_)
            | Act::SelectCourse { .. }
            | Act::SelectHeading(_)
            | Act::SelectAltitude(_)
    )
}

impl Counted {
    /// Does what a hand on either display does with the one altimeter, heading, course and altitude of the deck:
    /// 02177-03b#s1-2-pfd-mfd-controls. False: the hand is for the display.
    pub(crate) fn select(&mut self, act: Act, given: Given<'_>) -> bool {
        let Given { now, readings, .. } = given;
        let instruments = &mut self.instruments;
        match act {
            Act::AltimeterSetting(_) | Act::SelectAltimeter(_) => {
                let unit = instruments.pressure;
                instruments.altimeter.work(act, unit, &mut self.setup.qfe);
            }
            Act::SelectedCourse(clicks) => match instruments.source() {
                Source::Satellites => self.plan.turn(clicks),
                Source::Radio(_) => instruments.courses.turn(clicks),
            },
            Act::PushCourse => match instruments.source() {
                Source::Satellites => self.plan.centre(),
                Source::Radio(_) => instruments.courses.centre(now, readings),
            },
            Act::SelectCourse { nav, degrees } => instruments.courses.select(nav, degrees),
            Act::SelectedHeading(clicks) => {
                instruments.heading = instruments.heading.turned(clicks);
            }
            Act::PushHeading => instruments.take_heading(now, readings),
            Act::SelectHeading(degrees) => instruments.select_heading(degrees),
            Act::LargeAltitude(clicks) => {
                instruments.turn_altitude(clicks, LARGE, self.height_unit);
            }
            Act::SmallAltitude(clicks) => {
                instruments.turn_altitude(clicks, SMALL, self.height_unit);
            }
            Act::SelectAltitude(feet) => instruments.selected.select(feet),
            _ => return false,
        }
        true
    }

    /// Takes the instruments on to what the sensors say at `now`, after the hands and once a step, however many
    /// displays show them.
    pub(crate) fn follow_instruments(&mut self, now: Time, readings: &Readings<'_>) {
        let its = &mut self.instruments;
        let attitude = attitude(readings, now);
        its.is_unusual = unusual_attitude::is_unusual(&attitude, its.is_unusual);
        let air = told(readings.air, UnitKind::AirData, 1, now);
        // By the setting as it was made: the one that is shown is rounded to the unit that is chosen.
        let setting = its.altimeter.setting();
        its.altitude = unit::altitude(air.pressure_altitude, setting);
        let altitude = its.altitude.valid();
        let zero_ft = self.setup.qfe.zero_ft(setting);
        let height = altitude.zip(air.pressure_altitude.valid());
        let height = height.map(|(altitude, pressure)| Height {
            altitude_ft: altitude.0 + f64::from(zero_ft),
            pressure_ft: pressure.0,
        });
        let by = By { setting, zero_ft };
        its.transition.step(height, by, self.setup.transition);
        its.selected.step(now, altitude);
        let airframe = readings.airframe.map(|told| told.read_at(now));
        let on_ground = airframe.unwrap_or_default().on_ground.known() == Some(true);
        let altitude = altitude.map(|altitude| altitude.0);
        let air = self.plan.destination_air().map(|air| (air, zero_ft));
        let flown = self.plan.approach().filter(|_| self.plan.is_on_approach());
        its.minimum_of.follow(&mut its.minimum, flown);
        its.minimum.step(altitude, on_ground, air);
        its.courses.hear(now, readings);
        if let Some(which) = self.plan.hand_over(now, readings, its.courses.source()) {
            its.courses.go_over(which);
        }
        // By what the satellites say themselves: they are lost also while the place is reckoned.
        its.integrity = its.satellites.step(now, readings);
        its.dme.hear(now, readings, &mut self.setup.dme);
        its.adf.hear(now, readings);
    }

    /// Goes on to who answers on the frequency of the radio that transmits, after the hands and once a step, so that
    /// the database is asked once for both displays.
    pub(crate) fn name_facility(&mut self, given: Given<'_>, tuning: &Tuning) {
        let Given { now, readings, .. } = given;
        let ground = self.plan.whereabouts(now, readings);
        let at = ground.either().here().at;
        let khz = tuning.talks_on();
        let facility = &mut self.instruments.facility;
        facility.step(now, khz, at, given.database);
    }

    /// Both displays are dark: what the crew has entered for the flight goes, and with it what it has chosen for
    /// the maps. Basis of the maps: assumed, requirement MAP-262.
    pub(crate) fn lose_power(&mut self) {
        self.plan.clear();
        self.airspaces = Airspaces::default();
        self.vertical = VerticalNavigation::default();
        self.points.lose_power();
        self.instruments = Instruments::default();
        self.strip = Strip::default();
        self.maps = Maps::default();
        self.setup.qfe = crate::setup::Qfe::NONE;
        self.augmentation = Augmentation::default();
        self.traffic.new_flight();
        self.terrain.new_flight();
    }
}
