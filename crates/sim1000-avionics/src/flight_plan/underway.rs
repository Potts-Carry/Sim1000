// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The aircraft on its way along the plan: when the next leg follows.

use core::time::Duration;

use avionics_base::earth::{LatLon, wrap_180, wrap_360};
use avionics_base::laws;
use avionics_base::legs::{Flown, Moving, Pace, Path, Turning, Wind};
use avionics_base::navdata::NavDb;
use avionics_base::readings::{Bearing, Degrees, Feet, Knots, Readings, UnitKind};
use avionics_base::time::Time;
use avionics_plan::TurnAhead;
use avionics_systems::selected::SelectedHeading;

use super::FlightPlan;
use super::held::Seen;
use super::phases::Phase;
use super::reckoned::Whereabouts;
use crate::dead_reckoning::Placed;
use crate::navigation_source::{Course, Deviation, Leads};
use crate::setup::{North, ScaleChoice};
use crate::turn_ahead::cuts_the_corner;
use crate::unit::{nose, told, true_airspeed};

/// For so long the arrow of the course is turned over in the middle of a turn. Basis: assumed, requirement PFD-294.
const OVER: Duration = Duration::from_secs(1);

/// The turns of the legs ahead are worked out for this airspeed at least, knots: at rest they would have no width.
/// Basis: assumed, requirement MAP-265.
const SLOWEST_KT: f64 = 90.0;

/// How an aircraft turns from one leg to the next. That belongs to its installation, which can give it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Turns {
    /// How the turns are planned.
    pub planned: Turning,
    /// The most bank it may be flown at, degrees.
    pub limit_deg: f64,
    /// What it climbs over a nautical mile, feet. A leg that ends at an altitude is drawn by it.
    pub climb_ft_nm: f64,
}

impl Turns {
    /// Turns planned for 15 degrees of bank, and for up to 30 where they have no room.
    ///
    /// Basis: ADD-295 for the bank; the rest is assumed.
    pub const USUAL: Self = Self {
        planned: Turning {
            bank_deg: 15.0,
            steep_deg: 30.0,
            margin_deg: 0.0,
            most_deg: 120.0,
            most_nm: 10.0,
            join_deg: 45.0,
        },
        limit_deg: 30.0,
        climb_ft_nm: 500.0,
    };
}

impl FlightPlan {
    /// Goes on to the next leg where the one that is flown is over, with what the database has of an approach
    /// and of airports near, and with the scale that the crew has chosen. `altitude` is what the altimeter shows.
    /// Without a place, or a direction in which the aircraft moves, nothing is over; a place alone tells the phase
    /// of the flight and the scale.
    pub(crate) fn follow(
        &mut self,
        now: Time,
        readings: &Readings<'_>,
        altitude: Option<Feet>,
        (database, chosen): (&dyn NavDb, ScaleChoice),
    ) {
        let is_over = |turned: &Time| now.since(*turned).is_none_or(|passed| passed >= OVER);
        self.turned = self.turned.filter(|turned| !is_over(turned));
        self.follow_approach(now, database);
        self.choose_scale(chosen);
        let found = self.find(now, readings);
        let is_measured = matches!(&found, Placed::Measured(ground) if ground.at.is_some());
        let (Placed::Measured(ground) | Placed::Reckoned(ground)) = found;
        if let Some(at) = ground.at.filter(|at| self.is_between(*at)) {
            self.ocean.look(at, database);
        }
        let moving = moving(now, readings, altitude, &self.turns, &ground);
        let east = ground.east.valid();
        self.seen = moving.map(|moving| Seen { moving, east });
        match (moving, ground.at) {
            (Some(moving), _) if self.go_on(&moving) => self.turned = Some(now),
            (Some(_), _) => {}
            (None, Some(at)) => self.go_to(at, None),
            (None, None) => self.phase = self.phase_at(None, None),
        }
        self.watch_altitude(now, readings, altitude.filter(|_| is_measured));
    }

    /// Goes on along the plan with the aircraft where it really is. Whether it has come through the middle of a
    /// turn that cuts a corner.
    pub(super) fn go_on(&mut self, moving: &Moving) -> bool {
        let has_a_middle = self
            .navigation
            .flown()
            .is_some_and(|flown| cuts_the_corner(flown.row()));
        let outcome = self.navigation.step(moving);
        self.go_to(moving.at, Some(moving.track_deg));
        let flown = self.navigation.flown();
        has_a_middle && outcome.active_changed && flown.is_some_and(Flown::is_turned_onto)
    }

    /// Brings the phase of the flight and the scale of the bar to where the aircraft is, on this true track. That
    /// is for the place where it really is: the scale changes with the way that was flown.
    fn go_to(&mut self, at: LatLon, track_deg: Option<f64>) {
        self.phase = self.phase_at(Some(at), track_deg);
        self.begin_approach(matches!(self.phase, Some(Phase::Approach(_))));
        self.scale_at(at);
    }

    /// The phase of the flight with the aircraft `at` this place on this true track. While no place is known
    /// the last one stays, as in 02177-03b#tab-1-1 and #fig-5-83. Without a leg the flight is enroute, and so
    /// it is assumed to be until a place says otherwise.
    pub(super) fn phase_at(&self, at: Option<LatLon>, track_deg: Option<f64>) -> Option<Phase> {
        if self.navigation.active().is_none() {
            return Some(Phase::Enroute);
        }
        at.map_or(self.phase, |at| {
            let begins_nm = self.approach_begins_nm();
            let approach = || self.approach_at(at, track_deg);
            let phase = Phase::of(&self.navigation, at, begins_nm, approach);
            phase.map(|phase| match phase {
                Phase::Enroute if self.ocean.is_there() => Phase::Oceanic,
                phase => phase,
            })
        })
    }

