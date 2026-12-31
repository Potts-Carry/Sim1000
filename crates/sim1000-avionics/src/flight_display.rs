// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the flight display shows.
//!
//! Its unit works this out from what the sensors tell, and everything that has a memory, a page or a
//! cursor belongs here. Whoever draws the screen has this alone, so that every place that shows the
//! display shows the same.

pub mod svt;

use core::time::Duration;

pub mod standby;

use avionics_base::readings::{
    AltimeterSetting, Attitude, Bearing, Feet, FeetPerMinute, Knots, Reading,
};

use crate::alerts_window::AlertsWindow;
use crate::attitude_notice::AttitudeNotice;
use crate::autopilot::Autopilot;
use crate::backlight_menu::BacklightMenu;
use crate::bearings::Stations;
use crate::bearings::dme::DmeWindow;
use crate::crew_window::CrewWindow;
use crate::dead_reckoning::Placed;
use crate::direct_to::DirectWindow;
use crate::engine_strip::EngineStrip;
use crate::facility::Facility;
use crate::flight_id::FlightId;
use crate::glideslope::Glideslope;
use crate::hold_window::HoldWindow;
use crate::map::Map;
use crate::minimum_altitude::MinimumAltitude;
use crate::navigation_source::Course;
use crate::navigation_status::NavigationStatus;
use crate::nearest_window::{AirportWindow, NearestWindow};
use crate::plan_list::PlanList;
use crate::procedure_loading::LoadingPage;
use crate::procedures::ProceduresWindow;
use crate::radios::{ComRadio, NavRadio, Radios};
use crate::selected_altitude::SelectedAltitude;
use crate::setup::{Intensity, QfeMode, TimeFormat, Units};
use crate::softkeys::levels::Row;
use crate::speed_references::{Reference, ReferencesWindow, SPEEDS};
use crate::temperatures::Temperatures;
use crate::transponder::TransponderStatus;
use crate::utility::GenericTimer;
use crate::wind_box::WindBox;

/// So many lines of the flight plan its window shows.
pub const PLAN_LINES: usize = 5;

/// The unit in which altitude and vertical speed are shown. The crew chooses one for both.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum HeightUnit {
    /// Feet, and feet a minute.
    #[default]
    Feet,
    /// Meters, and meters a second.
    Meters,
}

/// A marker beacon on the way in to a runway.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Marker {
    /// The first one, the farthest from the runway.
    Outer,
    /// The one near the runway.
    Middle,
    /// The one just before it.
    Inner,
}

/// What the crew sets in the window of the references, apart from the timer, what the altimeter says of its own
/// setting, whether the crew wants the other unit too, and how light it has the display.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Settings {
    /// The speeds that it refers to, as `speed_references::OF_THE_172S` lists them.
    pub speeds: [Reference; SPEEDS],
    /// The minimum altitude, if one is set.
    pub minimum: Option<MinimumAltitude>,
    /// The identification of the flight.
    pub flight_id: FlightId,
    /// The altimeter setting flashes, and this is the half in which it is not there.
    pub is_altimeter_dark: bool,
    /// Whether the altimeter shows heights above a field, or will.
    pub qfe: Option<QfeMode>,
    /// Whether the altitude and the selected one are shown in the other unit too.
    pub has_other_unit: bool,
    /// How light this display is.
    pub intensity: Intensity,
}

/// The air outside, and how the aircraft goes through it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Outside {
    /// Its temperatures.
    pub temperatures: Temperatures,
    /// The true airspeed.
    pub true_airspeed: Reading<Knots>,
    /// The box of the wind, if the crew wants it.
    pub wind: Option<WindBox>,
}

/// How the aircraft goes over the ground.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct OverGround {
    /// Its track from the same north as the heading, which the unit works out from that of true north.
    pub track: Placed<Reading<Bearing>>,
    /// Its speed.
    pub speed: Placed<Reading<Knots>>,
    /// The map of it, if the crew wants one on this display.
    pub map: Option<Map>,
    /// Synthetic vision state for rendering perspective terrain and pathways behind the instruments.
    pub svt: svt::SvtView,
}

/// The two clocks at the foot of the display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Clocks {
    /// The timer of the crew.
    pub timer: GenericTimer,
    /// The time since midnight in this form, while a satellite receiver tells it.
    pub time_of_day: Option<Duration>,
    /// The form in which it is told.
    pub format: TimeFormat,
}

/// What is open in the lower right corner, where there is room for one window at a time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Window {
    /// The messages of the system.
    Alerts(AlertsWindow),
    /// The references of the crew.
    References(ReferencesWindow),
    /// The active flight plan.
    Plan(PlanList<PLAN_LINES>),
    /// The waypoint that the crew chooses to fly to direct.
    Direct(DirectWindow),
    /// The window in which the crew configures a user-defined holding pattern (`FPL-150`).
    Hold(HoldWindow),
    /// How light the displays are.
    Backlight(BacklightMenu),
    /// What can be done with procedures.
    Procedures(ProceduresWindow),
    /// That on which a departure, an arrival or an approach is chosen.
    Loading(LoadingPage),
    /// The nearest airports.
    Nearest(NearestWindow),
    /// What there is to know of one of them.
    Airport(AirportWindow),
    /// The pairing of the distance measuring equipment.
    Dme(DmeWindow),
}

