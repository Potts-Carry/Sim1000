// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The waypoints and the procedures of the demonstration, so that there is something to find, to fly to and to make a
//! plan of. All of them are made up: a real place that is called the same has nothing to do with them.

use std::ops::ControlFlow;

use avionics_base::earth::{FEET_PER_NM, LatLon};
use avionics_base::memory::Ident;
use avionics_base::navdata::{
    Airport, AirportFrequency, AirwayLeg, AirwayLevel, Count, Found, FrequencyUse, FuelKind, NavDb,
    NavDbError, NavPoint, PathPoint, PlaceName, PointKind, ProcedureHead, ProcedureLeg, Region,
    Runway, RunwayEnd, RunwayLights, RunwaySurface, Site, Usage,
};

use super::units::{LETTERS, STATION, STATION_KHZ};

mod procedures;

/// Where all of it is said to be.
const REGION: &str = "DEMO";

/// A runway: both ends, the true course of landing on the first, its length and width in feet, what it is made of and
/// how it is lit.
struct Strip {
    ends: [&'static str; 2],
    course_deg: f64,
    size_ft: [f64; 2],
    surface: RunwaySurface,
    lights: RunwayLights,
}

struct Field {
    ident: &'static str,
    name: &'static str,
    city: &'static str,
    place: LatLon,
    elevation_ft: f64,
    towered: bool,
    fuels: &'static [FuelKind],
    /// The longest first.
    runways: &'static [Strip],
    frequencies: &'static [AirportFrequency<'static>],
}

const fn service(
    service: &'static str,
    khz: u32,
    usable: FrequencyUse,
) -> AirportFrequency<'static> {
    AirportFrequency {
        service,
        khz,
        usable,
        part_time: false,
        notes: &[],
    }
}

