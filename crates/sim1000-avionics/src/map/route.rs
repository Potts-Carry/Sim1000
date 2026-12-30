// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The flight plan as a line on the map: its legs one after the other, each as it is or will be flown.
//!
//! Not here yet: along track waypoints, a parallel track, and where the descent begins and ends.

use core::time::Duration;

use avionics_base::earth::{LatLon, wrap_180, wrap_360};
use avionics_base::legs::{Begin, By, End, Flown, Pace, Path, Row, Segment};
use avionics_base::navdata::{NavPoint, PointKind};
use avionics_base::time::Time;
use avionics_plan::{ActiveLeg, Part, PlanLeg, Revision};

use super::few::{Few, Spot};
use crate::flight_plan::FlightPlan;
use crate::leg_name::LegName;
use crate::turn_ahead::is_one_turn;
use crate::waypoint::Sign;

/// Pieces that a map has room for: two of each leg of the longest plan. Those of the legs behind them are left
/// out, and [`Few::is_cut`] says so. Basis: assumed, requirement MAP-264.
const PIECES: usize = 200;
/// Points that it has room for: one of each leg of the longest plan.
const POINTS: usize = 100;
/// The line is drawn anew after so long, since the wind and the speed change its turns. Basis: assumed.
const ANEW: Duration = Duration::from_secs(1);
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
}

/// The flight plan as it lies on a map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Route {
    /// The ways of its legs, in the order in which they are flown.
    pub pieces: Few<Piece, PIECES>,
    /// The points at their ends.
    pub points: Few<RoutePoint, POINTS>,
    /// Which plan was drawn, when, whether the way of the active leg was known, and whether the missed approach was
    /// to be seen.
    drawn: Option<(Time, Revision, [bool; 2])>,
}

/// The part of the flight to which a leg belongs, as far as it changes how the leg is drawn: requirement FPL-006.
fn phase(leg: &PlanLeg) -> (Part, bool) {
    let part = match leg.part() {
        part @ (Part::Departure | Part::Arrival | Part::Approach) => part,
        Part::Origin | Part::BeforeDeparture | Part::Enroute | Part::Destination => Part::Enroute,
    };
    (part, part == Part::Approach && leg.role().is_missed())
}

/// How a leg is come to.
#[derive(Clone, Copy)]
struct Before {
    begin: Begin,
    /// The waypoint before the leg, if the corner there is cut.
    corner: Option<LatLon>,
    /// Nobody can know where, since the crew ends the leg before, or one farther ahead of it.
    is_anywhere: bool,
}

impl Before {
    /// From the end of `leg` on, towards the end of the one behind it. None if that is no known place.
    fn behind(leg: &PlanLeg, next: Option<&PlanLeg>) -> Option<Self> {
        let at = leg.known_end()?;
        let to = next.and_then(PlanLeg::known_end);
        let course = to.map_or(0.0, |to| at.course_deg(to));
        Some(Self::at(Begin {
            fix: Some(at),
            ..Begin::from(at, course)
        }))
    }

    const fn at(begin: Begin) -> Self {
        Self {
            begin,
            corner: None,
            is_anywhere: false,
        }
    }
}

/// A leg with what is beside it.
struct Way<'a> {
    leg: &'a PlanLeg,
    next: Option<&'a PlanLeg>,
    before: Option<Before>,
    stands: Stands,
    is_next: bool,
}

