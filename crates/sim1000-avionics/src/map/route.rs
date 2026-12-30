// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The flight plan as a line on the map: its legs one after the other, each as it is or will be flown.
//!
//! Not here yet: a parallel track.

mod descent;
mod way;

use core::time::Duration;

use avionics_base::earth::{LatLon, wrap_180, wrap_360};
use avionics_base::legs::{Begin, Flown, Pace};
use avionics_base::time::Time;
use avionics_plan::{ActiveLeg, LegId, PlanLeg, Revision};

use self::way::{Before, Way, phase};
use super::few::{Few, Spot};
use crate::engine_strip::Counted;
use crate::flight_plan::{FlightPlan, Held};
use crate::leg_name::LegName;
use crate::vertical_navigation::{Constraint, WayDown};
use crate::waypoint::Sign;

/// Pieces that a map has room for: two of each leg of the longest plan. Those of the legs behind them are left
/// out, and [`Few::is_cut`] says so. Basis: assumed, requirement MAP-264.
const PIECES: usize = 200;
/// Points that it has room for: one of each leg of the longest plan.
const POINTS: usize = 100;
/// The line is drawn anew after so long, since the wind and the speed change its turns. Basis: assumed.
const ANEW: Duration = Duration::from_secs(1);
/// How far the extended OBS course line reaches ahead and behind the active waypoint, nautical miles.
const OBS_EXTEND_NM: f64 = 200.0;

/// How a leg stands to the flight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stands {
    /// It is flown now.
    Active,
    /// It lies ahead in the phase of the flight in which the active one is.
    Ahead,
    /// It is flown already, or it lies in another phase.
    Apart,
}

/// How a piece of a leg is flown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Along {
    /// On the course of the leg.
    Course,
    /// On a heading, so that the wind moves the aircraft aside.
    Heading,
    /// Onto the course from where the leg before ended.
    Joining,
    /// Round the corner from the active leg to the next one, instead of over the waypoint there.
    Corner,
}

/// A line on the map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Line {
    /// The shortest way from one place to another.
    Straight([Spot; 2]),
    /// Round a centre.
    Arc {
        /// The centre.
        centre: Spot,
        /// Nautical miles.
        radius_nm: f32,
        /// The true bearing of its beginning from the centre, degrees.
        from_deg: f32,
        /// How far round it goes, degrees, above nothing to the right.
        sweep_deg: f32,
    },
}

/// A piece of the way of a leg.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    /// Where it lies.
    pub line: Line,
    /// How it is flown.
    pub along: Along,
    /// How its leg stands.
    pub stands: Stands,
    /// Its leg follows the active one.
    pub is_next: bool,
}

/// What stands at the end of a leg.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoutePoint {
    /// Where.
    pub at: Spot,
    /// What the leg is called.
    pub name: LegName,
    /// The sign of its waypoint. None: something else than a waypoint ends the leg.
    pub sign: Option<Sign>,
    /// The aircraft flies over it before it turns.
    pub is_overflown: bool,
    /// The active leg leads there.
    pub is_active: bool,
    /// The altitude at which it is to be crossed.
    pub constraint: Option<Constraint>,
}

/// After what a plan was drawn. When something of it is another, it is drawn anew.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Drawn {
    revision: Revision,
    /// The way of the active leg was known.
    is_flown: bool,
    /// The missed approach was to be seen.
    shows_missed: bool,
    /// To the end of which leg the way down led, and whether it was still to begin.
    down: Option<(LegId, bool)>,
    /// Selected OBS course when held by crew.
    obs_deg: Option<u16>,
}

/// The flight plan as it lies on a map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Route {
    /// The ways of its legs, in the order in which they are flown.
    pub pieces: Few<Piece, PIECES>,
    /// The points at their ends.
    pub points: Few<RoutePoint, POINTS>,
    /// Extended course line through the active waypoint when OBS mode is active.
    pub obs: Option<Line>,
    /// Where the way down begins on it, while that is ahead.
    pub top: Option<Spot>,
    /// Where it ends.
    pub bottom: Option<Spot>,
    drawn: Option<(Time, Drawn)>,
}

impl Route {
    /// One of these pieces and points, as far as there is room for them.
    pub fn of(
        pieces: impl IntoIterator<Item = Piece>,
        points: impl IntoIterator<Item = RoutePoint>,
    ) -> Self {
        Self {
            pieces: Few::of(pieces),
            points: Few::of(points),
            ..Self::NONE
        }
    }

    /// Nothing is planned.
    pub(super) const NONE: Self = Self {
        pieces: Few::NONE,
        points: Few::NONE,
        obs: None,
        top: None,
        bottom: None,
        drawn: None,
    };

    /// Draws the plan if it is another one than before, or if its turns may have changed. The missed approach is not
    /// there before it is flown unless the crew wants to see it.
    pub(crate) fn follow(&mut self, now: Time, counted: &Counted, shows_missed: bool) {
        let navigation = counted.plan.navigation();
        let ends = counted.vertical.ends(navigation);
        let after = Drawn {
            revision: navigation.revision(),
            is_flown: navigation.flown().is_some(),
            shows_missed,
            down: ends.map(|ends| (ends.leg, ends.top_nm.is_some())),
            obs_deg: counted.plan.selected(),
        };
        let is_as_new = self.drawn.is_some_and(|(when, drawn)| {
            now.since(when).is_some_and(|passed| passed < ANEW) && drawn == after
        });
        if !is_as_new {
            self.drawn = Some((now, after));
            let shows_missed = shows_missed || navigation.goes_missed();
            self.draw(&counted.plan, &counted.way_down(), shows_missed);
        }
    }

