// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use core::cell::Cell;
use std::format;
use std::string::String;
use std::vec::Vec;

use avionics_base::earth::Area;
use avionics_base::navdata::{AirportFrequency, Beside, Count, EmptyNavDb, FrequencyUse};
use avionics_base::readings::{Bearing, Knots, Range, Reading};

use super::*;

mod told;

/// An airspace of the tests, with its outline and those of its holes.
#[derive(Clone)]
pub(crate) struct Space {
    pub(crate) name: String,
    pub(crate) ident: Option<&'static str>,
    pub(crate) class: AirspaceClass,
    pub(crate) floor: Limit,
    pub(crate) ceiling: Limit,
    pub(crate) rings: Vec<Vec<LatLon>>,
    pub(crate) agency: Option<&'static str>,
    pub(crate) sent: Vec<(&'static str, u32)>,
}

/// From the ground up.
const SURFACE: Limit = Limit {
    published: PublishedLimit::Surface,
    above_sea_ft: None,
};
const ENDLESS: Limit = Limit {
    published: PublishedLimit::Unlimited,
    above_sea_ft: None,
};

/// The corners of a strip twenty miles wide between two places on the meridian of the aircraft.
fn strip([from_nm, to_nm]: [f64; 2]) -> Vec<LatLon> {
    let corners = [
        (from_nm, -10.0),
        (from_nm, 10.0),
        (to_nm, 10.0),
        (to_nm, -10.0),
    ];
    let places = corners.map(|(north, east)| place(north).moved(90.0, east));
    places.into()
}

fn place(north_nm: f64) -> LatLon {
    LatLon::default().moved(0.0, north_nm)
}

/// A class D from the ground up that lies so far to the north, from here to there.
pub(crate) fn space(name: &str, north_nm: [f64; 2]) -> Space {
    Space {
        name: name.into(),
        ident: None,
        class: AirspaceClass::D,
        floor: SURFACE,
        ceiling: ENDLESS,
        rings: Vec::from([strip(north_nm)]),
        agency: None,
        sent: Vec::new(),
    }
}

/// A database that has these.
pub(crate) struct Sky {
    pub(crate) all: Vec<Space>,
    /// How high the ground is.
    pub(crate) ground_ft: Result<Option<f64>, NavDbError>,
    /// What it says in the end of a search.
    pub(crate) ends: Result<(), NavDbError>,
    /// It has left so many out.
    pub(crate) left_out: usize,
    pub(crate) is_covered: bool,
    /// It fails when it is asked what is ahead.
    pub(crate) is_blind: bool,
    pub(crate) asked: Cell<usize>,
}

impl Sky {
    pub(crate) fn of(all: impl IntoIterator<Item = Space>) -> Self {
        Self {
            all: all.into_iter().collect(),
            ground_ft: Err(NavDbError::Missing),
            ends: Ok(()),
            left_out: 0,
            is_covered: true,
            is_blind: false,
            asked: Cell::new(0),
        }
    }

