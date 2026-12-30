// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Where the aircraft will be: its track ahead, where it reaches the selected altitude and how far its fuel takes it. And
//! the wind that carries it.

use core::time::Duration;

use avionics_base::earth::{LatLon, wrap_360};
use avionics_base::readings::{Readings, UnitKind};
use avionics_base::time::Time;
use serde::{Deserialize, Serialize};

use super::{Line, Room, Spot};
use crate::data_bar::Sources;
use crate::engine_strip::Counted;
use crate::setup::North;
use crate::unit::{has_broken, nose, told, true_airspeed};
use crate::wind_box::Flown;

/// Seconds of an hour.
const HOUR_S: f64 = 3_600.0;
/// A vector bends through no more than this.
const MOST_DEG: f64 = 90.0;
/// One that would bend through less is straight: nobody could see it.
const LEAST_DEG: f64 = 0.5;
/// Slower than this the aircraft does not climb or descend, in feet a minute, and does not move, in knots. Basis:
/// assumed, requirements MAP-301 and MAP-302.
const LEAST_FPM: f64 = 100.0;
const LEAST_KT: f64 = 1.0;
/// Farther than this no ring is drawn. A quarter of the way round the earth is 5400 miles, and no map shows so much.
const MOST_NM: f64 = 5_000.0;
/// Weaker than this there is no arrow of the wind: 02177-03b#s5-2-wind-vector-on-mfd.
const LEAST_WIND_KT: f64 = 1.0;

/// How far ahead the track vector looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum LookAhead {
    /// Half a minute.
    HalfMinute,
    /// One minute.
    #[default]
    OneMinute,
    /// Two minutes.
    TwoMinutes,
    /// Five minutes.
    FiveMinutes,
    /// Ten minutes.
    TenMinutes,
    /// Twenty minutes.
    TwentyMinutes,
}

impl LookAhead {
    /// All of them, in the order of the list from which the crew chooses.
    pub(super) const ALL: [Self; 6] = [
        Self::HalfMinute,
        Self::OneMinute,
        Self::TwoMinutes,
        Self::FiveMinutes,
        Self::TenMinutes,
        Self::TwentyMinutes,
    ];

    /// What the window with the settings says of it.
    pub(super) const fn word(self) -> &'static str {
        match self {
            Self::HalfMinute => "30 sec",
            Self::OneMinute => "60 sec",
            Self::TwoMinutes => "2 min",
            Self::FiveMinutes => "5 min",
            Self::TenMinutes => "10 min",
            Self::TwentyMinutes => "20 min",
        }
    }

    const fn seconds(self) -> f64 {
        match self {
            Self::HalfMinute => 30.0,
            Self::OneMinute => 60.0,
            Self::TwoMinutes => 120.0,
            Self::FiveMinutes => 300.0,
            Self::TenMinutes => 600.0,
            Self::TwentyMinutes => 1_200.0,
        }
    }

    /// Whether it bends with a turn.
    const fn bends(self) -> bool {
        matches!(self, Self::HalfMinute | Self::OneMinute)
    }
}

/// What the crew sets for them. As they stand in 02177-03b#fig-5-8. Basis of that: derived.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct VectorSetup {
    /// There is a track vector.
    pub track: bool,
    /// How far ahead that looks.
    pub look: LookAhead,
    /// There is an arc where the selected altitude is reached.
    pub altitude: bool,
    /// There is an arrow of the wind.
    pub wind: bool,
    /// There is a ring as far away as the fuel lasts.
    pub fuel: bool,
    /// The fuel that is held back for so many minutes of the flight.
    pub reserve_min: u16,
}

impl Default for VectorSetup {
    fn default() -> Self {
        Self {
            track: false,
            look: LookAhead::OneMinute,
            altitude: false,
            wind: false,
            fuel: false,
            reserve_min: 45,
        }
    }
}

/// Where the aircraft reaches the selected altitude.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AltitudeArc {
    /// The place.
    pub at: Spot,
    /// The true track there, degrees.
    pub track_deg: f64,
}

/// The wind that carries the aircraft.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindArrow {
    /// Where it blows to, degrees from true north.
    pub to_deg: f64,
    /// Knots.
    pub speed_kt: f64,
}

/// As far as the aircraft gets in every direction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reach {
    /// The middle, which the wind moves away from the aircraft.
    pub middle: Spot,
    /// How far it is from there to the ring, nautical miles.
    pub radius_nm: f64,
}

/// As far as the fuel takes the aircraft.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FuelRange {
    /// Until there is none left.
    pub to_the_last: Reach,
    /// Until only the reserve is left, and when that is. None: that is so already.
    pub to_the_reserve: Option<(Reach, Duration)>,
}

/// What a map shows of all this.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vectors {
    /// The way of the aircraft over the ground in the time ahead.
    pub track: Option<Line>,
    /// Where it reaches the selected altitude.
    pub altitude: Option<AltitudeArc>,
    /// The wind.
    pub wind: Option<WindArrow>,
    /// How far the fuel lasts.
    pub fuel: Option<FuelRange>,
}

/// How the aircraft moves over the ground.
#[derive(Clone, Copy)]
struct Moves {
    at: LatLon,
    track_deg: f64,
    speed_kt: f64,
}

