// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What a map asks the database for.
//!
//! Each question goes through all that there is in the region, since a database names it in an order of its own: which
//! are the nearest nobody knows before the last one. Of an airport more is asked only once there is room for it.

use core::ops::ControlFlow;

use avionics_base::earth::LatLon;
use avionics_base::navdata::{
    AirportMark, AirwayLevel, Found, NavDb, NavDbError, NavPoint, NavaidMark, PointKind,
};

use super::ranked::{Rank, Ranked};
use super::{AIRPORTS, Airway, FIXES, LEGS, Mark, NAVAIDS, View, mark};
use crate::map::{Few, ShortName};
use crate::waypoint::Sign;

/// The longest runway of a large airport is as long at least, and that of a medium one: 02177-03b#tab-5-3.
const LARGE_FT: f64 = 8_100.0;
const MEDIUM_FT: f64 = 5_000.0;

/// A map and the database that is asked for it.
#[derive(Clone, Copy)]
pub(super) struct Asking<'a> {
    pub(super) view: &'a View,
    pub(super) database: &'a dyn NavDb,
}

impl Asking<'_> {
    /// Fills `its` with the airports: the large ones, then the medium ones and the small ones, as far as they are
    /// wanted. True: the database failed.
    pub(super) fn airports(
        self,
        its: &mut Few<Mark, AIRPORTS>,
        [large, medium, small]: [bool; 3],
    ) -> bool {
        let mut ranked = Ranked::of(its);
        let mut is_lost = false;
        let has_failed = self.in_fields(|corners| {
            let kinds = [PointKind::Airport];
            let each = &mut |point: &NavPoint| {
                let (class, is_wanted) = match point.longest_runway_ft {
                    Some(ft) if ft >= LARGE_FT => (0, large),
                    Some(ft) if ft >= MEDIUM_FT => (1, medium),
                    _ if point.towered => (1, medium),
                    _ => (2, small),
                };
                let far = self.view.far(point.at).filter(|_| is_wanted);
                if let Some(far) = far {
                    ranked.offer(Rank { class, far }, || {
                        let sign = self.airport(point);
                        is_lost |= sign.is_err_and(is_fault);
                        sign.ok().flatten().map(|sign| mark(point, sign))
                    });
                }
                ControlFlow::Continue(())
            };
            self.database.within(corners, &kinds, usize::MAX, each)
        });
        has_failed | is_lost
    }

    /// The sign of this airport. None: there is no more in the database than its name.
    fn airport(self, point: &NavPoint) -> Result<Option<Sign>, NavDbError> {
        let mut its = None;
        self.database.airport(&point.ident, &mut |airport| {
            its = Some(Sign::of_airport(&AirportMark::of(airport, None)));
        })?;
        Ok(its)
    }

    /// The same with the stations and the beacons.
    pub(super) fn navaids(
        self,
        its: &mut Few<Mark, NAVAIDS>,
        [stations, beacons, _]: [bool; 3],
    ) -> bool {
        let mut ranked = Ranked::of(its);
        self.in_fields(|corners| {
            let each = &mut |navaid: &NavaidMark| {
                let point = &navaid.point;
                let is_wanted = match point.kind {
                    PointKind::Ndb => beacons,
                    _ => stations,
                };
                if let Some(far) = self.view.far(point.at).filter(|_| is_wanted) {
                    let sign = Sign::of(point, Some(navaid.kind));
                    ranked.offer(Rank::of(far), || Some(mark(point, sign)));
                }
                ControlFlow::Continue(())
            };
            self.database.navaid_marks(corners, usize::MAX, each)
        })
    }

    /// The same with the intersections and the visual points.
    pub(super) fn fixes(self, its: &mut Few<Mark, FIXES>, wanted: [bool; 3]) -> bool {
        let kinds: &[PointKind] = match wanted {
            [true, true, _] => &[PointKind::Fix, PointKind::VisualPoint],
            [true, ..] => &[PointKind::Fix],
            _ => &[PointKind::VisualPoint],
        };
        let mut ranked = Ranked::of(its);
        self.in_fields(|corners| {
            let each = &mut |point: &NavPoint| {
                if let Some(far) = self.view.far(point.at) {
                    let sign = Sign::of(point, None);
                    ranked.offer(Rank::of(far), || Some(mark(point, sign)));
                }
                ControlFlow::Continue(())
            };
            self.database.within(corners, kinds, usize::MAX, each)
        })
    }

    /// The same with the legs of the airways of this `level`.
    pub(super) fn airways(self, its: &mut Few<Airway, LEGS>, level: AirwayLevel) -> bool {
        let mut ranked = Ranked::of(its);
        let (at, reach_nm) = (self.view.at, self.view.farthest_nm());
        let answer = self
            .database
            .airway_legs(at, reach_nm, level, usize::MAX, &mut |leg| {
                let ends = leg.ends.each_ref();
                if let Some(far) = self.view.far_from_leg(ends.map(|end| end.at)) {
                    ranked.offer(Rank::of(far), || {
                        Some(Airway {
                            route: ShortName::of(leg.route),
                            is_high: level == AirwayLevel::High,
                            ends: ends.map(|end| mark(end, Sign::of(end, None))),
                        })
                    });
                }
                ControlFlow::Continue(())
            });
        answer.is_err_and(is_fault)
    }

    /// Asks for each of the fields. True: the database failed in one.
    fn in_fields(self, ask: impl FnMut([LatLon; 2]) -> Result<Found, NavDbError>) -> bool {
        let answers = self.view.fields().map(ask);
        answers.fold(false, |has_failed, answer| {
            has_failed | answer.is_err_and(is_fault)
        })
    }
}

/// Whether the database is there and fails. One that has nothing here is none that fails.
pub(in crate::map) const fn is_fault(error: NavDbError) -> bool {
    !matches!(error, NavDbError::Missing | NavDbError::NotCovered)
}