impl Way<'_> {
    /// Its row where the plan has one. That of a hold ahead is the pattern alone, since only the flight there
    /// says how it is entered.
    fn row(&self, pace: &Pace, is_cut: &mut bool) -> Option<Row> {
        let leg = self.leg.leg();
        let begin = match (leg.path(), leg.fix()) {
            (Path::Hold { inbound_deg, .. }, Some(fix)) => Begin {
                fix: Some(fix.at),
                ..Begin::from(fix.at, *inbound_deg)
            },
            _ => self.before?.begin,
        };
        let row = Row::of(leg, self.next.map(PlanLeg::leg), &begin, pace);
        *is_cut |= row.is_err();
        row.ok()?
    }

    /// Whether it begins where the aircraft happens to be, and nobody can know yet where that is: requirement MAP-268.
    fn is_anywhere(&self) -> bool {
        let has_own_place = match self.leg.leg().path() {
            Path::Course { by, .. } => matches!(by, By::To | By::From),
            Path::Arc { .. } | Path::Hold { .. } | Path::Reversal { .. } => true,
            Path::Start | Path::Track | Path::Direct | Path::Heading { .. } => false,
        };
        !has_own_place && self.before.is_some_and(|before| before.is_anywhere)
    }

    /// The waypoint at the end of its `row`, if the corner there is cut.
    fn cut(row: &Row) -> Option<LatLon> {
        let rest = row.next.turning.as_ref()?;
        let half = row.segments.last()?;
        row.next.fix.filter(|_| is_one_turn(half, rest))
    }

    /// How the piece in this place of the `row` is flown.
    fn along(&self, row: &Row, place: usize) -> Along {
        let its_corner = usize::from(Self::cut(row).is_some());
        let end = row.segments.len().saturating_sub(its_corner);
        let has_corner = self.before.is_some_and(|before| before.corner.is_some());
        if has_corner && place == 0 || place >= end {
            return Along::Corner;
        }
        let segment = row.segments.get(place);
        let is_course = match self.leg.leg().path() {
            Path::Heading { .. } => return Along::Heading,
            Path::Arc { centre, .. } => {
                matches!(segment, Some(Segment::Arc { centre: its, .. }) if its == centre)
            }
            Path::Hold { .. } => row.round.as_ref().is_none_or(|round| place >= round.from),
            Path::Reversal { .. } => matches!(segment, Some(Segment::Line { .. })),
            _ => place.checked_add(1) == Some(end),
        };
        if is_course {
            Along::Course
        } else {
            Along::Joining
        }
    }

    /// The line of a piece. That of a course goes on to the waypoints whose corners are cut.
    fn line(&self, row: &Row, place: usize, segment: &Segment) -> Line {
        let is_course = self.along(row, place) == Along::Course;
        let corner = self.before.and_then(|before| before.corner);
        let first = corner.filter(|_| is_course && place == 1);
        let is_last = place.checked_add(2) == Some(row.segments.len());
        let last = Self::cut(row).filter(|_| is_course && is_last);
        match *segment {
            Segment::Line { .. } => Line::Straight([
                Spot::of(first.unwrap_or_else(|| segment.start())),
                Spot::of(last.unwrap_or_else(|| segment.end())),
            ]),
            Segment::Arc {
                centre,
                radius_nm,
                turn,
                from_deg,
                sweep_deg,
            } => {
                let round = |from: f64, to: f64| wrap_360(turn.sign() * (to - from));
                let begins = first.map_or(from_deg, |at| centre.course_deg(at));
                let sweep = last.map_or_else(
                    || sweep_deg + round(begins, from_deg),
                    |at| round(begins, centre.course_deg(at)),
                );
                Line::Arc {
                    centre: Spot::of(centre),
                    radius_nm: radius_nm as f32,
                    from_deg: begins as f32,
                    sweep_deg: (turn.sign() * sweep) as f32,
                }
            }
        }
    }

    /// Puts its `row` on the map, with the point at its end.
    fn draw(&self, row: &Row, route: &mut Route) {
        let is_near = self.stands == Stands::Active || self.is_next;
        let joins_from_anywhere = self.before.is_some_and(|before| before.is_anywhere);
        let is_anywhere = self.is_anywhere();
        for (place, segment) in row.segments.iter().enumerate() {
            let along = self.along(row, place);
            let is_drawn = match along {
                Along::Corner => is_near,
                Along::Joining => !joins_from_anywhere,
                Along::Course | Along::Heading => !is_anywhere,
            };
            if is_drawn {
                route.pieces.push(Piece {
                    line: self.line(row, place, segment),
                    along,
                    stands: self.stands,
                    is_next: self.is_next,
                });
            }
        }
        if !is_anywhere || self.leg.known_end().is_some() {
            self.draw_point(row.next.at, route);
        }
    }

    /// Puts the point at its end on the map, which is `there` where no waypoint ends it.
    fn draw_point(&self, there: LatLon, route: &mut Route) {
        let leg = self.leg;
        let fix = || {
            let fix = leg.ends_at()?;
            Some(NavPoint::new(fix.ident, PointKind::Fix, fix.at))
        };
        // A leg can begin at its waypoint and end somewhere else.
        let ends_there = |_: &&NavPoint| leg.ends_at().is_some();
        let own = leg.point().filter(ends_there).cloned().or_else(fix);
        let at = own
            .as_ref()
            .map_or(there, |own| leg.known_end().unwrap_or(own.at));
        let is_active = self.stands == Stands::Active;
        let point = RoutePoint {
            at: Spot::of(at),
            name: LegName::of(leg),
            sign: own.as_ref().map(|own| Sign::of(own, None)),
            is_overflown: leg.leg().overfly,
            is_active,
        };
        // Two legs can end at one waypoint, as the one to a hold and the hold do. It has one label.
        let is_it =
            |other: &&mut RoutePoint| other.at == point.at && other.name.end == point.name.end;
        let other = route.points.iter_mut().find(is_it);
        let is_there = other.map(|other| other.is_active |= is_active).is_some();
        if !is_there {
            route.points.push(point);
        }
    }

    /// How the leg behind it is come to.
    fn behind(&self, row: Option<&Row>) -> Option<Before> {
        let Some(row) = row else {
            return Before::behind(self.leg, self.next);
        };
        let ends_anywhere = self.is_anywhere() && self.leg.known_end().is_none();
        Some(Before {
            begin: row.next,
            corner: Self::cut(row),
            is_anywhere: *self.leg.leg().end() == End::Crew || ends_anywhere,
        })
    }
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
            drawn: None,
        }
    }

    /// Nothing is planned.
    pub(super) const NONE: Self = Self {
        pieces: Few::NONE,
        points: Few::NONE,
        drawn: None,
    };

    /// Draws the plan if it is another one than before, or if its turns may have changed. The missed approach is not
    /// there before it is flown unless the crew wants to see it.
    pub(crate) fn follow(&mut self, now: Time, plan: &FlightPlan, shows_missed: bool) {
        let navigation = plan.navigation();
        let revision = navigation.revision();
        let how = [navigation.flown().is_some(), shows_missed];
        let is_new = self.drawn.is_none_or(|(when, of, was)| {
            let is_old = now.since(when).is_none_or(|passed| passed >= ANEW);
            is_old || of != revision || was != how
        });
        if is_new {
            self.drawn = Some((now, revision, how));
            self.draw(plan, shows_missed || navigation.goes_missed());
        }
    }

    fn draw(&mut self, plan: &FlightPlan, shows_missed: bool) {
        self.pieces.clear();
        self.points.clear();
        let navigation = plan.navigation();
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
                before = self.fly(plan, active, &pace);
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
            };
            before = self.go_on(&way, &pace);
        }
        if let Some(active) = active.filter(|_| place.is_none()) {
            self.fly(plan, active, &pace);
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
        self.pieces.clear();
        self.points.clear();
        self.drawn = None;
    }

    /// Draws the active leg: the way that is flown, or before the first step along it the one that will be. How
    /// the leg behind it is come to.
    fn fly(&mut self, plan: &FlightPlan, active: &ActiveLeg, pace: &Pace) -> Option<Before> {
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
        };
        let flown = navigation.flown().map(Flown::row);
        let made = match flown {
            Some(_) => None,
            None => way.row(pace, &mut self.pieces.is_cut),
        };
        let row = flown.or(made.as_ref());
        if let Some(row) = row {
            // What is left of the turn from the leg before is the first piece.
            let is_turned_onto = navigation.flown().is_some_and(Flown::is_turned_onto);
            if let Some(before) = way.before.as_mut().filter(|_| is_turned_onto) {
                before.corner = active.from();
            }
            way.draw(row, self);
        }
        way.behind(row)
    }
}
