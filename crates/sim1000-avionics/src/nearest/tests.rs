// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use core::cell::Cell;
use std::string::String;
use std::vec::Vec;
use std::{format, vec};

use avionics_base::navdata::{
    AirportFrequency, ApproachGuidance, Count, FrequencyUse, ProcedureHead, ProcedureKind, Runway,
    RunwayEnd, RunwayLights, RunwaySurface, Site, TimeZone, Usage, WantedSurface,
};
use avionics_base::readings::{Range, Reading};

use super::*;
use crate::user_points::{Comment, Reference};

mod kinds;
mod landing;

const WANTED: AirportCriteria = AirportCriteria {
    surface: WantedSurface::HardOnly,
    runway_ft: 3_000.0,
    private: true,
    heliports: false,
};

/// An airport with its runways, its services and the ways to approach it.
#[derive(Clone)]
pub(crate) struct Field {
    pub(crate) point: NavPoint,
    site: Site,
    pub(crate) usage: Usage,
    /// The length and the surface of each.
    runways: Vec<(f64, RunwaySurface)>,
    pub(crate) services: Vec<(&'static str, u32, FrequencyUse)>,
    procedures: Vec<(ProcedureKind, ApproachGuidance)>,
    /// One more of them cannot be read.
    lacks_one: bool,
}

/// What the database does when it is asked.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Mood {
    Tells,
    Fails(NavDbError),
    /// It leaves the nearest one out.
    LeavesOut,
    /// It has what it has, as the installed ones, and does not vouch for having all.
    IsPartial,
    /// It gives what is near, and fails at the end.
    BreaksOff,
}

/// What lies around the aircraft.
pub(crate) struct Around {
    pub(crate) fields: Vec<Field>,
    points: Vec<NavPoint>,
    pub(crate) mood: Cell<Mood>,
    /// How often it was asked for the nearest.
    pub(crate) asked: Cell<usize>,
}

fn place(north_nm: f64) -> LatLon {
    LatLon::new(north_nm / 60.0, 0.0)
}

fn point(ident: &str, kind: PointKind, north_nm: f64) -> NavPoint {
    NavPoint::new(Ident::new(ident).unwrap(), kind, place(north_nm))
}

/// One with a hard runway of this length.
pub(crate) fn field(ident: &str, north_nm: f64, feet: f64) -> Field {
    Field {
        point: point(ident, PointKind::Airport, north_nm),
        site: Site::Land,
        usage: Usage::Public,
        runways: vec![(feet, RunwaySurface::Hard)],
        services: Vec::new(),
        procedures: Vec::new(),
        lacks_one: false,
    }
}

pub(crate) fn around(fields: Vec<Field>, points: Vec<NavPoint>) -> Around {
    Around {
        fields,
        points,
        mood: Cell::new(Mood::Tells),
        asked: Cell::new(0),
    }
}

impl Around {
    fn give<'a>(
        &self,
        points: impl Iterator<Item = &'a NavPoint>,
        near: LatLon,
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.asked.set(self.asked.get().wrapping_add(1));
        let mut found: Vec<_> = points.collect();
        found.sort_by(|one, other| {
            let far = |point: &NavPoint| point.at.distance_nm(near);
            far(one).total_cmp(&far(other))
        });
        let mut count = Count::of(most);
        if self.mood.get() == Mood::IsPartial {
            count.uncovered();
        }
        for (place, point) in found.into_iter().enumerate() {
            if place == 0 && self.mood.get() == Mood::LeavesOut {
                count.leave_out();
            } else if count.give(|| each(point)).is_break() {
                break;
            }
        }
        match self.mood.get() {
            Mood::Fails(why) => Err(why),
            Mood::BreaksOff => Err(NavDbError::Unreadable),
            Mood::Tells | Mood::LeavesOut | Mood::IsPartial => Ok(count.found()),
        }
    }
}

