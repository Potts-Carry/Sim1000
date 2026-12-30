// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The data bar at the top of the multi-function display: what the crew can choose for its four fields, and what
//! they say.
//!
//! While the crew selects the course that one is the desired track, as beside the compass, and the time is that to
//! the waypoint also with it behind. Basis of both: assumed.

use core::time::Duration;

use avionics_base::earth::{wrap_180, wrap_360};
use avionics_base::memory::Ident;
use avionics_base::readings::{Bearing, Readings, UnitKind};
use avionics_base::time::Time;
use avionics_systems::selected::SelectedHeading;
use serde::{Deserialize, Serialize};

use crate::dead_reckoning::Placed;
use crate::engine_strip::{Counted, EngineStrip};
use crate::flight_plan::FlightPlan;
use crate::flight_plan::reckoned::Whereabouts;
use crate::plan_view::Coming;
use crate::setup::{DataBar, North, TimeFormat};
use crate::temperatures::Temperatures;
use crate::unit::{told, true_airspeed};

/// How many fields the bar has.
pub const FIELDS: usize = 4;

/// The field has two figures for the hours.
pub(crate) const MOST: Duration = Duration::from_secs(100 * 3_600);
const DAY_S: f64 = 24.0 * 3_600.0;
const HOUR_S: f64 = 3_600.0;

/// What a field of the bar can tell: 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Item {
    /// The direction to the waypoint of the active leg.
    Bearing,
    /// The airport at the end of the plan.
    Destination,
    /// The way to the waypoint of the active leg.
    Distance,
    /// The way to the end of the plan.
    DistanceToGo,
    /// The course of the active leg.
    DesiredTrack,
    /// For how long the fuel lasts.
    Endurance,
    /// The time to the end of the plan.
    TimeToGo,
    /// The altitude at which the active leg is clear of the ground.
    EnrouteSafeAltitude,
    /// The time of day at the waypoint of the active leg.
    TimeOfArrival,
    /// The time to the waypoint of the active leg.
    TimeEnroute,
    /// The time of the flight.
    FlightTimer,
    /// The fuel that remains by the totalizer.
    FuelOnBoard,
    /// What of it remains at the end of the plan.
    FuelOverDestination,
    /// The speed over the ground.
    GroundSpeed,
    /// How much warmer the air is than the standard.
    AboveStandard,
    /// The altitude that is clear of the ground around the aircraft.
    MinimumSafeAltitude,
    /// The true airspeed.
    TrueAirspeed,
    /// The angle between the track and the course.
    TrackError,
    /// The track over the ground.
    Track,
    /// The vertical speed that the profile of the plan needs.
    VerticalSpeedRequired,
    /// How far the aircraft is beside the course.
    CrossTrack,
}

impl Item {
    /// All of them, in the order of the list from which the crew chooses: that of their names.
    pub const ALL: [Self; 21] = [
        Self::Bearing,
        Self::Destination,
        Self::Distance,
        Self::DistanceToGo,
        Self::DesiredTrack,
        Self::Endurance,
        Self::TimeToGo,
        Self::EnrouteSafeAltitude,
        Self::TimeOfArrival,
        Self::TimeEnroute,
        Self::FlightTimer,
        Self::FuelOnBoard,
        Self::FuelOverDestination,
        Self::GroundSpeed,
        Self::AboveStandard,
        Self::MinimumSafeAltitude,
        Self::TrueAirspeed,
        Self::TrackError,
        Self::Track,
        Self::VerticalSpeedRequired,
        Self::CrossTrack,
    ];