const fn talk(name: &'static str, khz: u32) -> AirportFrequency<'static> {
    service(name, khz, FrequencyUse::TalkAndListen)
}

const FIELDS: [Field; 4] = [
    Field {
        ident: "DMHB",
        name: "Harbor Demonstration",
        city: "Harbor",
        place: LatLon::new(37.55, -122.45),
        elevation_ft: 30.0,
        towered: true,
        fuels: &[FuelKind::Avgas, FuelKind::Jet],
        runways: &[
            Strip {
                ends: ["10", "28"],
                course_deg: 114.0,
                size_ft: [6_400.0, 150.0],
                surface: RunwaySurface::Hard,
                lights: RunwayLights::FullTime,
            },
            Strip {
                ends: ["01", "19"],
                course_deg: 26.0,
                size_ft: [3_100.0, 75.0],
                surface: RunwaySurface::Hard,
                lights: RunwayLights::None,
            },
        ],
        frequencies: &[
            service("ATIS", 127_450, FrequencyUse::ReceiveOnly),
            talk("Tower", 118_900),
            talk("Ground", 121_800),
        ],
    },
    Field {
        ident: "DMVY",
        name: "Valley Demonstration",
        city: "Valley",
        place: LatLon::new(37.72, -121.98),
        elevation_ft: 410.0,
        towered: false,
        fuels: &[FuelKind::Avgas],
        runways: &[Strip {
            ends: ["07", "25"],
            course_deg: 84.0,
            size_ft: [3_900.0, 75.0],
            surface: RunwaySurface::Hard,
            lights: RunwayLights::Piloted(122_800),
        }],
        frequencies: &[talk("CTAF", 122_800)],
    },
    Field {
        ident: "DMRG",
        name: "Ridge Demonstration",
        city: "Ridge",
        place: LatLon::new(37.22, -122.2),
        elevation_ft: 1_860.0,
        towered: false,
        fuels: &[],
        runways: &[Strip {
            ends: ["15", "33"],
            course_deg: 163.0,
            size_ft: [2_400.0, 60.0],
            surface: RunwaySurface::Turf,
            lights: RunwayLights::None,
        }],
        frequencies: &[talk("CTAF", 122_900)],
    },
    Field {
        ident: "DMPL",
        name: "Plains Demonstration",
        city: "Plains",
        place: LatLon::new(37.15, -121.35),
        elevation_ft: 190.0,
        towered: true,
        fuels: &[FuelKind::Avgas, FuelKind::Jet],
        runways: &[Strip {
            ends: ["12", "30"],
            course_deg: 134.0,
            size_ft: [9_000.0, 150.0],
            surface: RunwaySurface::Hard,
            lights: RunwayLights::FullTime,
        }],
        frequencies: &[
            service("ATIS", 128_250, FrequencyUse::ReceiveOnly),
            talk("Tower", 120_700),
        ],
    },
];

/// Points without anything on the ground.
const FIXES: [(&str, LatLon); 5] = [
    ("DEMOA", LatLon::new(37.35, -122.4)),
    ("DEMOB", LatLon::new(37.45, -122.1)),
    ("DEMOC", LatLon::new(37.6, -121.7)),
    ("DEMOD", LatLon::new(37.3, -121.7)),
    ("DEMOE", LatLon::new(37.85, -122.3)),
];

/// An airway through some of them.
const AIRWAYS: [(&str, AirwayLevel, &[&str]); 2] = [
    ("V901", AirwayLevel::Low, &["DEMOA", "DEMOB", "DEMOC"]),
    ("J902", AirwayLevel::High, &["DEMOE", "DEMOB", "DEMOD"]),
];

/// The database of the demonstration.
#[derive(Debug, Clone, Copy)]
pub(crate) struct World;

/// A point with a name of its own and nothing else. None: the name is too long, which a test rules out.
fn point(ident: &str, kind: PointKind, at: LatLon) -> Option<NavPoint> {
    Some(NavPoint {
        region: Region::new(REGION).ok()?,
        ..NavPoint::new(Ident::new(ident).ok()?, kind, at)
    })
}

fn station() -> Option<NavPoint> {
    Some(NavPoint {
        name: PlaceName::new("Demonstration").ok()?,
        khz: Some(STATION_KHZ as u32),
        ..point(LETTERS, PointKind::Vor, STATION)?
    })
}

impl Field {
    fn point(&self) -> Option<NavPoint> {
        Some(NavPoint {
            name: PlaceName::new(self.name).ok()?,
            elevation_ft: Some(self.elevation_ft),
            longest_runway_ft: self.runways.first().map(|longest| longest.size_ft[0]),
            towered: self.towered,
            ..point(self.ident, PointKind::Airport, self.place)?
        })
    }

    /// All runways cross in the middle of the field.
    fn runways(&self) -> Vec<Runway<'static>> {
        let runway = |strip: &Strip| {
            let [length_ft, width_ft] = strip.size_ft;
            let end = |ident, course_deg: f64| RunwayEnd {
                ident,
                threshold: self
                    .place
                    .moved(course_deg + 180.0, length_ft / 2.0 / FEET_PER_NM),
                course_deg,
                elevation_ft: self.elevation_ft,
                displaced_ft: 0.0,
                traffic: None,
            };
            let [first, other] = strip.ends;
            Runway {
                length_ft,
                width_ft,
                surface: strip.surface,
                lights: strip.lights,
                ends: [
                    end(first, strip.course_deg),
                    end(other, (strip.course_deg + 180.0) % 360.0),
                ],
            }
        };
        self.runways.iter().map(runway).collect()
    }
}

/// Every point that there is.
fn points() -> impl Iterator<Item = NavPoint> {
    let fixes = FIXES.iter();
    let fixes = fixes.filter_map(|(ident, at)| point(ident, PointKind::Fix, *at));
    FIELDS
        .iter()
        .filter_map(Field::point)
        .chain(station())
        .chain(fixes)
        .chain(procedures::points())
}

type Each<'a> = &'a mut dyn FnMut(&NavPoint) -> ControlFlow<()>;

/// Gives those that are meant, the nearest first.
fn give(near: LatLon, most: usize, is_meant: impl Fn(&NavPoint) -> bool, each: Each<'_>) -> Found {
    let mut meant: Vec<_> = points().filter(is_meant).collect();
    let far = |point: &NavPoint| point.at.distance_nm(near);
    meant.sort_by(|one, other| far(one).total_cmp(&far(other)));
    let mut count = Count::of(most);
    for point in &meant {
        if count.give(|| each(point)).is_break() {
            break;
        }
    }
    count.found()
}

