// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A database for the tests of the map.

use core::cell::{Cell, RefCell};
use core::ops::ControlFlow;

use avionics_base::navdata::{
    Airport, AirportMark, AirwayLeg, AirwayLevel, Count, Found, NavDbError, NavPoint, NavaidKind,
    NavaidMark, PointKind, Runway, RunwayEnd, RunwayLights, RunwaySurface, Site, Surface, Usage,
};

use super::*;

/// A region with whatever a test puts into it, which counts what it is asked for.
#[derive(Default)]
pub(in crate::deck::tests::underway::map) struct Region {
    pub(super) airports: Vec<AirportMark>,
    pub(in super::super) navaids: Vec<NavaidMark>,
    pub(super) fixes: Vec<NavPoint>,
    pub(super) airways: Vec<(&'static str, AirwayLevel, [NavPoint; 2])>,
    pub(in super::super) fails: Cell<Option<NavDbError>>,
    /// Of one airport no more can be read than its name.
    pub(super) is_torn: Cell<bool>,
    pub(super) asked: RefCell<Vec<&'static str>>,
}

impl Region {
    fn give<T>(
        &self,
        name: &'static str,
        most: usize,
        all: impl Iterator<Item = T>,
        mut each: impl FnMut(&T) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.asked.borrow_mut().push(name);
        if let Some(error) = self.fails.get() {
            return Err(error);
        }
        let mut count = Count::of(most);
        for one in all {
            if count.give(|| each(&one)).is_break() {
                break;
            }
        }
        Ok(count.found())
    }

    pub(super) fn asked(&self) -> Vec<&'static str> {
        self.asked.take()
    }
}

fn is_in([low, high]: [LatLon; 2], at: LatLon) -> bool {
    (low.lat_deg..=high.lat_deg).contains(&at.lat_deg)
        && (low.lon_deg..=high.lon_deg).contains(&at.lon_deg)
}

impl NavDb for Region {
    fn within(
        &self,
        corners: [LatLon; 2],
        kinds: &[PointKind],
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        let airports = self.airports.iter().map(|mark| &mark.point);
        let its = airports.chain(&self.fixes);
        let its = its.filter(|point| kinds.contains(&point.kind) && is_in(corners, point.at));
        let name = if kinds == [PointKind::Airport] {
            "airports"
        } else {
            "fixes"
        };
        self.give(name, most, its, |point| each(point))
    }

    fn airport(&self, ident: &str, take: &mut dyn FnMut(&Airport<'_>)) -> Result<bool, NavDbError> {
        let mut all = self.airports.iter();
        let one = all.position(|mark| *mark.point.ident == *ident);
        if self.is_torn.get() && one == Some(0) {
            return Err(NavDbError::Unreadable);
        }
        let one = one.and_then(|place| self.airports.get(place));
        if let Some(mark) = one {
            take(&Airport {
                point: mark.point.clone(),
                city: "",
                usage: mark.usage,
                site: mark.site,
                fuel: mark.serviced.then_some(true),
                fuels: &[],
                runways: &[runway(mark)],
                frequencies: &[],
                time_zone: None,
            });
        }
        Ok(one.is_some())
    }

    fn navaid_marks(
        &self,
        corners: [LatLon; 2],
        most: usize,
        each: &mut dyn FnMut(&NavaidMark) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        let its = self
            .navaids
            .iter()
            .filter(|mark| is_in(corners, mark.point.at));
        self.give("navaids", most, its, |mark| each(mark))
    }

    fn airway_legs(
        &self,
        near: LatLon,
        radius_nm: f64,
        level: AirwayLevel,
        most: usize,
        each: &mut dyn FnMut(&AirwayLeg<'_>) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        let is_there =
            |ends: &[NavPoint; 2]| ends.iter().any(|end| end.at.distance_nm(near) <= radius_nm);
        let its = self
            .airways
            .iter()
            .filter(|(_, its, ends)| *its == level && is_there(ends));
        let name = if level == AirwayLevel::Low {
            "low"
        } else {
            "high"
        };
        self.give(name, most, its, |(route, level, ends)| {
            each(&AirwayLeg {
                route,
                level: *level,
                ends: ends.clone(),
                minimum_ft: None,
            })
        })
    }
}

/// The only runway of this airport.
fn runway(mark: &AirportMark) -> Runway<'static> {
    let end = RunwayEnd {
        ident: "",
        threshold: mark.point.at,
        course_deg: 0.0,
        elevation_ft: 0.0,
        displaced_ft: 0.0,
        traffic: None,
    };
    Runway {
        length_ft: mark.point.longest_runway_ft.unwrap_or(0.0),
        width_ft: 100.0,
        surface: match mark.surface {
            Surface::Hard => RunwaySurface::Hard,
            Surface::Soft => RunwaySurface::Turf,
            Surface::Unknown => RunwaySurface::Unknown,
        },
        lights: RunwayLights::Unknown,
        ends: [end; 2],
    }
}

pub(super) fn point(name: &str, kind: PointKind, north_nm: f64) -> NavPoint {
    NavPoint::new(
        Ident::new(name).unwrap(),
        kind,
        LatLon::new(north_nm / 60.0, 0.0),
    )
}

pub(super) fn airport(name: &str, runway_ft: Option<f64>, towered: bool) -> AirportMark {
    AirportMark {
        point: NavPoint {
            longest_runway_ft: runway_ft,
            towered,
            ..point(name, PointKind::Airport, 5.0)
        },
        site: Site::Land,
        surface: Surface::Hard,
        serviced: false,
        usage: Usage::Public,
        instrument: None,
    }
}

fn navaid(name: &str, kind: PointKind, sends: NavaidKind) -> NavaidMark {
    NavaidMark {
        point: point(name, kind, 6.0),
        kind: sends,
    }
}

/// One of each kind, five miles or a little more to the north.
pub(super) fn region() -> Region {
    let fix = |name, north_nm| point(name, PointKind::Fix, north_nm);
    Region {
        airports: std::vec![
            airport("LARGE", Some(8_100.0), false),
            airport("MEDIUM", Some(5_000.0), false),
            airport("TOWER", Some(3_000.0), true),
            airport("SMALL", Some(4_999.0), false),
        ],
        navaids: std::vec![
            navaid("VOR", PointKind::Vor, NavaidKind::VorDme),
            navaid("NDB", PointKind::Ndb, NavaidKind::Ndb),
        ],
        fixes: std::vec![fix("INT", 7.0), point("VRP", PointKind::VisualPoint, 8.0)],
        airways: std::vec![
            (
                "V1",
                AirwayLevel::Low,
                [fix("LOWA", 9.0), fix("LOWB", 40.0)]
            ),
            (
                "J1",
                AirwayLevel::High,
                [fix("HIGHA", 9.0), fix("HIGHB", 40.0)]
            ),
        ],
        ..Region::default()
    }
}
