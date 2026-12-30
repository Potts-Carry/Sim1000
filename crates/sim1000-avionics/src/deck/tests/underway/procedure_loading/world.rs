// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A made-up database with two airports and their procedures, which can fail and change while the crew works.

use std::cell::{Cell, RefCell};
use std::ops::ControlFlow;
use std::rc::Rc;

use avionics_base::navdata::{
    Airport, AirportFrequency, ApproachGuidance, Ended, FinalStation, FinalStationKind, Found,
    FrequencyUse, NavDb, NavDbError, PathPoint, PlaceName, ProcedureHead, Region, Runway,
    RunwayEnd, RunwayLights, RunwaySurface, Site, Usage,
};

use super::*;

/// What the database cannot read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Fails {
    Nothing,
    /// It gives what it can read of a list, and says that it has left something out.
    PartOfLists,
    /// It covers another part of the world, and has nothing here.
    Elsewhere,
    Lists,
    Legs,
    All,
    /// Which station an approach is flown by.
    Stations,
}

/// A procedure as the database has it.
#[derive(Debug, Clone)]
pub(super) struct Row {
    pub(super) airport: &'static str,
    pub(super) key: &'static str,
    pub(super) title: &'static str,
    pub(super) kind: ProcedureKind,
    pub(super) runway: Option<&'static str>,
    pub(super) guidance: ApproachGuidance,
    pub(super) transitions: Vec<&'static str>,
}

pub(super) struct World {
    pub(super) rows: RefCell<Vec<Row>>,
    pub(super) fails: Cell<Fails>,
    /// The final fix lies so far north of where it was at first.
    pub(super) moved_deg: Cell<f64>,
    /// So many legs more has each departure.
    pub(super) more_legs: Cell<u8>,
    /// The frequency of the localizer.
    pub(super) localizer_khz: Cell<u32>,
    /// How often the legs of a procedure were asked for.
    pub(super) asked: Cell<u32>,
}

/// The same world for the deck and for the test.
#[derive(Clone)]
pub(super) struct Shared(pub(super) Rc<World>);

