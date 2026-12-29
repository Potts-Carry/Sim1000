// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The crew gives altitudes with the knobs on the page of the active plan.

use avionics_base::navdata::NavPoint;
use avionics_plan::{EndRunway, PlanEnd};

use super::counts::{AT, NO_ROLE, procedure};
use super::*;
use crate::altitude_entry::CountedFrom::{Field, Sea};
use crate::altitude_entry::{AltitudeEntry, CrossingAltitude::Level};
use crate::leg_name::LegEnd;
use crate::plan_list::CursorOn;
use crate::plan_work::{PlanQuestion, PlanWindow};
use crate::vertical_navigation::PointAltitude;

use Act::{Clear, Enter, LargeFms, SmallFms};

impl Flight {
    /// With the cursor on the first point of the plan behind the active one.
    fn at_the_list(mut self) -> Self {
        self.right_hand(&[Act::FlightPlan]);
        self.right_hand(&[Act::PushFms]);
        self
    }

    fn right_hand(&mut self, acts: &[Act]) {
        self.work_on(Display::MultiFunction, acts);
    }

    /// The leg at whose line the cursor stands, and on what of it.
    pub(super) fn cursor(&self) -> (String, CursorOn) {
        let list = self.right().plan.unwrap();
        let cursor = list.cursor.unwrap();
        let line = list.lines.into_iter().flatten().nth(cursor.line).unwrap();
        let name = match line {
            Line::Point(point) => match point.name.end {
                LegEnd::Point(ident) => String::from(ident.as_str()),
                end => panic!("{end:?}"),
            },
            line => std::format!("{line:?}"),
        };
        (name, cursor.on)
    }

    /// Turns the large ring until the altitude of this leg is highlighted.
    fn go_to_altitude(&mut self, ident: &str) {
        let wanted = (String::from(ident), CursorOn::Altitude(None));
        let is_there = (0..20).any(|_| {
            self.right_hand(&[LargeFms(1)]);
            self.cursor() == wanted
        });
        assert!(is_there, "{ident}");
    }

    fn entry(&self) -> AltitudeEntry {
        match self.cursor().1 {
            CursorOn::Altitude(Some(entry)) => entry,
            on => panic!("{on:?}"),
        }
    }

    fn crew_altitude(&self, ident: &str) -> CrewAltitude {
        let place = self.place(ident);
        self.deck.navigation().plan().legs()[place].crew_altitude()
    }
}

/// The large ring goes to the name and then to the altitude of each point where one can be entered. On the flight
/// display there are only the names.
///
/// [2: VNV-006 normal]
/// [2: VNV-101 normal]
#[test]
fn the_large_ring_stops_at_the_altitudes_that_are_open() {
    let mut flight = down().at_the_list();
    let on = |name: &str, on| (String::from(name), on);
    let (name, altitude) = (CursorOn::Name, CursorOn::Altitude(None));
    assert_eq!(flight.cursor(), on("ONE", name));
    for (clicks, wanted) in [
        (1, on("ONE", altitude)),
        (1, on("TWO", name)),
        (1, on("TWO", altitude)),
        (-2, on("ONE", altitude)),
        (-1, on("ONE", name)),
        // What the aircraft has left behind has none.
        (-1, on("AAAA", name)),
    ] {
        flight.right_hand(&[LargeFms(clicks)]);
        assert_eq!(flight.cursor(), wanted);
    }
    // Behind the final fix nothing can be entered.
    let roles = [FixRole::Final, FixRole::Enroute];
    let mut flight = procedure(ProcedureKind::Approach, [None, AT], roles).at_the_list();
    flight.go_to_altitude("FIRST");
    flight.right_hand(&[LargeFms(1)]);
    assert_eq!(flight.cursor(), on("LAST", name));
    flight.right_hand(&[LargeFms(1)]);
    assert_ne!(flight.cursor(), on("LAST", altitude));
}