    fn draw(&mut self, plan: &FlightPlan, down: &WayDown<'_>, shows_missed: bool) {
        self.empty();
        let navigation = plan.navigation();
        self.obs = obs_line(plan);
        let legs = navigation.plan().legs();
        let active = navigation.active();
        let place = navigation.active_place();
        let now = active.map(|active| phase(active.leg()));
        let pace = plan.pace_ahead();
        let mut before = legs
            .first()
            .and_then(|leg| Before::behind(leg, legs.get(1)));
        // What is flown is there in any case, and with it all that belongs to the same part.
        let is_missed = |leg: &PlanLeg| phase(leg).1 && now != Some(phase(leg));
        let shown = legs.iter().enumerate();
        for (at, leg) in shown.filter(|(_, leg)| shows_missed || !is_missed(leg)) {
            let next = legs.get(at.saturating_add(1));
            let is_next = navigation.next_place() == Some(at);
            if let Some(active) = active.filter(|_| place == Some(at)) {
                before = self.fly(plan, active, down);
                // On the way to the fix of a hold the hold itself is still ahead.
                if !is_next {
                    continue;
                }
            }
            let stands = match place {
                Some(place) if at >= place && now == Some(phase(leg)) => Stands::Ahead,
                // Nothing is flown, or a point that is not in the plan.
                None if active.is_none() => Stands::Ahead,
                _ => Stands::Apart,
            };
            let way = Way {
                leg,
                next,
                before,
                stands,
                is_next,
                constraint: down.constraint(at),
            };
            before = self.go_on(&way, &pace);
            self.mark(leg, down);
        }
        if let Some(active) = active.filter(|_| place.is_none()) {
            self.fly(plan, active, down);
        }
    }

    /// Draws a way that is not flown now. How the leg behind it is come to.
    fn go_on(&mut self, way: &Way<'_>, pace: &Pace) -> Option<Before> {
        let row = way.row(pace, &mut self.pieces.is_cut);
        if let Some(row) = &row {
            way.draw(row, self);
        }
        way.behind(row.as_ref())
    }

    /// Draws these `legs`, which nobody flies, where nothing is drawn yet.
    pub(super) fn view(&mut self, legs: &[PlanLeg], pace: &Pace, shows_missed: bool) {
        let mut before = legs
            .first()
            .and_then(|leg| Before::behind(leg, legs.get(1)));
        let shown = legs.iter().enumerate();
        for (at, leg) in shown.filter(|(_, leg)| shows_missed || !phase(leg).1) {
            let way = Way {
                leg,
                next: legs.get(at.saturating_add(1)),
                before,
                stands: Stands::Ahead,
                is_next: false,
                constraint: None,
            };
            before = self.go_on(&way, pace);
        }
    }

    /// The middle between its outermost points. None without one.
    pub(super) fn middle(&self) -> Option<LatLon> {
        let first = self.points.iter().next()?.at.place();
        let mut edges = [[0.0_f64; 2]; 2];
        for point in self.points.iter() {
            let at = point.at.place();
            let north = at.lat_deg - first.lat_deg;
            // The short way round the earth, over the date line too.
            let east = wrap_180(at.lon_deg - first.lon_deg);
            for ([least, most], off) in edges.iter_mut().zip([north, east]) {
                (*least, *most) = (least.min(off), most.max(off));
            }
        }
        let [north, east] = edges.map(|[least, most]| f64::midpoint(least, most));
        Some(LatLon::new(
            first.lat_deg + north,
            wrap_180(first.lon_deg + east),
        ))
    }

    /// Leaves nothing planned.
    pub(super) fn clear(&mut self) {
        self.empty();
        self.drawn = None;
    }

    fn empty(&mut self) {
        self.pieces.clear();
        self.points.clear();
        self.obs = None;
        (self.top, self.bottom) = (None, None);
    }

    /// Draws the active leg: the way that is flown, or before the first step along it the one that will be. How
    /// the leg behind it is come to.
    fn fly(&mut self, plan: &FlightPlan, active: &ActiveLeg, down: &WayDown<'_>) -> Option<Before> {
        let navigation = plan.navigation();
        let leg = active.leg();
        let next = navigation.next_place();
        let next = next.and_then(|place| navigation.plan().legs().get(place));
        let from = active.from().map(|from| {
            let to = leg.known_end();
            let course = to.map_or(0.0, |to| from.course_deg(to));
            Begin {
                fix: Some(from),
                ..Begin::from(from, course)
            }
        });
        let mut way = Way {
            leg,
            next,
            before: from.map(Before::at),
            stands: Stands::Active,
            is_next: false,
            constraint: down.constraint_ahead(),
        };
        let flown = navigation.flown().map(Flown::row);
        let made = match flown {
            Some(_) => None,
            None => way.row(&plan.pace_ahead(), &mut self.pieces.is_cut),
        };
        let row = flown.or(made.as_ref());
        if let Some(row) = row {
            // What is left of the turn from the leg before is the first piece.
            let is_turned_onto = navigation.flown().is_some_and(Flown::is_turned_onto);
            if let Some(before) = way.before.as_mut().filter(|_| is_turned_onto) {
                before.corner = active.from();
            }
            way.draw(row, self);
            self.mark(leg, down);
        }
        way.behind(row)
    }
}

/// Extended course line through the active waypoint while OBS mode is active (`PFD-159`).
fn obs_line(plan: &FlightPlan) -> Option<Line> {
    if plan.held() != Some(Held::ByCrew) {
        return None;
    }
    let active = plan.navigation().active()?;
    let course_deg = active.direct()?.course_deg?;
    let waypoint = active.leg().ends_at()?.at;
    let back = waypoint.moved(wrap_360(course_deg + 180.0), OBS_EXTEND_NM);
    let ahead = waypoint.moved(course_deg, OBS_EXTEND_NM);
    Some(Line::Straight([Spot::of(back), Spot::of(ahead)]))
}