    fn space(&self, id: AirspaceId) -> Result<&Space, NavDbError> {
        let place = usize::try_from(id.number).unwrap();
        self.all.get(place).ok_or(NavDbError::OtherEdition)
    }
}

/// Lends the outlines of the airspace.
fn about<T>(space: &Space, answer: impl FnOnce(Area<'_>) -> T) -> T {
    let rings: Vec<_> = space.rings.iter().map(Vec::as_slice).collect();
    answer(Area(&rings))
}

impl NavDb for Sky {
    fn airspaces(
        &self,
        near: LatLon,
        radius_nm: f64,
        most: usize,
        each: &mut dyn FnMut(&Airspace<'_>) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.asked.set(self.asked.get().wrapping_add(1));
        let lie = self.all.iter().zip(0..).map(|(space, number)| {
            let beside = about(space, |area| Beside {
                is_inside: area.holds(near),
                edge_nm: area.edge_nm(near).unwrap(),
            });
            (space, number, beside)
        });
        let mut found: Vec<_> = lie
            .filter(|(.., beside)| beside.is_inside || beside.edge_nm <= radius_nm)
            .collect();
        found.sort_by(|(.., one), (.., other)| {
            let by_place = other.is_inside.cmp(&one.is_inside);
            by_place.then(one.edge_nm.total_cmp(&other.edge_nm))
        });
        let mut count = Count::of(most);
        if !self.is_covered {
            count.uncovered();
        }
        for _ in 0..self.left_out {
            count.leave_out();
        }
        for (space, number, beside) in found {
            let airspace = Airspace {
                id: AirspaceId { edition: 1, number },
                name: &space.name,
                ident: space.ident,
                class: space.class,
                floor: space.floor,
                ceiling: space.ceiling,
                beside,
                agency: space.agency,
                hours: None,
            };
            if count.give(|| each(&airspace)).is_break() {
                break;
            }
        }
        self.ends.map(|()| count.found())
    }

    fn airspace_ahead_nm(
        &self,
        id: AirspaceId,
        from: LatLon,
        course_deg: f64,
        most_nm: f64,
    ) -> Result<Option<f64>, NavDbError> {
        if self.is_blind {
            return Err(NavDbError::Unreadable);
        }
        Ok(about(self.space(id)?, |area| {
            area.edge_ahead_nm(from, course_deg, most_nm)
        }))
    }

    fn airspace_frequencies(
        &self,
        id: AirspaceId,
        most: usize,
        each: &mut dyn FnMut(&AirportFrequency<'_>) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        let mut count = Count::of(most);
        for (service, khz) in &self.space(id)?.sent {
            let frequency = AirportFrequency {
                service,
                khz: *khz,
                usable: FrequencyUse::TalkAndListen,
                part_time: false,
                notes: &[],
            };
            if count.give(|| each(&frequency)).is_break() {
                break;
            }
        }
        self.ends.map(|()| count.found())
    }

    fn terrain_ft(&self, _at: LatLon) -> Result<Option<f64>, NavDbError> {
        self.ground_ft
    }
}

/// The aircraft, which flies to the north with 120 knots: two miles in a minute, and twenty until what is there is
/// ahead no longer.
struct Crew {
    airspaces: Airspaces,
    sky: Sky,
    alerts: AirspaceAlerts,
    heights: Heights,
    ground: Whereabouts,
    now: Time,
}

fn measured(speed_kt: f64) -> Whereabouts {
    let turn = Range::new(0.0, 360.0).unwrap();
    let speeds = Range::new(0.0, 900.0).unwrap();
    Whereabouts {
        at: Some(LatLon::default()),
        track: Reading::<Bearing>::measured(0.0, turn),
        ground_speed: Reading::<Knots>::measured(speed_kt, speeds),
        ..Whereabouts::default()
    }
}

impl Crew {
    /// Over the equator, with messages for every kind.
    fn among(all: impl IntoIterator<Item = Space>) -> Self {
        let mut alerts = AirspaceAlerts::default();
        for kind in AirspaceKind::ALL {
            alerts.switch(kind, true);
        }
        Self {
            airspaces: Airspaces::default(),
            sky: Sky::of(all),
            alerts,
            heights: Heights {
                above_sea: Some(3_000.0),
                pressure: Some(3_000.0),
            },
            ground: measured(120.0),
            now: Time::START,
        }
    }

    fn asks(&mut self, database: Option<&dyn NavDb>) {
        self.now = self.now.after(AGAIN);
        let by = (database.unwrap_or(&self.sky), self.now);
        let ground = Placed::Measured(self.ground);
        self.airspaces.follow(ground, self.heights, self.alerts, by);
    }

    /// A second later, so far to the north.
    fn at(&mut self, north_nm: f64) -> Vec<String> {
        self.ground.at = Some(place(north_nm));
        self.asks(None);
        self.listed()
    }

    /// Those of which it is told, with how they lie.
    fn listed(&self) -> Vec<String> {
        let all = self.airspaces.all();
        all.map(|one| format!("{} {:?}", &*one.name, one.proximity))
            .collect()
    }

    /// After how many seconds it enters each of them.
    fn enters(&self) -> Vec<Option<u64>> {
        let all = self.airspaces.all();
        all.map(|one| one.entry.map(|entry| entry.as_secs()))
            .collect()
    }

    fn news(&self) -> [Vec<Proximity>; 2] {
        let news = self.airspaces.news();
        let of = |is: fn(&AirspaceNews, Proximity) -> bool| {
            let mut all = Vec::from(Proximity::ALL);
            all.retain(|proximity| is(&news, *proximity));
            all
        };
        [of(AirspaceNews::holds), of(AirspaceNews::comes)]
    }
}

/// [2: ASP-005] [2: ASP-006] [2: ASP-007] [2: ASP-008] [2: ASP-028]
#[test]
fn an_airspace_is_around_the_aircraft_or_ahead_of_it_or_close_by() {
    // An arm off the track brings FAR closer to the aircraft than SOON without shortening its entry time.
    let mut far = space("FAR", [15.0, 18.0]);
    far.rings = Vec::from([Vec::from(
        [
            (15.0, -10.0),
            (15.0, 3.0),
            (3.0, 3.0),
            (3.0, 10.0),
            (18.0, 10.0),
            (18.0, -10.0),
        ]
        .map(|(north, east)| place(north).moved(90.0, east)),
    )]);
    let mut crew = Crew::among([
        space("BEHIND", [-9.0, -2.5]),
        space("BESIDE", [-9.0, -1.0]),
        far,
        space("SOON", [6.0, 7.0]),
        space("CLOSE", [1.0, 3.0]),
        space("HERE", [-4.0, 4.0]),
        space("BEYOND", [20.5, 30.0]),
    ]);
    let all = [
        "HERE Inside",
        "CLOSE AheadNear",
        "SOON Ahead",
        "FAR Ahead",
        "BESIDE Near",
    ];
    assert_eq!(crew.at(0.0), all);
    let times = [None, Some(30), Some(180), Some(450), None];
    assert_eq!(crew.enters(), times);
    assert_eq!(crew.airspaces.nobody(), Nobody::NoneNear);
    assert!(!crew.airspaces.may_lack());
}

/// What is entered in ten minutes is ahead, and what is two miles away is close by.
///
/// [2: ASP-006 limit] [2: ASP-008 limit]
#[test]
fn an_airspace_is_told_from_ten_minutes_and_from_two_miles_on() {
    let mut crew = Crew::among([space("AHEAD", [20.0, 25.0])]);
    assert_eq!(crew.at(-0.01), Vec::<String>::new());
    assert_eq!(crew.at(0.01), ["AHEAD Ahead"]);
    assert_eq!(crew.at(17.99), ["AHEAD Ahead"]);
    assert_eq!(crew.at(18.01), ["AHEAD AheadNear"]);
    assert_eq!(crew.at(20.01), ["AHEAD Inside"]);
    assert_eq!(crew.at(25.01), ["AHEAD Near"]);
    assert_eq!(crew.at(26.99), ["AHEAD Near"]);
    assert_eq!(crew.at(27.01), Vec::<String>::new());
    // One that is faster is there as soon from farther away.
    crew.ground = measured(240.0);
    assert_eq!(crew.at(-19.0), ["AHEAD Ahead"]);
    assert_eq!(crew.enters(), [Some(585)]);
}

/// Without a track and without a speed nothing is ahead, and what is close by still is.
#[test]
fn an_aircraft_that_goes_nowhere_has_nothing_ahead() {
    let mut crew = Crew::among([space("CLOSE", [1.0, 3.0]), space("AHEAD", [5.0, 6.0])]);
    crew.ground = measured(0.0);
    assert_eq!(crew.at(0.0), ["CLOSE Near"]);
    crew.ground = measured(120.0);
    crew.ground.track = Reading::no_data();
    assert_eq!(crew.at(0.0), ["CLOSE Near"]);
}

/// [2: ASP-028]
#[test]
fn an_aircraft_in_a_hole_is_not_in_the_airspace() {
    let mut ring = space("RING", [-9.0, 9.0]);
    ring.rings.push(strip([-3.0, 3.0]));
    // The hole is not as wide as the rest.
    for corner in &mut ring.rings[1] {
        corner.lon_deg /= 2.0;
    }
    let mut crew = Crew::among([ring]);
    assert_eq!(crew.at(-3.5), ["RING Inside"]);
    assert_eq!(crew.at(0.0), ["RING Ahead"]);
    assert_eq!(crew.enters(), [Some(90)]);
    assert_eq!(crew.at(2.0), ["RING AheadNear"]);
    assert_eq!(crew.at(3.5), ["RING Inside"]);
}

/// Class E is nearly everywhere.
///
/// [2: ASP-025]
#[test]
fn each_class_belongs_to_a_switch_but_for_one() {
    use AirspaceClass as Class;
    let kinds = [
        (Class::B, Some(AirspaceKind::ClassB)),
        (Class::EuroAirway, Some(AirspaceKind::ClassB)),
        (Class::C, Some(AirspaceKind::ClassC)),
        (Class::A, Some(AirspaceKind::ClassD)),
        (Class::D, Some(AirspaceKind::ClassD)),
        (Class::RadarService, Some(AirspaceKind::ClassD)),
        (Class::TrafficZone, Some(AirspaceKind::ClassD)),
        (Class::MilitaryZone, Some(AirspaceKind::ClassD)),
        (Class::Restricted, Some(AirspaceKind::Restricted)),
        (Class::Prohibited, Some(AirspaceKind::Restricted)),
        (Class::Military, Some(AirspaceKind::Military)),
        (Class::Warning, Some(AirspaceKind::Other)),
        (Class::Alert, Some(AirspaceKind::Other)),
        (Class::ModeCVeil, Some(AirspaceKind::Other)),
        (Class::Radar, Some(AirspaceKind::Other)),
        (Class::Identification, Some(AirspaceKind::Other)),
        (Class::Other, Some(AirspaceKind::Other)),
        (Class::E, None),
    ];
    for (class, kind) in kinds {
        let mut its = space("ITS", [-1.0, 1.0]);
        its.class = class;
        let mut crew = Crew::among([its]);
        crew.at(0.0);
        assert_eq!(crew.airspaces.all().count(), usize::from(kind.is_some()));
        // It is on the list with every switch off, and with its own there is a message.
        crew.alerts = AirspaceAlerts::default();
        crew.at(0.0);
        assert_eq!(crew.airspaces.all().count(), usize::from(kind.is_some()));
        assert_eq!(crew.news(), [Vec::new(), Vec::new()], "{class:?}");
        for on in AirspaceKind::ALL {
            crew.alerts = AirspaceAlerts::default();
            crew.alerts.switch(on, true);
            crew.at(0.0);
            let [holds, _] = crew.news();
            assert_eq!(!holds.is_empty(), kind == Some(on), "{class:?} with {on:?}");
        }
    }
}