/// The first click shows five noughts, the next ones count: 02177-03b#s5-5-entering-or-modifying-a-baro-qfe-altitude-constraint.
///
/// [2: VNV-006 normal]
/// [2: VNV-101 normal]
/// [2: VNV-102 normal]
#[test]
fn an_altitude_is_entered_beside_its_point() {
    let mut flight = Flight::new(&[&two_points]);
    flight.activate(1);
    let mut flight = flight.at_the_list();
    flight.go_to_altitude("ONE");
    flight.right_hand(&[SmallFms(1)]);
    assert_eq!(flight.entry(), AltitudeEntry::of(None));
    flight.right_hand(&[LargeFms(1), SmallFms(3)]);
    assert_eq!(flight.crew_altitude("ONE"), CrewAltitude::Published);
    flight.right_hand(&[Enter]);
    assert_eq!(flight.crew_altitude("ONE"), at(3_000.0));
    // The cursor stays there, and the way leads down to it.
    assert_eq!(
        flight.cursor(),
        (String::from("ONE"), CursorOn::Altitude(None))
    );
    let _soon = flight.told_at(TOP_NM + 1.0, 5_000.0);
    assert_eq!(
        flight.told_at(TOP_NM - 1.0, 4_735.0).path.unwrap().target,
        Feet(3_000.0)
    );
    // It is modified from what is there. Two clicks of the small ring at once open it and count one.
    flight.right_hand(&[SmallFms(2)]);
    assert_eq!(flight.entry().enter(None), Ok(Feet(13_000.0)));
    // Taken back it is as before.
    for back in [Clear, Act::PushFms] {
        flight.right_hand(&[back]);
        assert_eq!(flight.crew_altitude("ONE"), at(3_000.0));
        assert_eq!(flight.window(Display::MultiFunction), None);
        if back == Clear {
            assert_eq!(flight.cursor().1, CursorOn::Altitude(None));
            flight.right_hand(&[SmallFms(1)]);
        }
    }
    assert_eq!(flight.right().plan.unwrap().cursor, None);
}

/// What a departure has published does not count by itself. Confirmed it does.
///
/// [2: VNV-003 normal]
/// [2: VNV-006 normal]
/// [2: VNV-102 normal]
#[test]
fn a_published_altitude_is_taken_as_it_is() {
    let mut flight = procedure(ProcedureKind::Departure, [AT, None], NO_ROLE).at_the_list();
    let first = flight.place("FIRST");
    flight.go_to_altitude("FIRST");
    assert_eq!(
        flight.altitudes()[first],
        PointAltitude::Published(AltitudeLimit::At(5_000.0))
    );
    flight.right_hand(&[SmallFms(1), Enter]);
    let counts = PointAltitude::Counts {
        altitude: Feet(5_000.0),
        is_own: false,
        is_barred: false,
    };
    assert_eq!(flight.altitudes()[first], counts);
}

/// [2: VNV-011 normal]
/// [2: VNV-027 normal]
/// [2: VNV-028 normal]
#[test]
fn an_altitude_is_taken_away_or_is_as_published_again() {
    let remove = |published_ft, is_yes| {
        Some(PlanWindow::Question {
            what: PlanQuestion::RemoveAltitude { published_ft },
            is_yes,
        })
    };
    let published = Some(5_000.0);
    for (crew, published_ft, clicks, becomes) in [
        // Without another published one it is taken away or stays.
        (CrewAltitude::Published, None, 0, CrewAltitude::Off),
        (CrewAltitude::Published, None, 1, CrewAltitude::Published),
        (at(5_000.0), None, 0, CrewAltitude::Off),
        (at(6_000.0), published, 0, CrewAltitude::Off),
        (at(6_000.0), published, 1, CrewAltitude::Published),
        (
            CrewAltitude::Level(50),
            published,
            1,
            CrewAltitude::Published,
        ),
    ] {
        let mut flight = procedure(ProcedureKind::Arrival, [AT, None], NO_ROLE).at_the_list();
        flight.set_altitude(flight.place("FIRST"), crew);
        flight.go_to_altitude("FIRST");
        flight.right_hand(&[Clear]);
        assert_eq!(
            flight.window(Display::MultiFunction),
            remove(published_ft, true),
            "{crew:?}"
        );
        flight.right_hand(&[SmallFms(clicks)]);
        assert_eq!(
            flight.window(Display::MultiFunction),
            remove(published_ft, clicks == 0)
        );
        flight.right_hand(&[Clear]);
        assert_eq!(flight.crew_altitude("FIRST"), crew);
        flight.right_hand(&[Clear, SmallFms(clicks), Enter]);
        assert_eq!(flight.window(Display::MultiFunction), None);
        assert_eq!(flight.crew_altitude("FIRST"), becomes);
    }
}

/// Where no altitude counts there is nothing to take away, and the point stays too.
///
/// [2: VNV-027 invalid]
#[test]
fn without_an_altitude_there_is_nothing_to_take_away() {
    for altitude in [CrewAltitude::Published, CrewAltitude::Off] {
        let mut flight = down();
        flight.set_altitude(1, altitude);
        let mut flight = flight.at_the_list();
        flight.go_to_altitude("ONE");
        flight.right_hand(&[Clear]);
        assert_eq!(flight.window(Display::MultiFunction), None);
        flight.right_hand(&[Enter]);
        assert_eq!(flight.crew_altitude("ONE"), altitude);
        assert_eq!(flight.place("TWO"), 2);
    }
}

