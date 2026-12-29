// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A made-up database that has all of what the pages can show, which no installed one does.

use core::ops::ControlFlow;

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::navdata::{
    Airport, AirportFrequency, ApproachGuidance, Count, Found, FrequencyUse, FuelKind, NavDb,
    NavDbError, NavPoint, NavaidKind, NavaidMark, PlaceName, PointKind, ProcedureHead,
    ProcedureKind, Region, Runway, RunwayEnd, RunwayLights, RunwaySurface, Site, StationClass,
    StationFacts, TimeZone, Usage,
};

use super::*;

/// An airport of it.
pub(super) struct Field {
    pub(super) point: NavPoint,
    pub(super) city: &'static str,
    pub(super) usage: Usage,
    pub(super) site: Site,
    pub(super) fuel: Option<bool>,
    pub(super) fuels: &'static [FuelKind],
    pub(super) runways: Vec<Runway<'static>>,
    pub(super) frequencies: Vec<AirportFrequency<'static>>,
    pub(super) zone: Option<TimeZone>,
    /// The ways to approach it. None: it does not say.
    pub(super) approaches: Option<Vec<(&'static str, ApproachGuidance)>>,
}

/// A navaid with what it sends, its city and its class.
pub(super) struct Navaid(
    pub(super) NavPoint,
    pub(super) NavaidKind,
    pub(super) &'static str,
    pub(super) Option<StationClass>,
);

pub(super) struct World {
    pub(super) fields: Vec<Field>,
    pub(super) navaids: Vec<Navaid>,
    pub(super) others: Vec<NavPoint>,
    /// The entry with this identifier cannot be read.
    pub(super) unread: Option<&'static str>,
    /// There are no other procedures than those it has.
    pub(super) knows_all_ways: bool,
}

/// A point so far north and so far east of where the aircraft begins.
pub(super) fn at(ident: &str, kind: PointKind, [north, east]: [f64; 2]) -> NavPoint {
    let place = LatLon::new(north, east);
    NavPoint::new(Ident::new(ident).unwrap(), kind, place)
}

const fn end(ident: &'static str) -> RunwayEnd<'static> {
    RunwayEnd {
        ident,
        threshold: LatLon::new(0.5, 0.0),
        course_deg: 0.0,
        elevation_ft: 833.0,
        displaced_ft: 0.0,
        traffic: None,
    }
}

fn runway(ends: [&'static str; 2], size: [f64; 2], lights: RunwayLights) -> Runway<'static> {
    Runway {
        length_ft: size[0],
        width_ft: size[1],
        surface: RunwaySurface::Hard,
        lights,
        ends: ends.map(end),
    }
}

const fn service(name: &'static str, khz: u32, usable: FrequencyUse) -> AirportFrequency<'static> {
    AirportFrequency {
        service: name,
        khz,
        usable,
        part_time: false,
        notes: &[],
    }
}

/// So many frequencies, each 25 kHz above the one before it.
pub(super) fn frequencies(count: usize) -> Vec<AirportFrequency<'static>> {
    let one = |khz| service("Tower", khz, FrequencyUse::TalkAndListen);
    let channels = (118_000..).step_by(25);
    channels.take(count).map(one).collect()
}

/// An airport of which all is known.
pub(super) fn large() -> Field {
    let point = NavPoint {
        name: PlaceName::new("Lake Side").unwrap(),
        region: Region::new("N CEN USA").unwrap(),
        elevation_ft: Some(833.0),
        ..at("KLSD", PointKind::Airport, [0.5, 0.0])
    };
    Field {
        point,
        city: "Lakes",
        usage: Usage::Public,
        site: Site::Land,
        fuel: Some(true),
        fuels: &[FuelKind::Avgas, FuelKind::Jet],
        runways: std::vec![
            // The end with the higher number is told first here.
            runway(
                ["19", "01"],
                [3_901.0, 75.0],
                RunwayLights::Piloted(123_000)
            ),
            runway(["15", "33"], [5_700.0, 100.0], RunwayLights::FullTime),
        ],
        frequencies: std::vec![
            service("ASOS", 121_225, FrequencyUse::ReceiveOnly),
            AirportFrequency {
                part_time: true,
                notes: &["Below 3000 feet"],
                ..service("Approach", 125_300, FrequencyUse::TalkAndListen)
            },
            service("ILS 33", 108_900, FrequencyUse::Navigate),
        ],
        zone: Some(TimeZone {
            standard_min: -360,
            daylight: true,
        }),
        approaches: None,
    }
}

/// One of which nothing is known but where it is.
pub(super) fn bare(ident: &str, site: Site, place: [f64; 2]) -> Field {
    Field {
        point: at(ident, PointKind::Airport, place),
        city: "",
        usage: Usage::Unknown,
        site,
        fuel: None,
        fuels: &[],
        runways: Vec::new(),
        frequencies: Vec::new(),
        zone: None,
        approaches: None,
    }
}

impl World {
    /// The large airport north of the aircraft, a bare one to the east and a heliport that is nearer than both.
    /// There are two navaids of one name.
    pub(super) fn new() -> Self {
        let khz = |point: NavPoint, khz| NavPoint {
            khz: Some(khz),
            ..point
        };
        let vor = |ident, place| at(ident, PointKind::Vor, place);
        let ndb = |ident, place| at(ident, PointKind::Ndb, place);
        Self {
            fields: std::vec![
                large(),
                bare("KEST", Site::Land, [0.0, 0.9]),
                bare("H1", Site::Heliport, [0.1, 0.1]),
            ],
            navaids: std::vec![
                Navaid(
                    khz(vor("TOP", [1.0, 0.0]), 117_800),
                    NavaidKind::Vortac,
                    "Tops",
                    Some(StationClass::Low),
                ),
                Navaid(
                    khz(vor("BVO", [2.0, 0.0]), 117_900),
                    NavaidKind::VorDme,
                    "",
                    None
                ),
                Navaid(
                    khz(ndb("TO", [0.4, 0.0]), 521),
                    NavaidKind::Locator,
                    "Lakes",
                    Some(StationClass::Locator),
                ),
                Navaid(
                    khz(vor("TO", [3.0, 0.0]), 110_000),
                    NavaidKind::Vor,
                    "",
                    None
                ),
                Navaid(
                    khz(ndb("TO", [4.0, 0.0]), 300),
                    NavaidKind::Ndb,
                    "",
                    Some(StationClass::Homing),
                ),
            ],
            others: std::vec![
                at("HORRO", PointKind::Fix, [1.0, 0.5]),
                NavPoint {
                    name: PlaceName::new("Old Mill").unwrap(),
                    ..at("AADIV", PointKind::VisualPoint, [0.0, 0.5])
                },
            ],
            unread: None,
            knows_all_ways: true,
        }
    }

    fn points(&self) -> impl Iterator<Item = &NavPoint> {
        let fields = self.fields.iter().map(|field| &field.point);
        let navaids = self.navaids.iter().map(|navaid| &navaid.0);
        fields.chain(navaids).chain(&self.others)
    }

    fn city<'a>(&'a self, point: &NavPoint) -> &'a str {
        let field = self.fields.iter().find(|field| field.point == *point);
        let navaid = self.navaids.iter().find(|navaid| navaid.0 == *point);
        let navaid = navaid.map(|navaid| navaid.2);
        field.map(|field| field.city).or(navaid).unwrap_or("")
    }

    fn give(
        &self,
        near: LatLon,
        most: usize,
        is_meant: impl Fn(&NavPoint) -> bool,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        let mut found: Vec<_> = self.points().filter(|point| is_meant(point)).collect();
        found.sort_by(|one, other| {
            let far = |point: &NavPoint| point.at.distance_nm(near);
            far(one).total_cmp(&far(other))
        });
        let mut count = Count::of(most);
        for point in found {
            if self.is_unread(&point.ident) {
                count.leave_out();
            } else if count.give(|| each(point)).is_break() {
                break;
            }
        }
        Ok(count.found())
    }

    fn is_unread(&self, ident: &str) -> bool {
        self.unread == Some(ident)
    }
}

type Each<'a> = &'a mut dyn FnMut(&NavPoint) -> ControlFlow<()>;

impl NavDb for World {
    fn airport(&self, ident: &str, take: &mut dyn FnMut(&Airport<'_>)) -> Result<bool, NavDbError> {
        if self.is_unread(ident) {
            return Err(NavDbError::Unreadable);
        }
        let field = self
            .fields
            .iter()
            .find(|field| *field.point.ident == *ident);
        if let Some(field) = field {
            take(&Airport {
                point: field.point.clone(),
                city: field.city,
                usage: field.usage,
                site: field.site,
                fuel: field.fuel,
                fuels: field.fuels,
                runways: &field.runways,
                frequencies: &field.frequencies,
                time_zone: field.zone,
            });
        }
        Ok(field.is_some())
    }

    fn named(
        &self,
        ident: &str,
        near: LatLon,
        most: usize,
        each: Each<'_>,
    ) -> Result<Found, NavDbError> {
        self.give(near, most, |point| *point.ident == *ident, each)
    }

    fn starting_with(
        &self,
        prefix: &str,
        near: LatLon,
        most: usize,
        each: Each<'_>,
    ) -> Result<Found, NavDbError> {
        self.give(near, most, |point| point.ident.starts_with(prefix), each)
    }

    fn searching(
        &self,
        text: &str,
        city: bool,
        near: LatLon,
        most: usize,
        each: Each<'_>,
    ) -> Result<Found, NavDbError> {
        let has = |point: &NavPoint| {
            let name = if city { self.city(point) } else { &*point.name };
            name.to_uppercase().contains(&text.to_uppercase())
        };
        self.give(near, most, has, each)
    }

    fn nearest(
        &self,
        kind: PointKind,
        near: LatLon,
        most: usize,
        each: Each<'_>,
    ) -> Result<Found, NavDbError> {
        self.give(near, most, |point| point.kind == kind, each)
    }

    fn navaid_marks(
        &self,
        [low, high]: [LatLon; 2],
        most: usize,
        each: &mut dyn FnMut(&NavaidMark) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        let mut count = Count::of(most);
        for Navaid(point, kind, ..) in &self.navaids {
            let is_in = (low.lat_deg..=high.lat_deg).contains(&point.at.lat_deg)
                && (low.lon_deg..=high.lon_deg).contains(&point.at.lon_deg);
            let mark = NavaidMark {
                point: point.clone(),
                kind: *kind,
            };
            if is_in && count.give(|| each(&mark)).is_break() {
                break;
            }
        }
        Ok(count.found())
    }

    fn procedures(
        &self,
        ident: &str,
        most: usize,
        each: &mut dyn FnMut(&ProcedureHead<'_>) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        let mut fields = self.fields.iter();
        let field = fields.find(|field| *field.point.ident == *ident);
        let approaches = field.and_then(|field| field.approaches.as_ref());
        let approaches = approaches.ok_or(NavDbError::Missing)?;
        let approaches = approaches.iter().map(|way| (ProcedureKind::Approach, *way));
        // Not every procedure is an approach.
        let away = (ProcedureKind::Departure, ("AWAY1", ApproachGuidance::Lnav));
        let mut count = Count::of(most);
        if !self.knows_all_ways {
            count.uncovered();
        }
        for (kind, (title, guidance)) in core::iter::once(away).chain(approaches) {
            let head = ProcedureHead {
                key: title,
                title,
                kind,
                runway: None,
                guidance,
                transitions: &[],
            };
            if count.give(|| each(&head)).is_break() {
                break;
            }
        }
        Ok(count.found())
    }

    fn station(
        &self,
        point: &NavPoint,
        take: &mut dyn FnMut(&StationFacts<'_>),
    ) -> Result<bool, NavDbError> {
        let navaid = self.navaids.iter().find(|navaid| navaid.0 == *point);
        if let Some(Navaid(_, _, city, class)) = navaid {
            take(&StationFacts {
                city,
                class: *class,
                ..StationFacts::default()
            });
        }
        Ok(navaid.is_some())
    }
}