/// Who sends what the radios receive.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Heard {
    /// Who answers on the frequency of the radio that transmits, if that is known.
    pub facility: Option<Facility>,
    /// The marker beacon below the aircraft.
    pub marker: Option<Marker>,
}

/// The state of the flight display. The default is a display that has been told nothing yet.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FlightDisplay {
    /// How the aircraft lies, as `Message::read_at` gives it at the instant of this state: what is too
    /// old then is not in it. After a gap it is read anew and never carried on.
    pub attitude: Attitude,
    /// What there is to say of the unit that measures it.
    pub attitude_notice: Option<AttitudeNotice>,
    /// Whether that is unusual. The display then clears away what the crew does not need to get back.
    pub is_unusual: bool,
    /// Indicated airspeed, read as the attitude is.
    pub airspeed: Reading<Knots>,
    /// How much faster the aircraft will be in six seconds. None while the airspeed stays, and while nobody
    /// knows.
    pub airspeed_trend: Option<Knots>,
    /// Altitude at the altimeter setting, which the unit works out from that of the standard atmosphere.
    pub altitude: Reading<Feet>,
    /// What the altimeter is set to.
    pub altimeter: AltimeterSetting,
    /// Vertical speed, up.
    pub vertical_speed: Reading<FeetPerMinute>,
    /// Heading from magnetic north, read as the attitude is.
    pub heading: Reading<Bearing>,
    /// How the aircraft goes over the ground.
    pub over_ground: OverGround,
    /// The air outside.
    pub outside: Outside,
    /// The units that the crew has set for both displays.
    pub units: Units,
    /// The unit of altitude and vertical speed on the tape and the scale.
    pub height_unit: HeightUnit,
    /// The radios for navigation. The one selected is the source of the navigation.
    pub navigation_radios: Radios<NavRadio>,
    /// The radios for talking. The one selected is the one that transmits.
    pub com_radios: Radios<ComRadio>,
    /// Who is heard on them.
    pub heard: Heard,
    /// What is flown now, and the way to its end.
    pub navigation: NavigationStatus,
    /// The heading that the crew has selected, in whole degrees from 1 to 360, from the same north as the
    /// heading. None: it was selected by the other one, and nobody knows how far that is.
    pub selected_heading: Option<u16>,
    /// The course that the compass shows, and how the aircraft lies to it.
    pub course: Placed<Course>,
    /// The two bearing pointers with their windows, and the distance measuring equipment window.
    pub stations: Stations,
    /// The glideslope, where there is a scale for it.
    pub glideslope: Option<Glideslope>,
    /// The altitude that the crew has selected, and what the alerter says of it.
    pub selected_altitude: SelectedAltitude,
    /// What there is to show of the autopilot.
    pub autopilot: Autopilot,
    /// What the crew has set, most of it in the window of the references.
    pub settings: Settings,
    /// The two clocks at the foot.
    pub clocks: Clocks,
    /// The window in the lower right corner, if one is open.
    pub window: Option<Window>,
    /// The window of the crew alerts.
    pub crew: CrewWindow,
    /// The engine strip, which stands at the left of the instruments in reversion.
    pub engine: Option<EngineStrip>,
    /// The transponder; nothing when it has failed or nobody has heard of it.
    pub transponder: Option<TransponderStatus>,
    /// The labels of the softkeys, which `Levels::row` gives.
    pub softkeys: Row,
}

impl FlightDisplay {
    /// The window with the messages of the system, if it is open.
    #[must_use]
    pub const fn alerts(&self) -> Option<&AlertsWindow> {
        match &self.window {
            Some(Window::Alerts(window)) => Some(window),
            _ => None,
        }
    }

    /// The window of the references, if it is open.
    #[must_use]
    pub const fn references(&self) -> Option<&ReferencesWindow> {
        match &self.window {
            Some(Window::References(window)) => Some(window),
            _ => None,
        }
    }

    /// The window with the active flight plan, if it is open.
    #[must_use]
    pub const fn plan(&self) -> Option<&PlanList<PLAN_LINES>> {
        match &self.window {
            Some(Window::Plan(list)) => Some(list),
            _ => None,
        }
    }

    /// The window in which a waypoint is chosen to fly to direct, if it is open.
    #[must_use]
    pub const fn direct(&self) -> Option<&DirectWindow> {
        match &self.window {
            Some(Window::Direct(window)) => Some(window),
            _ => None,
        }
    }

    /// The `Hold at` window, if it is open (`FPL-150`).
    #[must_use]
    pub const fn hold(&self) -> Option<&HoldWindow> {
        match &self.window {
            Some(Window::Hold(window)) => Some(window),
            _ => None,
        }
    }
}