impl NavDb for Around {
    fn airport(&self, ident: &str, take: &mut dyn FnMut(&Airport<'_>)) -> Result<bool, NavDbError> {
        if let Mood::Fails(why) = self.mood.get() {
            return Err(why);
        }
        let Some(field) = self
            .fields
            .iter()
            .find(|field| *field.point.ident == *ident)
        else {
            return Ok(false);
        };
        let end = RunwayEnd {
            ident: "",
            threshold: field.point.at,
            course_deg: 0.0,
            elevation_ft: 0.0,
            displaced_ft: 0.0,
            traffic: None,
        };
        let runway = |(length_ft, surface): &(f64, RunwaySurface)| Runway {
            length_ft: *length_ft,
            width_ft: 100.0,
            surface: *surface,
            lights: RunwayLights::Unknown,
            ends: [end, end],
        };
        let service = |(service, khz, usable): &(&'static str, u32, FrequencyUse)| {
            let (service, khz, usable) = (*service, *khz, *usable);
            AirportFrequency {
                service,
                khz,
                usable,
                part_time: false,
                notes: &[],
            }
        };
        let runways: Vec<_> = field.runways.iter().map(runway).collect();
        let frequencies: Vec<_> = field.services.iter().map(service).collect();
        take(&Airport {
            point: field.point.clone(),
            city: "",
            usage: field.usage,
            site: field.site,
            fuel: Some(true),
            fuels: &[],
            runways: &runways,
            frequencies: &frequencies,
            time_zone: Some(TimeZone {
                standard_min: -360,
                daylight: false,
            }),
        });
        Ok(true)
    }

    fn airports_within(
        &self,
        near: LatLon,
        reach_nm: f64,
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        let points = self.fields.iter().map(|field| &field.point);
        let points = points.filter(|point| point.at.distance_nm(near) <= reach_nm);
        self.give(points, near, most, each)
    }

    fn nearest(
        &self,
        kind: PointKind,
        near: LatLon,
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        let points = self.points.iter().filter(|point| point.kind == kind);
        self.give(points, near, most, each)
    }

    fn procedures(
        &self,
        ident: &str,
        most: usize,
        each: &mut dyn FnMut(&ProcedureHead<'_>) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        let field = self
            .fields
            .iter()
            .find(|field| *field.point.ident == *ident);
        let mut count = Count::of(most);
        if field.is_some_and(|field| field.lacks_one) {
            count.leave_out();
        }
        if self.mood.get() == Mood::IsPartial {
            count.uncovered();
        }
        for (kind, guidance) in field.into_iter().flat_map(|field| &field.procedures) {
            let head = ProcedureHead {
                key: "",
                title: "",
                kind: *kind,
                runway: None,
                guidance: *guidance,
                transitions: &[],
            };
            if count.give(|| each(&head)).is_break() {
                break;
            }
        }
        Ok(count.found())
    }
}

const AIRPORTS: Wanted = Wanted::Airports(WANTED);
const LINES: usize = 3;

/// A display with the list open, in an aircraft on the meridian.
struct Crew {
    nearest: Nearest,
    points: UserPoints,
    database: Around,
    wanted: Wanted,
    now: Time,
}

impl Crew {
    fn new(wanted: Wanted, database: Around) -> Self {
        Self {
            nearest: Nearest::default(),
            points: UserPoints::default(),
            database,
            wanted,
            now: Time::START,
        }
    }

    fn go(&mut self, ground: Placed<Whereabouts>) {
        let (points, by) = (&self.points, (&self.database as &dyn NavDb, self.now));
        self.nearest.follow(self.wanted, LINES, ground, points, by);
    }

    /// Goes on there, and tells which waypoints are in sight.
    fn at(&mut self, north_nm: f64) -> Vec<String> {
        self.go(Placed::Measured(there(north_nm)));
        self.seen()
    }

    fn list(&self) -> NearestList<LINES> {
        self.nearest.list()
    }

    fn seen(&self) -> Vec<String> {
        let lines = self.list().lines.unwrap();
        let idents = lines.iter().flatten().map(|near| near.ident);
        idents.map(|ident| ident.as_str().into()).collect()
    }

    fn selected(&self) -> String {
        self.nearest.chosen().unwrap().ident.as_str().into()
    }

    fn nobody(&mut self, ground: Whereabouts) -> Nobody {
        self.go(Placed::Measured(ground));
        self.list().lines.unwrap_err()
    }
}

/// Magnetic north lies ten degrees to the east.
fn there(north_nm: f64) -> Whereabouts {
    let all = Range::new(-180.0, 180.0).unwrap();
    Whereabouts {
        at: Some(place(north_nm)),
        east: Reading::measured(10.0, all),
        ..Whereabouts::default()
    }
}

/// So many airports, one every two miles to the north of the aircraft, which are named by their number.
fn many(count: usize) -> Vec<Field> {
    let fields = (1..=count).map(|number| {
        let far = 2.0 * number as f64;
        field(&format!("K{number:02}"), far, 5_000.0)
    });
    fields.collect()
}

/// Its owner may keep others away, and yet it is there to land on.
///
/// [2: WPT-109]
#[test]
fn a_private_airport_is_listed_and_a_heliport_is_not() {
    let [mut own, mut heliport] = ["OWN", "HELI"].map(|ident| field(ident, 1.0, 9_000.0));
    own.usage = Usage::Private;
    heliport.site = Site::Heliport;
    let mut crew = Crew::new(AIRPORTS, around(vec![own, heliport], Vec::new()));
    assert_eq!(crew.at(0.0), ["OWN"]);
}

/// The nearest comes first, and those whose runways are too short or not hard are none of them.
///
/// [2: WPT-049 normal] [2: WPT-049 limit]
#[test]
fn the_nearest_airports_with_a_runway_that_is_long_enough_are_listed() {
    let mut fields = vec![
        field("FAR", 150.0, 9_000.0),
        field("SHORT", 1.0, 2_999.0),
        field("JUST", -20.0, 3_000.0),
        field("GRASS", 2.0, 4_000.0),
        field("HELI", 3.0, 4_000.0),
        field("AWAY", 201.0, 9_000.0),
    ];
    fields[3].runways[0].1 = RunwaySurface::Soft;
    fields[4].site = Site::Heliport;
    let mut crew = Crew::new(AIRPORTS, around(fields, Vec::new()));
    assert_eq!(crew.at(0.0), ["JUST", "FAR"]);
    let list = crew.list();
    assert_eq!((list.all, list.above, list.selected), (2, 0, 0));
    assert!(!list.may_lack && !list.is_reckoned);
    let [Some(just), Some(far), None] = list.lines.unwrap() else {
        panic!("{list:?}");
    };
    let nm = just.way.distance_nm.unwrap();
    assert!((nm - 20.0).abs() < 0.1, "{nm}");
    let bearings = [just, far].map(|near| near.way.bearing.unwrap().0);
    assert_eq!(bearings, [170.0, 350.0]);
    assert!(just.sign.has_services);
}

/// The list has room for a few of up to 25, and the selected one is always among them.
#[test]
fn a_list_ends_with_the_twenty_fifth() {
    let mut crew = Crew::new(AIRPORTS, around(many(30), Vec::new()));
    assert_eq!(crew.at(0.0), ["K01", "K02", "K03"]);
    assert_eq!(crew.list().all, MOST);
    assert!(crew.nearest.turn(2));
    assert_eq!(crew.at(0.0), ["K01", "K02", "K03"]);
    assert!(crew.nearest.turn(1));
    assert_eq!(crew.at(0.0), ["K02", "K03", "K04"]);
    assert!(crew.nearest.turn(100));
    assert_eq!(crew.at(0.0), ["K23", "K24", "K25"]);
    assert!(!crew.nearest.turn(1));
    let list = crew.list();
    assert_eq!((list.above, list.selected), (22, 24));
    assert!(crew.nearest.turn(-1));
    assert_eq!(crew.at(0.0), ["K23", "K24", "K25"]);
    assert!(crew.nearest.turn(-100));
    assert_eq!(crew.at(0.0), ["K01", "K02", "K03"]);
    assert!(!crew.nearest.turn(-1));
}

/// While the crew looks at one, another that comes nearer does not take its place.
#[test]
fn the_selected_one_stays_selected_while_the_aircraft_moves() {
    let mut crew = Crew::new(AIRPORTS, around(many(30), Vec::new()));
    crew.at(0.0);
    // Nobody has selected one yet: it is the nearest, whichever that is.
    crew.at(5.0);
    assert_eq!(crew.selected(), "K02");
    crew.nearest.hold();
    crew.at(20.0);
    assert_eq!(crew.selected(), "K02");
    assert!(crew.seen().iter().any(|ident| ident == "K02"));
}

/// It stays in the list until another is selected, also when 25 others are nearer.
///
/// [2: WPT-042]
#[test]
fn the_selected_one_leaves_the_list_only_when_another_is_selected() {
    let mut crew = Crew::new(AIRPORTS, around(many(60), Vec::new()));
    crew.at(0.0);
    crew.nearest.hold();
    // Also when it is out of reach.
    for far in [100.0, 210.0, 100.0] {
        crew.at(far);
        assert_eq!(crew.selected(), "K01");
        let list = crew.list();
        assert_eq!((list.all, list.selected), (MOST, MOST - 1));
    }
    assert!(crew.nearest.turn(-1));
    crew.at(100.0);
    let list = crew.list();
    assert_eq!((list.all, list.selected), (MOST, MOST - 2));
    assert!(crew.nearest.turn(1));
    crew.at(100.0);
    assert_ne!(crew.selected(), "K01");
}

/// The order goes by where the aircraft is at every step, and the database is asked after a mile.
#[test]
fn it_is_in_order_at_every_step_and_asks_only_after_some_way() {
    let fields = vec![field("SOUTH", -5.0, 5_000.0), field("NORTH", 5.8, 5_000.0)];
    let mut crew = Crew::new(AIRPORTS, around(fields, Vec::new()));
    assert_eq!(crew.at(0.0), ["SOUTH", "NORTH"]);
    assert_eq!(crew.at(0.5), ["NORTH", "SOUTH"]);
    assert_eq!(crew.database.asked.get(), 1);
    assert_eq!(crew.at(0.9), ["NORTH", "SOUTH"]);
    assert_eq!(crew.database.asked.get(), 1);
    crew.at(1.1);
    assert_eq!(crew.database.asked.get(), 2);
    // One that is too far away now goes at once.
    crew.database.fields = vec![field("EDGE", 202.0, 5_000.0)];
    assert_eq!(crew.at(2.2), ["EDGE"]);
    let mut just = there(1.5);
    assert_eq!(crew.nobody(just), Nobody::NoneNear);
    assert_eq!(crew.database.asked.get(), 3);
    just.at = None;
    assert_eq!(crew.nobody(just), Nobody::NoPosition);
}

/// An empty list never says that there is nothing when the database did not say so.
///
/// [2: WPT-108]
#[test]
fn why_a_list_is_empty_is_said() {
    for (mood, why) in [
        (Mood::Tells, Nobody::NoneNear),
        (Mood::IsPartial, Nobody::NoneListed),
        (Mood::LeavesOut, Nobody::Unreadable),
        (Mood::Fails(NavDbError::Unreadable), Nobody::Unreadable),
        (Mood::Fails(NavDbError::Missing), Nobody::Unreadable),
    ] {
        for wanted in [AIRPORTS, Wanted::Points(PointKind::Vor)] {
            let mut crew = Crew::new(wanted, around(Vec::new(), Vec::new()));
            if mood == Mood::LeavesOut {
                crew.database.fields = many(1);
                crew.database.points = vec![point("ONE", PointKind::Vor, 1.0)];
            }
            crew.database.mood.set(mood);
            assert_eq!(crew.nobody(there(0.0)), why);
            assert!(crew.nearest.chosen().is_none());
            assert!(!crew.nearest.turn(1));
        }
    }
}

/// What it gave before it failed is not the list, and a list without one says so.
#[test]
fn a_database_that_fails_meanwhile_has_told_nothing() {
    let stations = vec![point("ONE", PointKind::Vor, 1.0)];
    let mut crew = Crew::new(Wanted::Points(PointKind::Vor), around(vec![], stations));
    assert_eq!(crew.at(0.0), ["ONE"]);
    crew.database.mood.set(Mood::Fails(NavDbError::Unreadable));
    assert_eq!(crew.nobody(there(1.0)), Nobody::Unreadable);
    let mut crew = Crew::new(AIRPORTS, around(many(3), Vec::new()));
    crew.database.mood.set(Mood::Fails(NavDbError::Unreadable));
    assert_eq!(crew.nobody(there(0.0)), Nobody::Unreadable);
    crew.database.mood.set(Mood::LeavesOut);
    assert_eq!(crew.at(2.0), ["K02", "K03"]);
    assert!(crew.list().may_lack);
}

/// It is asked again after a second, also by an aircraft that stands.
///
/// [2: WPT-108]
#[test]
fn a_database_that_can_be_read_again_tells_the_list() {
    let mut crew = Crew::new(AIRPORTS, around(many(3), Vec::new()));
    crew.at(0.0);
    crew.database.mood.set(Mood::Fails(NavDbError::Unreadable));
    assert_eq!(crew.nobody(there(1.0)), Nobody::Unreadable);
    crew.database.mood.set(Mood::Tells);
    crew.now = Time::START.after(Duration::from_millis(999));
    assert_eq!(crew.nobody(there(1.0)), Nobody::Unreadable);
    crew.now = Time::START.after(Duration::from_secs(1));
    assert_eq!(crew.at(1.0), ["K01", "K02", "K03"]);
    assert!(!crew.list().may_lack);
}
