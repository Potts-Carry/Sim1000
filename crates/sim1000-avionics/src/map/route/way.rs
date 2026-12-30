// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! One leg of the plan on the map: its line, how each piece of it is flown, and the point at its end.

use avionics_base::earth::{LatLon, wrap_360};
use avionics_base::legs::{Begin, By, End, Pace, Path, Row, Segment};
use avionics_base::navdata::{NavPoint, PointKind};
use avionics_plan::{Part, PlanLeg};

use super::{Along, Line, Piece, Route, RoutePoint, Stands};
use crate::leg_name::LegName;
use crate::map::few::Spot;
use crate::turn_ahead::is_one_turn;
use crate::vertical_navigation::Constraint;
use crate::waypoint::Sign;

/// The part of the flight to which a leg belongs, as far as it changes how the leg is drawn: requirement FPL-006.
pub(super) fn phase(leg: &PlanLeg) -> (Part, bool) {
    let part = match leg.part() {
        part @ (Part::Departure | Part::Arrival | Part::Approach) => part,
        Part::Origin | Part::BeforeDeparture | Part::Enroute | Part::Destination => Part::Enroute,
    };
    (part, part == Part::Approach && leg.role().is_missed())
}

/// How a leg is come to.
#[derive(Clone, Copy)]
pub(super) struct Before {
    begin: Begin,
    /// The waypoint before the leg, if the corner there is cut.
    pub(super) corner: Option<LatLon>,
    /// Nobody can know where, since the crew ends the leg before, or one farther ahead of it.
    is_anywhere: bool,
}

impl Before {
    /// From the end of `leg` on, towards the end of the one behind it. None if that is no known place.
    pub(super) fn behind(leg: &PlanLeg, next: Option<&PlanLeg>) -> Option<Self> {
        let at = leg.known_end()?;
        let to = next.and_then(PlanLeg::known_end);
        let course = to.map_or(0.0, |to| at.course_deg(to));
        Some(Self::at(Begin {
            fix: Some(at),
            ..Begin::from(at, course)
        }))
    }

    pub(super) const fn at(begin: Begin) -> Self {
        Self {
            begin,
            corner: None,
            is_anywhere: false,
        }
    }
}

/// A leg with what is beside it.
pub(super) struct Way<'a> {
    pub(super) leg: &'a PlanLeg,
    pub(super) next: Option<&'a PlanLeg>,
    pub(super) before: Option<Before>,
    pub(super) stands: Stands,
    pub(super) is_next: bool,
    /// The altitude at which its end is to be crossed.
    pub(super) constraint: Option<Constraint>,
}

impl Way<'_> {
    /// Its row where the plan has one. That of a hold ahead is the pattern alone, since only the flight there
    /// says how it is entered.
    pub(super) fn row(&self, pace: &Pace, is_cut: &mut bool) -> Option<Row> {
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
    pub(super) fn draw(&self, row: &Row, route: &mut Route) {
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
            constraint: self.constraint,
        };
        // Two legs can end at one waypoint, as the one to a hold and the hold do. It has one label.
        let is_it =
            |other: &&mut RoutePoint| other.at == point.at && other.name.end == point.name.end;
        if let Some(other) = route.points.iter_mut().find(is_it) {
            other.is_active |= is_active;
            other.constraint = other.constraint.or(point.constraint);
        } else {
            route.points.push(point);
        }
    }

    /// How the leg behind it is come to.
    pub(super) fn behind(&self, row: Option<&Row>) -> Option<Before> {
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