    /// What stands before its figures.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Bearing => "BRG",
            Self::Destination => "DEST",
            Self::Distance => "DIS",
            Self::DistanceToGo => "DTG",
            Self::DesiredTrack => "DTK",
            Self::Endurance => "END",
            Self::TimeToGo => "ENR",
            Self::EnrouteSafeAltitude => "ESA",
            Self::TimeOfArrival => "ETA",
            Self::TimeEnroute => "ETE",
            Self::FlightTimer => "FLT",
            Self::FuelOnBoard => "FOB",
            Self::FuelOverDestination => "FOD",
            Self::GroundSpeed => "GS",
            Self::AboveStandard => "ISA",
            Self::MinimumSafeAltitude => "MSA",
            Self::TrueAirspeed => "TAS",
            Self::TrackError => "TKE",
            Self::Track => "TRK",
            Self::VerticalSpeedRequired => "VSR",
            Self::CrossTrack => "XTK",
        }
    }
}

/// What a field says. Nothing in it stands for what is not known.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Says {
    /// The name of a place.
    Place(Option<Ident>),
    /// A direction in whole degrees from 1 to 360, by the north of the units.
    Direction(Option<u16>),
    /// So many degrees to the right, or below zero to the left.
    Aside(Option<i16>),
    /// Nautical miles.
    Way(Option<f64>),
    /// Nautical miles beside the course, on whichever side.
    Beside(Option<f64>),
    /// Knots.
    Speed(Option<f64>),
    /// How long something takes.
    Time(Option<Duration>),
    /// The time since midnight in this form.
    Clock(Option<Duration>, TimeFormat),
    /// Gallons.
    Fuel(Option<f64>),
    /// Degrees Celsius above the standard temperature.
    Warmer(Option<f64>),
    /// An altitude for which the databases that there are have nothing.
    Altitude,
    /// A vertical speed for which there is no profile.
    Climb,
}

/// A field of the bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Datum {
    /// What it tells.
    pub item: Item,
    /// What that is now.
    pub says: Says,
}

impl Datum {
    /// The field of a display that has been told nothing yet.
    pub(crate) const fn unknown(item: Item) -> Self {
        let says = match item {
            Item::Destination => Says::Place(None),
            Item::Bearing | Item::DesiredTrack | Item::Track => Says::Direction(None),
            Item::TrackError => Says::Aside(None),
            Item::Distance | Item::DistanceToGo => Says::Way(None),
            Item::CrossTrack => Says::Beside(None),
            Item::GroundSpeed | Item::TrueAirspeed => Says::Speed(None),
            Item::Endurance | Item::TimeToGo | Item::TimeEnroute | Item::FlightTimer => {
                Says::Time(None)
            }
            Item::TimeOfArrival => Says::Clock(None, TimeFormat::Utc),
            Item::FuelOnBoard | Item::FuelOverDestination => Says::Fuel(None),
            Item::AboveStandard => Says::Warmer(None),
            Item::EnrouteSafeAltitude | Item::MinimumSafeAltitude => Says::Altitude,
            Item::VerticalSpeedRequired => Says::Climb,
        };
        Self { item, says }
    }
}

/// What goes by the place of the aircraft. What is not known is not there.
#[derive(Debug, Clone, Copy)]
struct There {
    /// Whole directions from 1 to 360 degrees: that to the waypoint, that of the course, and that of the track.
    bearing: Option<u16>,
    desired: Option<u16>,
    track: Option<u16>,
    /// Nautical miles along the plan to the waypoint of the active leg, and to the end.
    leg_nm: Option<f64>,
    plan_nm: Option<f64>,
    across_nm: Option<f64>,
    ground_kt: Option<f64>,
}

impl There {
    fn of(plan: &FlightPlan, ground: &Whereabouts, north: North) -> Self {
        let ground = ground.seen_from(north);
        let east = ground.east.valid();
        let course = plan.course(ground.at, east, north);
        let ahead = plan.navigation().to_active(ground.here());
        let ahead = ahead.unwrap_or_default();
        let bearing = ahead.course_deg.zip(east);
        let bearing = bearing.map(|(deg, east)| Bearing(wrap_360(deg - east.0)));
        // A way that lacks a part would be too short.
        let to_the_end = plan.navigation().remaining(ground.here());
        let to_the_end = to_the_end.filter(|way| way.is_whole);
        Self {
            bearing: bearing.and_then(whole),
            desired: course.as_ref().and_then(|course| course.degrees),
            track: ground.track_shown().valid().and_then(whole),
            leg_nm: ahead.nm,
            plan_nm: to_the_end.map(|way| way.nm),
            across_nm: course.and_then(|course| course.across_nm),
            ground_kt: ground.ground_speed.valid().map(|speed| speed.0),
        }
    }