    /// How far the aircraft is beside the line of the active leg, nautical miles, and how far the direction in
    /// which it moves is off that of the line there, degrees. A leg without a line has nothing beside it. None
    /// while its place or its track is not known.
    pub(crate) fn off_the_line(&self) -> Option<[f64; 2]> {
        let moving = self.seen?.moving;
        let line = self.navigation.guidance(moving.at)?;
        let off_deg = wrap_180(moving.track_deg - line.course_deg);
        Some([line.across_nm.unwrap_or(0.0).abs(), off_deg.abs()])
    }

    /// The speed and the turns by which the legs ahead are drawn. Without a known motion the air is taken to be
    /// calm.
    pub(crate) fn pace_ahead(&self) -> Pace {
        let seen = self.seen.map(|seen| seen.moving.pace);
        let pace = seen.unwrap_or(Pace {
            airspeed_kt: SLOWEST_KT,
            wind: Wind::default(),
            climb_ft_nm: self.turns.climb_ft_nm,
            limit_deg: self.turns.limit_deg,
            turning: self.turns.planned,
        });
        Pace {
            airspeed_kt: pace.airspeed_kt.max(SLOWEST_KT),
            ..pace
        }
    }

    /// The next turn along the line of the active leg. None while the plan does not go on by itself.
    pub(crate) fn turn_along(&self) -> Option<TurnAhead> {
        let seen = self.seen.filter(|_| self.navigation.waits().is_none())?;
        self.navigation.turn_ahead(&seen.moving)
    }

    /// Whether the flight along the plan is between its ends, over land or over an ocean, with the aircraft `at`
    /// this place.
    pub(super) fn is_between(&self, at: LatLon) -> bool {
        let phase = self.phase_at(Some(at), None);
        self.navigation.active().is_some() && matches!(phase, Some(Phase::Enroute | Phase::Oceanic))
    }

    /// The course along the active leg with the aircraft `at` this place, counted from this `north`, which lies
    /// `east` of true north there. None without a leg.
    pub(crate) fn course(
        &self,
        at: Option<LatLon>,
        east: Option<Degrees>,
        north: North,
    ) -> Option<Course> {
        let path = self.navigation.active()?.leg().leg().path();
        let along = |at| {
            self.along_selected(at)
                .or_else(|| self.navigation.guidance(at))
        };
        let guidance = at.and_then(along);
        let shown = guidance.map(|guidance| guidance.shown_deg).zip(east);
        let shown =
            shown.and_then(|(deg, east)| SelectedHeading::next_to(Bearing(wrap_360(deg - east.0))));
        let across_nm = guidance.and_then(|guidance| guidance.across_nm);
        let phase = self.phase_at(at, None);
        let is_approach = matches!(phase, Some(Phase::Approach(_)));
        let (is_doubtful, has_bar) = self.stands();
        let deviation = across_nm.zip(self.scale);
        let deviation = deviation.filter(|_| has_bar);
        Some(Course {
            degrees: self
                .selected_from(north)
                .or(shown.map(SelectedHeading::degrees)),
            // The bar stands where the course is, which is on the other side than the aircraft.
            deviation: deviation.map(|(nm, scale)| Deviation::Right(-nm / scale.full_nm)),
            leads: guidance.map(|guidance| {
                if guidance.is_to && self.turned.is_none() {
                    Leads::To
                } else {
                    Leads::From
                }
            }),
            across_nm,
            phase,
            is_doubtful: is_doubtful && is_approach,
            chosen_nm: self.narrowed(),
            is_heading: matches!(path, Path::Heading { .. }),
            held: self.held(),
            ..Course::default()
        })
    }
}

/// How the aircraft moves that is where `ground` says, by its first units for air and attitude.
pub(crate) fn moving(
    now: Time,
    readings: &Readings<'_>,
    altitude: Option<Feet>,
    turns: &Turns,
    ground: &Whereabouts,
) -> Option<Moving> {
    let at = ground.at?;
    let ground_speed = ground.ground_speed.valid();
    let nose = nose(readings, now).magnetic;
    let east = ground.east.valid();
    let heading = nose.valid().zip(east);
    let heading = heading.map(|(nose, east)| Bearing(wrap_360(nose.0 + east.0)));
    // One that stands goes nowhere: then the nose says where it will.
    let track = ground.track.valid().or(heading)?;
    let through_air = true_airspeed(&told(readings.air, UnitKind::AirData, 1, now)).valid();
    let wind = || laws::wind(heading?, through_air?, track, ground_speed?);
    // Without a wind the air is taken to be calm. Basis: assumed.
    let wind = wind().map_or_else(Wind::default, |(from, speed)| Wind {
        from_deg: from.0,
        kt: speed.0,
    });
    Some(Moving {
        at,
        track_deg: track.0,
        heading_deg: heading.map(|heading| heading.0),
        altitude_ft: altitude.map(|altitude| altitude.0),
        pace: Pace {
            airspeed_kt: through_air.or(ground_speed).unwrap_or(Knots(0.0)).0,
            wind,
            climb_ft_nm: turns.climb_ft_nm,
            limit_deg: turns.limit_deg,
            turning: turns.planned,
        },
        // The line that halves the turn ends a leg, however far from the point it is crossed.
        // Basis: ADD-293.
        near_nm: f64::INFINITY,
    })
}