impl NavDb for World {
    fn airport(&self, ident: &str, take: &mut dyn FnMut(&Airport<'_>)) -> Result<bool, NavDbError> {
        let field = FIELDS.iter().find(|field| field.ident == ident);
        let Some((field, point)) =
            field.and_then(|field| field.point().map(|point| (field, point)))
        else {
            return Ok(false);
        };
        take(&Airport {
            point,
            city: field.city,
            usage: Usage::Public,
            site: Site::Land,
            fuel: Some(!field.fuels.is_empty()),
            fuels: field.fuels,
            runways: &field.runways(),
            frequencies: field.frequencies,
            time_zone: None,
        });
        Ok(true)
    }

    fn named(
        &self,
        ident: &str,
        near: LatLon,
        most: usize,
        each: Each<'_>,
    ) -> Result<Found, NavDbError> {
        Ok(give(near, most, |point| *point.ident == *ident, each))
    }

    fn starting_with(
        &self,
        prefix: &str,
        near: LatLon,
        most: usize,
        each: Each<'_>,
    ) -> Result<Found, NavDbError> {
        let begins = |point: &NavPoint| point.ident.starts_with(prefix);
        Ok(give(near, most, begins, each))
    }

    fn searching(
        &self,
        text: &str,
        city: bool,
        near: LatLon,
        most: usize,
        each: Each<'_>,
    ) -> Result<Found, NavDbError> {
        let text = text.to_uppercase();
        let has = |point: &NavPoint| {
            let mut fields = FIELDS.iter();
            let field = fields.find(|field| *field.ident == *point.ident);
            let name = if city {
                field.map_or("", |field| field.city)
            } else {
                &*point.name
            };
            name.to_uppercase().contains(&text)
        };
        Ok(give(near, most, has, each))
    }

    fn nearest(
        &self,
        kind: PointKind,
        near: LatLon,
        most: usize,
        each: Each<'_>,
    ) -> Result<Found, NavDbError> {
        Ok(give(near, most, |point| point.kind == kind, each))
    }

    fn within(
        &self,
        [low, high]: [LatLon; 2],
        kinds: &[PointKind],
        most: usize,
        each: Each<'_>,
    ) -> Result<Found, NavDbError> {
        let is_there = |point: &NavPoint| {
            let LatLon { lat_deg, lon_deg } = point.at;
            kinds.contains(&point.kind)
                && (low.lat_deg..=high.lat_deg).contains(&lat_deg)
                && (low.lon_deg..=high.lon_deg).contains(&lon_deg)
        };
        let middle = LatLon::new(
            f64::midpoint(low.lat_deg, high.lat_deg),
            f64::midpoint(low.lon_deg, high.lon_deg),
        );
        Ok(give(middle, most, is_there, each))
    }

    fn airway_legs(
        &self,
        near: LatLon,
        radius_nm: f64,
        level: AirwayLevel,
        most: usize,
        each: &mut dyn FnMut(&AirwayLeg<'_>) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        let find = |name: &&str| points().find(|point| *point.ident == **name);
        let mut count = Count::of(most);
        for (route, _, names) in AIRWAYS.iter().filter(|(_, its, _)| *its == level) {
            let its: Vec<_> = names.iter().filter_map(find).collect();
            for ends in its.windows(2) {
                let [from, to] = ends else { continue };
                let is_near = |end: &NavPoint| end.at.distance_nm(near) <= radius_nm;
                let leg = AirwayLeg {
                    route,
                    level,
                    ends: [from.clone(), to.clone()],
                    minimum_ft: None,
                };
                if (is_near(from) || is_near(to)) && count.give(|| each(&leg)).is_break() {
                    return Ok(count.found());
                }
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
        let mut count = Count::of(most);
        for head in procedures::heads(ident) {
            if count.give(|| each(head)).is_break() {
                break;
            }
        }
        Ok(count.found())
    }

    fn procedure(
        &self,
        ident: &str,
        key: &str,
        transition: Option<&str>,
        each: &mut dyn FnMut(&ProcedureLeg),
    ) -> Result<bool, NavDbError> {
        procedures::give(ident, key, transition, each)
    }

    fn path_point(&self, ident: &str, key: &str) -> Result<Option<PathPoint>, NavDbError> {
        Ok(procedures::path_point(ident, key))
    }
}

#[cfg(test)]
mod tests;
