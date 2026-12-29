// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The procedures of the demonstration: a departure from two runways, an arrival for all of them and an approach by
//! satellites, one behind the other on the way from one airport to another. They are made up as its waypoints are. An
//! approach by sight needs none of this: the displays make it from the runways.

use avionics_base::earth::LatLon;
use avionics_base::legs::{Code, Fix, Given, Leg, Length, Side};
use avionics_base::navdata::{
    AltitudeLimit, ApproachGuidance, FixRole, MOST_PROCEDURE_LEGS, NavDbError, NavPoint, PathPoint,
    PointKind, ProcedureHead, ProcedureKind, ProcedureLeg, RunwayEnd, give_whole,
};

use super::{FIELDS, FIXES, Field, point};

/// The approach, and the runway to which it leads.
const APPROACH: &str = "R12";
const LANDING: &str = "12";
/// Where it goes down: at this angle, from this height at the runway.
const DESCENT_DEG: f64 = 3.0;
const CROSSING_FT: f64 = 50.0;

/// Those of one airport.
struct Procedures {
    airport: &'static str,
    heads: &'static [ProcedureHead<'static>],
}

const fn head(
    [key, title]: [&'static str; 2],
    kind: ProcedureKind,
    runway: Option<&'static str>,
    transitions: &'static [&'static str],
) -> ProcedureHead<'static> {
    ProcedureHead {
        key,
        title,
        kind,
        runway,
        guidance: ApproachGuidance::Lpv,
        transitions,
    }
}

const ALL: [Procedures; 2] = [
    Procedures {
        airport: "DMHB",
        heads: &[
            head(
                ["D1-10", "DEMO1"],
                ProcedureKind::Departure,
                Some("10"),
                &["DEMOB", "DEMOE"],
            ),
            head(
                ["D1-28", "DEMO1"],
                ProcedureKind::Departure,
                Some("28"),
                &["DEMOB", "DEMOE"],
            ),
        ],
    },
    Procedures {
        airport: "DMPL",
        heads: &[
            head(
                ["A2", "DEMO2"],
                ProcedureKind::Arrival,
                None,
                &["DEMOB", "DEMOC"],
            ),
            head(
                [APPROACH, "RNAV 12"],
                ProcedureKind::Approach,
                Some(LANDING),
                &["DEMOD"],
            ),
        ],
    },
];

/// The procedures of the airport with this name.
pub(super) fn heads(airport: &str) -> &'static [ProcedureHead<'static>] {
    let own = ALL.iter().find(|own| own.airport == airport);
    own.map_or(&[], |own| own.heads)
}

/// A waypoint that only procedures have, by its true bearing and distance from an airport.
struct Own {
    ident: &'static str,
    airport: &'static str,
    bearing_deg: f64,
    nm: f64,
}

/// The three last are on the line of the runway to which the approach leads.
const OWN: [Own; 4] = [
    Own {
        ident: "DEMOF",
        airport: "DMHB",
        bearing_deg: 340.0,
        nm: 6.0,
    },
    Own {
        ident: "DEMOG",
        airport: "DMPL",
        bearing_deg: 314.0,
        nm: 10.6,
    },
    Own {
        ident: "DEMOH",
        airport: "DMPL",
        bearing_deg: 314.0,
        nm: 5.6,
    },
    Own {
        ident: "DEMOI",
        airport: "DMPL",
        bearing_deg: 134.0,
        nm: 8.0,
    },
];

fn field(ident: &str) -> Option<&'static Field> {
    FIELDS.iter().find(|field| field.ident == ident)
}

/// The points that are there for the procedures alone.
pub(super) fn points() -> impl Iterator<Item = NavPoint> {
    OWN.iter().filter_map(|own| {
        let at = field(own.airport)?.place.moved(own.bearing_deg, own.nm);
        point(own.ident, PointKind::Fix, at)
    })
}

/// The end of the runway of this name, and the other one.
fn ends(airport: &str, runway: &str) -> Option<[RunwayEnd<'static>; 2]> {
    field(airport)?.runways().into_iter().find_map(|strip| {
        let [first, other] = strip.ends;
        let is_it = |end: &RunwayEnd<'_>| end.ident == runway;
        if is_it(&first) {
            Some([first, other])
        } else {
            is_it(&other).then_some([other, first])
        }
    })
}

/// To the fix of this name.
fn to(ident: &str, role: FixRole, altitude: Option<AltitudeLimit>) -> Option<ProcedureLeg> {
    let known = FIXES.iter().find(|(name, _)| *name == ident);
    let known = known.and_then(|(name, at)| point(name, PointKind::Fix, *at));
    let own = || points().find(|point| *point.ident == *ident);
    let mut leg = ProcedureLeg::to(known.or_else(own)?, role);
    leg.leg.altitude = altitude;
    Some(leg)
}