const fn row(
    (airport, key, title): (&'static str, &'static str, &'static str),
    kind: ProcedureKind,
    runway: Option<&'static str>,
) -> Row {
    Row {
        airport,
        key,
        title,
        kind,
        runway,
        guidance: ApproachGuidance::Visual,
        transitions: Vec::new(),
    }
}

/// AWAY4 leads from both runways of AAAA to three places, and from the second one to two of them. The other
/// departure leads from every runway to one place.
fn departures() -> Vec<Row> {
    let of = |key, title, runway, transitions| Row {
        transitions,
        ..row(("AAAA", key, title), ProcedureKind::Departure, runway)
    };
    std::vec![
        of("D1", "WEST2", None, Vec::new()),
        of("D2", "AWAY4", Some("19"), std::vec!["NORTH", "EAST"]),
        of(
            "D3",
            "AWAY4",
            Some("01"),
            std::vec!["NORTH", "EAST", "SOUTH"]
        ),
    ]
}

/// INTO3 comes from two places, of which FAR leads to one runway alone.
fn arrivals() -> Vec<Row> {
    let of = |key, title, runway, transitions| Row {
        transitions,
        ..row(("BBBB", key, title), ProcedureKind::Arrival, runway)
    };
    std::vec![
        of("S1", "INTO3", Some("36"), std::vec!["FAR", "NEAR"]),
        of("S2", "INTO3", Some("18"), std::vec!["NEAR"]),
        of("S3", "DOWN1", None, Vec::new()),
    ]
}

/// In another order than that of the list.
fn approaches() -> Vec<Row> {
    use ApproachGuidance::{Ils, LnavPlusV, Lpv, Ndb, Vor};
    let of = |key, title, runway, guidance, transitions| Row {
        guidance,
        transitions,
        ..row(("BBBB", key, title), ProcedureKind::Approach, Some(runway))
    };
    std::vec![
        of("N36", "NDB 36", "36", Ndb, Vec::new()),
        of("V36", "VOR 36", "36", LnavPlusV, Vec::new()),
        of("V18", "VOR 18", "18", Vor, std::vec!["BEGIN"]),
        of("R36", "RNAV Y 36", "36", Lpv, std::vec!["BEGIN", "OTHER"]),
        of("R18", "RNAV 18", "18", Lpv, std::vec!["BEGIN"]),
        of("I36", "ILS 36", "36", Ils, std::vec!["BEGIN"]),
    ]
}

impl Shared {
    pub(super) fn new() -> Self {
        let mut rows = departures();
        rows.extend(arrivals());
        rows.extend(approaches());
        Self(Rc::new(World {
            rows: RefCell::new(rows),
            fails: Cell::new(Fails::Nothing),
            moved_deg: Cell::default(),
            more_legs: Cell::default(),
            localizer_khz: Cell::new(110_300),
            asked: Cell::default(),
        }))
    }

    fn check(&self, fails: &[Fails]) -> Result<(), NavDbError> {
        if fails.contains(&self.0.fails.get()) {
            return Err(NavDbError::Unreadable);
        }
        Ok(())
    }

    /// The legs of a procedure from the airport to the north or from there.
    fn legs(&self, row: &Row, transition: Option<&str>) -> Vec<ProcedureLeg> {
        let to = |ident: &str, north, role| ProcedureLeg::to(fix(ident, north), role);
        let runway = |north, role| {
            let ident = std::format!("RW{}", row.runway.unwrap_or("01"));
            to(&ident, north, role)
        };
        match row.kind {
            ProcedureKind::Departure => {
                let mut legs: Vec<_> = until_told(6_368.0).into_iter().collect();
                legs.push(to("AWAY", 0.5, FixRole::Enroute));
                legs.extend(transition.map(|name| to(name, 0.7, FixRole::Enroute)));
                let more = (0..self.0.more_legs.get()).map(|number| std::format!("M{number}"));
                legs.extend(more.map(|name| to(&name, 0.7, FixRole::Enroute)));
                legs
            }
            ProcedureKind::Arrival => {
                let mut legs: Vec<_> = transition
                    .map(|name| to(name, 2.5, FixRole::Enroute))
                    .into_iter()
                    .collect();
                legs.push(to("INTO", 3.0, FixRole::Enroute));
                legs
            }
            ProcedureKind::Approach => {
                let mut last = to("FINAL", FINAL_DEG + self.0.moved_deg.get(), FixRole::Final);
                let mut legs = Vec::new();
                match transition {
                    Some(name) => legs.push(to(name, 3.5, FixRole::Initial)),
                    None => {
                        let point = last.point.as_ref().unwrap();
                        let at = Fix {
                            ident: point.ident,
                            at: point.at,
                        };
                        last.leg = Leg::course(at, 0.0);
                        last.leg.role = FixRole::Final;
                    }
                }
                legs.push(last);
                if row.guidance == ApproachGuidance::Vor {
                    let station = NavPoint {
                        kind: PointKind::Vor,
                        khz: Some(113_400),
                        ..fix("VVV", 3.9)
                    };
                    legs.push(ProcedureLeg::to(station, FixRole::Enroute));
                }
                legs.push(runway(3.98, FixRole::MissedApproachPoint));
                legs.push(to("GOING", 4.4, FixRole::Missed));
                legs
            }
        }
    }
}

/// The final fix is so far north, and the line leads to the north.
pub(super) const FINAL_DEG: f64 = 3.8;

/// On a heading until the aircraft is so high, and then until the crew ends it.
fn until_told(feet: f64) -> [ProcedureLeg; 2] {
    let given = Given {
        course_deg: Some(18.0),
        altitude_ft: Some(feet),
        ..Given::default()
    };
    [Code::Va, Code::Vm].map(|code| ProcedureLeg {
        leg: Leg::coded(code, &given).unwrap(),
        point: None,
    })
}

fn point(ident: &str) -> Option<NavPoint> {
    let (north, name) = match ident {
        "AAAA" => (0.0, "South Field"),
        "BBBB" => (4.0, "North Field"),
        "CCCC" => (6.0, "Third Field"),
        _ => return None,
    };
    Some(NavPoint {
        name: PlaceName::new(name).unwrap(),
        region: Region::new("MO").unwrap(),
        elevation_ft: Some(600.0),
        ..NavPoint::new(
            Ident::new(ident).unwrap(),
            PointKind::Airport,
            LatLon::new(north, 0.0),
        )
    })
}

impl NavDb for Shared {
    fn named(
        &self,
        ident: &str,
        _near: LatLon,
        _most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.check(&[Fails::All])?;
        if let Some(point) = point(ident) {
            let _ended = each(&point);
        }
        Ok(ALL)
    }

    fn starting_with(
        &self,
        letters: &str,
        _near: LatLon,
        _most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.check(&[Fails::All])?;
        for ident in ["AAAA", "BBBB", "CCCC"] {
            if ident.starts_with(letters) && each(&point(ident).unwrap()).is_break() {
                break;
            }
        }
        Ok(ALL)
    }

    fn airport(&self, ident: &str, take: &mut dyn FnMut(&Airport<'_>)) -> Result<bool, NavDbError> {
        self.check(&[Fails::All])?;
        let Some(point) = point(ident) else {
            return Ok(false);
        };
        let end = |ident: &'static str, north: f64, course_deg| RunwayEnd {
            ident,
            threshold: LatLon::new(point.at.lat_deg + north, 0.0),
            course_deg,
            elevation_ft: 600.0,
            displaced_ft: 0.0,
            traffic: None,
        };
        let runway = |ends| Runway {
            length_ft: 6_000.0,
            width_ft: 100.0,
            surface: RunwaySurface::Unknown,
            lights: RunwayLights::Unknown,
            ends,
        };
        let runways = match ident {
            "AAAA" => std::vec![runway([end("01", 0.01, 10.0), end("19", 0.02, 190.0)])],
            "BBBB" => std::vec![runway([end("18", 0.0, 180.0), end("36", -0.02, 0.0)])],
            _ => Vec::new(),
        };
        let localizer = [AirportFrequency {
            service: "ILS 36",
            khz: self.0.localizer_khz.get(),
            usable: FrequencyUse::Navigate,
            part_time: false,
            notes: &[],
        }];
        take(&Airport {
            point: point.clone(),
            city: "Middle City",
            usage: Usage::Public,
            site: Site::Land,
            fuel: None,
            fuels: &[],
            runways: &runways,
            frequencies: if ident == "BBBB" { &localizer } else { &[] },
            time_zone: None,
        });
        Ok(true)
    }

    fn procedures(
        &self,
        ident: &str,
        _most: usize,
        each: &mut dyn FnMut(&ProcedureHead<'_>) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.check(&[Fails::Lists, Fails::All])?;
        if self.0.fails.get() == Fails::Elsewhere {
            let covered = false;
            return Ok(Found { covered, ..ALL });
        }
        for row in self
            .0
            .rows
            .borrow()
            .iter()
            .filter(|row| row.airport == ident)
        {
            let head = ProcedureHead {
                key: row.key,
                title: row.title,
                kind: row.kind,
                runway: row.runway,
                guidance: row.guidance,
                transitions: &row.transitions,
            };
            if each(&head).is_break() {
                break;
            }
        }
        let left_out = u32::from(self.0.fails.get() == Fails::PartOfLists);
        Ok(Found { left_out, ..ALL })
    }

    fn procedure(
        &self,
        ident: &str,
        key: &str,
        transition: Option<&str>,
        each: &mut dyn FnMut(&ProcedureLeg),
    ) -> Result<bool, NavDbError> {
        self.0.asked.update(|asked| asked.wrapping_add(1));
        self.check(&[Fails::All])?;
        let rows = self.0.rows.borrow();
        let mut rows = rows.iter();
        let is_it = |row: &&Row| row.airport == ident && row.key == key;
        let is_here = self.0.fails.get() != Fails::Elsewhere;
        let Some(row) = rows.find(is_it).filter(|_| is_here) else {
            return Ok(false);
        };
        for (place, leg) in self.legs(row, transition).iter().enumerate() {
            if place > 0 {
                // It fails in the middle of them.
                self.check(&[Fails::Legs])?;
            }
            each(leg);
        }
        self.check(&[Fails::Legs])?;
        Ok(true)
    }

    fn final_station(&self, ident: &str, key: &str) -> Result<Option<FinalStation>, NavDbError> {
        self.check(&[Fails::Stations, Fails::All])?;
        let rows = self.0.rows.borrow();
        let row = rows
            .iter()
            .find(|row| (row.airport, row.key) == (ident, key));
        let station = row.and_then(|row| match row.guidance {
            ApproachGuidance::Ils => Some((
                FinalStationKind::Localizer,
                "ILOC",
                self.0.localizer_khz.get(),
            )),
            ApproachGuidance::Vor => Some((FinalStationKind::Range, "VVV", 113_400)),
            ApproachGuidance::Ndb => Some((FinalStationKind::Beacon, "NN", 344)),
            _ => None,
        });
        Ok(station.map(|(kind, ident, khz)| FinalStation {
            kind,
            ident: Ident::new(ident).unwrap(),
            at: LatLon::new(4.02, 0.0),
            khz: Some(khz),
        }))
    }

    fn path_point(&self, _ident: &str, key: &str) -> Result<Option<PathPoint>, NavDbError> {
        self.check(&[Fails::All])?;
        Ok((key == "R36").then(|| PathPoint {
            threshold: LatLon::new(3.98, 0.0),
            elevation_ft: 600.0,
            beyond: LatLon::new(4.0, 0.0),
            crossing_ft: 50.0,
            angle_deg: Some(3.0),
            half_width_ft: 350.0,
        }))
    }
}

const ALL: Found = Found {
    ended: Ended::All,
    left_out: 0,
    covered: true,
};