/// The aircraft passes the point while its altitude is entered. What the crew confirms then is not meant for the next
/// point.
///
/// [2: VNV-006 failure]
/// [2: VNV-103 failure]
#[test]
fn an_entry_goes_when_the_point_is_passed() {
    for hand in [Enter, SmallFms(1), LargeFms(1), Clear] {
        let mut flight = down().at_the_list();
        flight.go_to_altitude("ONE");
        flight.right_hand(&[SmallFms(3)]);
        flight.activate(2);
        flight.right_hand(&[hand]);
        assert_eq!(flight.crew_altitude("ONE"), at(3_000.0), "{hand:?}");
        assert_eq!(flight.crew_altitude("TWO"), CrewAltitude::Published);
        let cursor = flight.right().plan.unwrap().cursor;
        assert!(!cursor.is_some_and(|cursor| cursor.on != CursorOn::Name));
    }
}

/// An airport whose field lies so high, at the end of the plan.
fn to_a_field(elevation_ft: Option<f64>, runway: Option<EndRunway>) -> Flight {
    let mut flight = Flight::new(&[&two_points, &|plan, numbers| {
        let airport = airport("BBBB", 4.0).unwrap().airport;
        let end = PlanEnd {
            runway,
            ..PlanEnd::at(NavPoint {
                elevation_ft,
                ..airport
            })
        };
        plan.set_destination(Some(end), numbers)
    }]);
    flight.activate(1);
    flight.at_the_list()
}

/// [2: VNV-013 normal]
/// [2: VNV-026 normal]
#[test]
fn at_an_airport_the_crew_says_from_where_the_feet_count() {
    for (clicks, from, becomes) in [(0, Sea, 1_000.0), (1, Field, 1_607.0)] {
        let mut flight = to_a_field(Some(607.4), None);
        flight.go_to_altitude("BBBB");
        flight.right_hand(&[SmallFms(1), LargeFms(1), SmallFms(1), Enter]);
        assert_eq!(flight.entry(), AltitudeEntry::From(1_000, Sea));
        assert_eq!(flight.crew_altitude("BBBB"), CrewAltitude::Published);
        flight.right_hand(&[SmallFms(clicks)]);
        assert_eq!(flight.entry(), AltitudeEntry::From(1_000, from));
        flight.right_hand(&[Enter]);
        assert_eq!(flight.crew_altitude("BBBB"), at(becomes));
    }
}

/// [2: VNV-026 limit]
#[test]
fn elsewhere_they_count_from_the_sea() {
    let runway = EndRunway {
        ident: Ident::new("RW36").unwrap(),
        threshold: LatLon::new(4.0, 0.0),
        course_deg: 0.0,
        elevation_ft: 607.0,
    };
    for (elevation_ft, runway, ident) in [
        (Some(607.0), Some(runway), "RW36"),
        (None, None, "BBBB"),
        (Some(607.0), None, "TWO"),
    ] {
        let mut flight = to_a_field(elevation_ft, runway);
        flight.go_to_altitude(ident);
        flight.right_hand(&[SmallFms(1), LargeFms(1), SmallFms(1), Enter]);
        assert_eq!(flight.crew_altitude(ident), at(1_000.0));
    }
}

/// So the aircraft comes to the same place in the air whatever the altimeter is set to, and the altitude stands there
/// as it was entered.
///
/// [2: VNV-013 normal]
/// [2: VNV-025 normal]
/// [2: VNV-102 normal]
#[test]
fn a_flight_level_is_one_by_the_standard_pressure() {
    let mut flight = Flight::new(&[&two_points]);
    flight.activate(1);
    let mut flight = flight.at_the_list();
    flight.go_to_altitude("ONE");
    // Backwards past nought, and then 030.
    flight.right_hand(&[SmallFms(-2), LargeFms(2), SmallFms(3), Enter]);
    assert_eq!(flight.crew_altitude("ONE"), CrewAltitude::Level(30));
    let place = flight.place("ONE");
    let counts = PointAltitude::Counts {
        altitude: Level(30),
        is_own: true,
        is_barred: false,
    };
    assert_eq!(flight.altitudes()[place], counts);
    let deviation = |flight: &mut Flight| {
        let _soon = flight.told_at(TOP_NM + 1.0, 5_000.0);
        let path = flight.told_at(TOP_NM - 1.0, 5_000.0).path.unwrap();
        assert_eq!(path.target, Level(30));
        flight.figures().above_ft.unwrap()
    };
    let standard = deviation(&mut flight);
    assert!((standard - 265.3).abs() < 1.0, "{standard}");
    for clicks in [-50, 100] {
        flight.work(&[Act::AltimeterSetting(clicks)]);
        let set = deviation(&mut flight);
        assert!((set - standard).abs() < 5.0, "{set}");
    }
    // In feet above the sea it is another place.
    flight.set_altitude(place, at(3_000.0));
    let _lower = flight.told_at(TOP_NM - 1.0, 5_000.0);
    let feet = flight.figures().above_ft.unwrap();
    assert!((feet - standard).abs() > 400.0, "{feet}");
}