/// Straight on behind the runway up to some height, then to the first fix and from there to the transition.
fn departure(airport: &str, runway: &str, transition: Option<&str>) -> Vec<Option<ProcedureLeg>> {
    let climb = || {
        let [end, _] = ends(airport, runway)?;
        let given = Given {
            course_deg: Some(end.course_deg),
            altitude_ft: Some(end.elevation_ft + 600.0),
            ..Given::default()
        };
        let leg = Leg::coded(Code::Va, &given).ok()?;
        Some(ProcedureLeg { leg, point: None })
    };
    let first = AltitudeLimit::AtOrAbove(2_000.0);
    let mut legs = vec![climb(), to("DEMOF", FixRole::Enroute, Some(first))];
    legs.extend(transition.map(|name| to(name, FixRole::Enroute, None)));
    legs
}

/// From the transition to the fix with which the approach begins.
fn arrival(transition: Option<&str>) -> Vec<Option<ProcedureLeg>> {
    let mut legs: Vec<_> = transition
        .map(|name| to(name, FixRole::Enroute, None))
        .into_iter()
        .collect();
    let last = AltitudeLimit::At(4_000.0);
    legs.push(to("DEMOD", FixRole::Enroute, Some(last)));
    legs
}

/// Without a transition the crew is led to the final course, and it begins with that.
fn approach(airport: &str, transition: Option<&str>) -> Vec<Option<ProcedureLeg>> {
    let Some([end, _]) = ends(airport, LANDING) else {
        return vec![None];
    };
    let above = |feet| Some(AltitudeLimit::AtOrAbove(feet));
    let begins = |name| to(name, FixRole::Initial, above(4_000.0));
    let mut legs: Vec<_> = transition.map(begins).into_iter().collect();
    if transition.is_some() {
        legs.push(to("DEMOG", FixRole::Enroute, above(2_600.0)));
    }
    let last = to("DEMOH", FixRole::Final, above(1_800.0)).map(|mut last| {
        if transition.is_none()
            && let Some(point) = &last.point
        {
            let (role, altitude) = (last.leg.role, last.leg.altitude);
            last.leg = Leg::course(place(point), end.course_deg);
            (last.leg.role, last.leg.altitude) = (role, altitude);
        }
        last
    });
    let landing = point("RW12", PointKind::Runway, end.threshold).map(|threshold| {
        let mut leg = ProcedureLeg::to(threshold, FixRole::MissedApproachPoint);
        leg.leg.altitude = Some(AltitudeLimit::At(end.elevation_ft + CROSSING_FT));
        leg.leg.angle_deg = Some(-DESCENT_DEG);
        leg.leg.overfly = true;
        leg
    });
    // There it waits, on the line on which it came.
    let waits = to("DEMOI", FixRole::MissedHold, above(3_000.0)).map(|mut last| {
        if let Some(point) = &last.point {
            let (role, altitude) = (last.leg.role, last.leg.altitude);
            let length = Length::Distance(4.0);
            last.leg = Leg::hold(place(point), end.course_deg, Side::Right, length);
            (last.leg.role, last.leg.altitude) = (role, altitude);
        }
        last
    });
    let missed = to("DEMOI", FixRole::Missed, above(3_000.0));
    legs.extend([last, landing, missed, waits]);
    legs
}

fn place(point: &NavPoint) -> Fix {
    Fix {
        ident: point.ident,
        at: point.at,
    }
}

/// Gives the legs of the procedure. False: there is no such one, or it has no such transition.
pub(super) fn give(
    airport: &str,
    key: &str,
    transition: Option<&str>,
    each: &mut dyn FnMut(&ProcedureLeg),
) -> Result<bool, NavDbError> {
    let Some(head) = heads(airport).iter().find(|head| head.key == key) else {
        return Ok(false);
    };
    if transition.is_some_and(|name| !head.transitions.contains(&name)) {
        return Ok(false);
    }
    let legs = match head.kind {
        ProcedureKind::Departure => departure(airport, head.runway.unwrap_or_default(), transition),
        ProcedureKind::Arrival => arrival(transition),
        ProcedureKind::Approach => approach(airport, transition),
    };
    // A leg that the tables do not describe is no leg to leave out.
    let legs = legs
        .into_iter()
        .map(|leg| leg.ok_or(NavDbError::Unreadable));
    give_whole(legs, MOST_PROCEDURE_LEGS, each)
}

/// The line down to the runway, as fine as a satellite approach has it.
pub(super) fn path_point(airport: &str, key: &str) -> Option<PathPoint> {
    if key != APPROACH || heads(airport).iter().all(|head| head.key != key) {
        return None;
    }
    let [end, other] = ends(airport, LANDING)?;
    let beyond: LatLon = other.threshold;
    Some(PathPoint {
        threshold: end.threshold,
        elevation_ft: end.elevation_ft,
        beyond,
        crossing_ft: CROSSING_FT,
        angle_deg: Some(DESCENT_DEG),
        half_width_ft: 350.0,
    })
}

#[cfg(test)]
mod tests;