impl Vectors {
    /// Those that the crew wants on a map with so much `room`.
    pub(super) fn of(room: Room, now: Time, readings: &Readings<'_>, counted: &Counted) -> Self {
        let setup = counted.setup.map.vectors;
        let ground = counted.plan.whereabouts(now, readings).either();
        let motion = ground.track.valid().zip(ground.ground_speed.valid());
        let moves = ground.at.zip(motion).map(|(at, (track, speed))| Moves {
            at,
            track_deg: track.0,
            speed_kt: speed.0,
        });
        let Some(moves) = moves.filter(|moves| moves.speed_kt >= LEAST_KT) else {
            return Self::default();
        };
        // 02177-03b#s5-2-wind-vector-on-mfd, 02177-03b#s3-1-resetting-the-fuel-totalizer
        let has_wind =
            setup.wind && matches!(room, Room::Whole | Room::BesideColumn | Room::BesidePlan);
        let has_fuel = setup.fuel && matches!(room, Room::Whole | Room::Inset | Room::InsetAtRight);
        let air = (has_wind || has_fuel).then(|| through_air(now, readings, counted));
        let air = air.flatten();
        let wind = air.map(|(_, wind)| wind).filter(|_| has_wind);
        let track = || moves.track(setup.look, now, readings);
        let altitude = || moves.altitude(now, readings, counted);
        let fuel = |air| {
            let sources = Sources {
                now,
                readings,
                counted,
                engine: counted.strip.shown(),
            };
            fuel(moves.at, air, sources.endurance()?, setup.reserve_min)
        };
        Self {
            track: setup.track.then(track).flatten(),
            altitude: setup.altitude.then(altitude).flatten(),
            wind: wind.filter(|wind| wind.speed_kt >= LEAST_WIND_KT),
            fuel: air.filter(|_| has_fuel).and_then(fuel),
        }
    }
}

impl Moves {
    /// The way ahead for so long. None: it would bend with a turn, and nobody knows whether there is one.
    fn track(&self, look: LookAhead, now: Time, readings: &Readings<'_>) -> Option<Line> {
        let seconds = look.seconds();
        let far_nm = self.speed_kt * seconds / HOUR_S;
        let turn_deg_s = if look.bends() {
            let is_broken = has_broken(readings, UnitKind::Attitude, 1, now);
            let lies = told(readings.attitude, UnitKind::Attitude, 1, now);
            lies.turn.valid().filter(|_| !is_broken)?.0
        } else {
            0.0
        };
        let bend_deg = (turn_deg_s * seconds).clamp(-MOST_DEG, MOST_DEG);
        if bend_deg.abs() < LEAST_DEG {
            let to = self.at.moved(self.track_deg, far_nm);
            return Some(Line::Straight([self.at, to].map(Spot::of)));
        }
        let radius_nm = self.speed_kt / HOUR_S / turn_deg_s.abs().to_radians();
        let beside_deg = 90.0_f64.copysign(turn_deg_s);
        Some(Line::Arc {
            centre: Spot::of(self.at.moved(self.track_deg + beside_deg, radius_nm)),
            radius_nm: radius_nm as f32,
            from_deg: wrap_360(self.track_deg - beside_deg) as f32,
            sweep_deg: bend_deg as f32,
        })
    }

    /// Where the selected altitude is reached. None: it is not, or nobody knows how the aircraft climbs.
    fn altitude(
        &self,
        now: Time,
        readings: &Readings<'_>,
        counted: &Counted,
    ) -> Option<AltitudeArc> {
        let instruments = &counted.instruments;
        let selected = f64::from(instruments.selected.shown(now).feet?);
        let left_ft = selected - instruments.altitude.valid()?.0;
        let air = told(readings.air, UnitKind::AirData, 1, now);
        let climb_fpm = air.vertical_speed.valid()?.0;
        let minutes = left_ft / climb_fpm;
        if climb_fpm.abs() < LEAST_FPM || minutes <= 0.0 {
            return None;
        }
        let far_nm = self.speed_kt * minutes / 60.0;
        Some(AltitudeArc {
            at: Spot::of(self.at.moved(self.track_deg, far_nm)),
            track_deg: self.track_deg,
        })
    }
}

/// How fast the aircraft moves through the air, in knots, and the wind that carries it. None: it is not known.
fn through_air(now: Time, readings: &Readings<'_>, counted: &Counted) -> Option<(f64, WindArrow)> {
    let plan = &counted.plan;
    let ground = plan.whereabouts(now, readings).either();
    let air = told(readings.air, UnitKind::AirData, 1, now);
    let flown = Flown {
        heading: North::True.measured(nose(readings, now).magnetic, ground.east),
        true_airspeed: true_airspeed(&air),
        track: ground.track,
        ground_speed: ground.ground_speed,
    };
    let wind = flown.wind().filter(|_| plan.tells_wind())?;
    let arrow = WindArrow {
        to_deg: wrap_360(wind.from.0 + 180.0),
        speed_kt: wind.speed.0,
    };
    Some((flown.true_airspeed.valid()?.0, arrow))
}

/// How far the fuel for so many `hours`, of which it keeps back a reserve, takes an aircraft that is `at` this place now.
/// None: there is no fuel, or it lasts so long that there is no map with the ring.
fn fuel(
    at: LatLon,
    (speed_kt, wind): (f64, WindArrow),
    hours: f64,
    reserve_min: u16,
) -> Option<FuelRange> {
    let reach = |hours: f64| Reach {
        middle: Spot::of(at.moved(wind.to_deg, wind.speed_kt * hours)),
        radius_nm: speed_kt * hours,
    };
    let farthest_nm = (speed_kt + wind.speed_kt) * hours;
    if hours <= 0.0 || farthest_nm.is_nan() || farthest_nm > MOST_NM {
        return None;
    }
    let left_h = hours - f64::from(reserve_min) / 60.0;
    let left = Duration::try_from_secs_f64(left_h * HOUR_S).ok();
    let left = left.filter(|left| !left.is_zero());
    Some(FuelRange {
        to_the_last: reach(hours),
        to_the_reserve: left.map(|left| (reach(left_h), left)),
    })
}