    /// How many hours this way takes.
    fn hours(&self, nm: Option<f64>) -> Option<f64> {
        Some(nm? / self.ground_kt.filter(|speed| *speed > 0.0)?)
    }

    /// The angle from the course to the track, both as they are shown.
    fn error(&self) -> Option<i16> {
        let by = f64::from(self.track?) - f64::from(self.desired?);
        Some(wrap_180(by) as i16)
    }
}

/// What the bar is made of.
#[derive(Clone, Copy)]
pub(crate) struct Sources<'a> {
    pub(crate) now: Time,
    pub(crate) readings: &'a Readings<'a>,
    pub(crate) counted: &'a Counted,
    /// What the strip beside the page shows of the fuel.
    pub(crate) engine: &'a EngineStrip,
}

impl Sources<'_> {
    /// What the fields say that the crew has chosen. Of these goes by the place of the aircraft what is reckoned
    /// while that is.
    pub(crate) fn bar(&self) -> [Placed<Datum>; FIELDS] {
        let (plan, setup) = (&self.counted.plan, self.counted.setup);
        let ground = plan.whereabouts(self.now, self.readings);
        let there = ground.map(|ground| There::of(plan, &ground, setup.units.north));
        let DataBar(items) = setup.data_bar;
        items.map(|item| {
            let says = self.says(item, &there);
            says.map(|says| Datum { item, says })
        })
    }

    fn says(&self, item: Item, there: &Placed<There>) -> Placed<Says> {
        let by = |says: &dyn Fn(&There) -> Says| there.as_ref().map(says);
        let time = |nm: fn(&There) -> Option<f64>| {
            by(&|there| Says::Time(there.hours(nm(there)).and_then(lasting)))
        };
        match item {
            Item::Bearing => by(&|there| Says::Direction(there.bearing)),
            Item::DesiredTrack => by(&|there| Says::Direction(there.desired)),
            Item::Track => by(&|there| Says::Direction(there.track)),
            Item::TrackError => by(&|there| Says::Aside(there.error())),
            Item::Distance => by(&|there| Says::Way(there.leg_nm)),
            Item::DistanceToGo => by(&|there| Says::Way(there.plan_nm)),
            Item::CrossTrack => by(&|there| Says::Beside(there.across_nm)),
            Item::GroundSpeed => by(&|there| Says::Speed(there.ground_kt)),
            Item::TimeEnroute => time(|there| there.leg_nm),
            Item::TimeToGo => time(|there| there.plan_nm),
            Item::TimeOfArrival => by(&|there| self.arrival(there)),
            Item::FuelOverDestination => by(&|there| Says::Fuel(self.left_at_the_end(there))),
            Item::Destination
            | Item::Endurance
            | Item::EnrouteSafeAltitude
            | Item::FlightTimer
            | Item::FuelOnBoard
            | Item::AboveStandard
            | Item::MinimumSafeAltitude
            | Item::TrueAirspeed
            | Item::VerticalSpeedRequired => Placed::Measured(self.anywhere(item)),
        }
    }

    /// What an item says that does not go by the place.
    fn anywhere(&self, item: Item) -> Says {
        let air = || told(self.readings.air, UnitKind::AirData, 1, self.now);
        match item {
            Item::Destination => {
                let end = self.counted.plan.destination();
                Says::Place(end.map(|end| end.ident))
            }
            Item::Endurance => Says::Time(self.endurance().and_then(lasting)),
            Item::FlightTimer => Says::Time(Some(self.counted.utility.flight_time())),
            Item::FuelOnBoard => Says::Fuel(self.fuel()),
            Item::AboveStandard => {
                let above = Temperatures::of(&air()).above_standard;
                Says::Warmer(above.valid().map(|above| above.0))
            }
            Item::TrueAirspeed => {
                let speed = true_airspeed(&air());
                Says::Speed(speed.valid().map(|speed| speed.0))
            }
            Item::VerticalSpeedRequired => Says::Climb,
            _ => Says::Altitude,
        }
    }

    /// How the aircraft comes to the point at `place` of the plan, to which the leg is still `leg_nm` long.
    pub(crate) fn coming(&self, place: usize, leg_nm: Option<f64>) -> Coming {
        let (plan, setup) = (&self.counted.plan, self.counted.setup);
        let ground = plan.whereabouts(self.now, self.readings).either();
        let there = There::of(plan, &ground, setup.units.north);
        let navigation = plan.navigation();
        let way = navigation.distance_to(place, ground.here());
        let way_nm = way.filter(|way| way.is_whole).map(|way| way.nm);
        // Where there is not enough there is none left, and no time that it lasts: 02177-03b#fig-5-44.
        let fuel_gal = self.left_after(there.hours(way_nm));
        let fuel_gal = fuel_gal.map(|left| left.max(0.0));
        let is_there = |amount: &f64| *amount > 0.0;
        let lasts = || Some(fuel_gal.filter(is_there)? / self.flow().filter(is_there)?);
        let leg = navigation.plan().legs().get(place);
        let bearing = || {
            let to = leg?.known_end()?;
            let true_deg = ground.at?.course_deg(to);
            let east = ground.seen_from(setup.units.north).east.valid()?;
            whole(Bearing(wrap_360(true_deg - east.0)))
        };
        Coming {
            fuel_gal,
            endurance: lasts().and_then(lasting),
            enroute: there.hours(leg_nm).and_then(lasting),
            at: self.time_after(there.hours(way_nm)),
            format: setup.time.format,
            bearing: bearing(),
        }
    }

    /// The gallons that remain by the totalizer.
    pub(crate) fn fuel(&self) -> Option<f64> {
        self.engine.totalizer.map(|[_, remains]| f64::from(remains))
    }

    /// Gallons an hour.
    pub(crate) fn flow(&self) -> Option<f64> {
        self.engine.fuel_flow.at.map(f64::from)
    }

    /// For how many hours the fuel lasts.
    pub(crate) fn endurance(&self) -> Option<f64> {
        Some(self.fuel()? / self.flow().filter(|flow| *flow > 0.0)?)
    }

    /// The fuel at the end of the plan, which is below zero when there is not enough.
    fn left_at_the_end(&self, there: &There) -> Option<f64> {
        self.left_after(there.hours(there.plan_nm))
    }

    /// The fuel after so many hours.
    fn left_after(&self, hours: Option<f64>) -> Option<f64> {
        Some(self.fuel()? - self.flow()? * hours?)
    }

    /// The time of day at the waypoint of the active leg.
    fn arrival(&self, there: &There) -> Says {
        let at = self.time_after(there.hours(there.leg_nm));
        Says::Clock(at, self.counted.setup.time.format)
    }

    /// The time of day after so many hours.
    fn time_after(&self, hours: Option<f64>) -> Option<Duration> {
        let utc = self.counted.utility.time_of_day()?.as_secs_f64();
        let of_day = Duration::try_from_secs_f64((utc + hours? * HOUR_S) % DAY_S).ok()?;
        self.counted.setup.time.time_of_day(of_day)
    }
}

/// So many hours, unless the field has no room for them.
fn lasting(hours: f64) -> Option<Duration> {
    let time = Duration::try_from_secs_f64(hours * HOUR_S).ok();
    time.filter(|time| *time < MOST)
}

/// The next whole direction from 1 to 360 degrees.
fn whole(direction: Bearing) -> Option<u16> {
    SelectedHeading::next_to(direction).map(SelectedHeading::degrees)
}
