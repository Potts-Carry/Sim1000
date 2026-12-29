// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What is told of the waypoint that is selected.

use core::ops::ControlFlow;

use avionics_base::navdata::{Found, NavDb, NavPoint, PointKind, ProcedureKind};
use avionics_base::readings::Bearing;

use super::{ApproachList, FREQUENCIES, Selected, ShownApproach};
use crate::flight_plan::Variation;
use crate::navigation_status::Ahead;
use crate::nearest::Near;
use crate::setup::North;
use crate::user_points::{Radial, Reference, UserPoint, UserPoints};
use crate::waypoint::Waypoint;
use crate::waypoint_page::{Beside, Part, facts, reference, service_name};

/// Which parts of what is told are in sight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Sight {
    /// The runway, counted from the first.
    pub(super) runway: usize,
    /// How many frequencies are above the first one, and how many approaches.
    pub(super) frequencies: usize,
    pub(super) approaches: usize,
}

/// What there is to tell of `near`.
pub(super) fn selected(
    near: &Near,
    sight: Sight,
    database: &dyn NavDb,
    points: &UserPoints,
    (variation, north): (Variation, North),
) -> Selected {
    let kind = near.sign.kind;
    if kind == PointKind::User {
        let own = points.get(near.ident);
        let nameless = NavPoint::new(near.ident, kind, near.at);
        let references = match own.and_then(|own| own_references(own, database)) {
            Some(references) => Ok(references),
            None => reference(near.at, database, variation).map(|nearest| [nearest, None]),
        };
        return Selected {
            waypoint: own.map_or_else(
                || Waypoint::of_the_database(&nameless, database),
                Waypoint::of_the_crew,
            ),
            facts: None,
            approaches: None,
            is_unreadable: references.is_err(),
            references: references.unwrap_or_default(),
        };
    }
    let waypoint = Waypoint::of_the_database(&point(near, database), database);
    let part = Part {
        runway: sight.runway,
        above: sight.frequencies,
        lines: FREQUENCIES,
    };
    let told = facts(&waypoint, part, database, (variation, north));
    let is_airport = kind == PointKind::Airport;
    Selected {
        waypoint,
        approaches: is_airport
            .then(|| approaches(&near.ident, sight.approaches, database))
            .flatten(),
        references: [None; 2],
        is_unreadable: told.is_err(),
        facts: told.unwrap_or_default(),
    }
}

/// The waypoints from which the crew has told where `own` is. None: it has not.
fn own_references(own: &UserPoint, database: &dyn NavDb) -> Option<[Option<Beside>; 2]> {
    let beside = |from: &Radial, nm: f64| Beside {
        waypoint: Waypoint::of_the_database(
            &NavPoint::new(from.ident, from.kind, from.at),
            database,
        ),
        way: Ahead {
            distance_nm: Some(nm),
            bearing: Some(Bearing(f64::from(from.tenths) / 10.0)),
        },
    };
    match &own.reference {
        Reference::Distance(Some((from, far))) => {
            Some([Some(beside(from, f64::from(*far) / 10.0)), None])
        }
        Reference::Radials(both) => Some(
            both.each_ref()
                .map(|from| Some(beside(from, from.at.distance_nm(own.at)))),
        ),
        Reference::Distance(None) | Reference::Place => None,
    }
}

/// The same waypoint with all that the database says of it. One that is no longer there keeps what the list has.
pub(super) fn point(near: &Near, database: &dyn NavDb) -> NavPoint {
    let mut point = NavPoint::new(near.ident, near.sign.kind, near.at);
    let is_it = |one: &NavPoint| (one.kind, one.at) == (near.sign.kind, near.at);
    database
        .named(&near.ident, near.at, usize::MAX, &mut |one| {
            if !is_it(one) {
                return ControlFlow::Continue(());
            }
            point = one.clone();
            ControlFlow::Break(())
        })
        .ok();
    point
}

/// The approaches to an airport, in the order of the database. None: it does not say which there are, or it has none
/// and may lack some.
fn approaches(ident: &str, above: usize, database: &dyn NavDb) -> Option<ApproachList> {
    let mut list = ApproachList {
        above,
        ..ApproachList::default()
    };
    let searched = database.procedures(ident, usize::MAX, &mut |procedure| {
        if procedure.kind == ProcedureKind::Approach {
            let line = list.all.checked_sub(above);
            if let Some(line) = line.and_then(|line| list.lines.get_mut(line)) {
                *line = Some(ShownApproach {
                    title: service_name(procedure.title),
                    guidance: procedure.guidance,
                });
            }
            list.all = list.all.saturating_add(1);
        }
        ControlFlow::Continue(())
    });
    let is_told = |found: Found| found.left_out == 0 && (found.covered || list.all > 0);
    searched.is_ok_and(is_told).then_some(list)
}
