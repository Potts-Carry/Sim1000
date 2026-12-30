// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A direct course with an altitude, which is reached at the waypoint or so far before it.

use std::boxed::Box;

use super::super::direct_to::{BOTH, Crew};
use super::counts::{NO_ROLE, procedure};
use super::page::near;
use super::*;
use crate::altitude_entry::{AltitudeEntry, CountedFrom};
use crate::direct_to::{Crossing, CrossingEntry, Cursor};
use crate::vertical_navigation::Until;
use crate::waypoint::tests::few;

mod by_name;
mod flown;
mod plan;

use Act::{Clear, ClearReleased, DirectTo, Enter, LargeFms, Menu, SmallFms};

/// From the identifier past the facility and the city.
const TO_ALTITUDE: Act = LargeFms(3);
/// The same once a waypoint is entered and accepted: from the button past the course and the distance.
const BACK_TO_ALTITUDE: [Act; 2] = [Enter, LargeFms(-3)];
/// Three thousand feet, from an entry of noughts: the first click opens it.
const THREE_THOUSAND: [Act; 3] = [SmallFms(1), LargeFms(1), SmallFms(3)];
/// Five miles, in the same way.
const FIVE_MILES: [Act; 3] = [SmallFms(1), LargeFms(2), SmallFms(5)];

impl Crew {
    /// Twenty miles before ONE, which is the active waypoint, at 5,000 feet. The other display has the page with the
    /// plan.
    fn far(on: Display) -> Self {
        Self::high(on, down())
    }

    fn high(on: Display, mut flight: Flight) -> Self {
        let _far = flight.told_at(20.0, 5_000.0);
        let mut crew = Self::with(on, &[]);
        flight.deck.set_variation(Variation(|_| Some(0.0)));
        flight.says.east_deg = Some(0.0);
        crew.flight = flight.on_the_page();
        crew
    }

    fn crossing(&self) -> Crossing {
        self.window().unwrap().crossing
    }

    /// The altitude in the window, and the miles before the waypoint.
    fn told(&self) -> (Option<CrossingAltitude>, u16) {
        let crossing = self.crossing();
        assert_eq!(crossing.entry, None);
        (crossing.altitude, crossing.before_nm)
    }

    fn cursor(&self) -> Cursor {
        self.window().unwrap().cursor
    }

    /// What the plan has at the end of the leg at this place.
    fn planned(&self, place: usize) -> CrewAltitude {
        self.flight.deck.navigation().plan().legs()[place].crew_altitude()
    }

    /// Takes the end of the leg at this place of the plan out of the list in the window.
    fn choose_place(&mut self, place: usize) {
        let line = i8::try_from(place.saturating_add(1)).unwrap();
        self.work(&[DirectTo, SmallFms(-1), LargeFms(line), Enter]);
    }

    /// What the direct course has that is flown: its altitude, and how far before the waypoint.
    fn direct(&self) -> (CrewAltitude, f64) {
        let active = self.flight.deck.navigation().active().unwrap();
        let direct = active.direct().unwrap();
        (active.leg().crew_altitude(), direct.before_nm)
    }

    /// The highlighted option of the menu.
    fn option(&self) -> Option<&'static str> {
        self.window().unwrap().menu.unwrap().chosen()
    }

    /// The altitude that is led down to.
    fn target(&mut self) -> Option<CrossingAltitude> {
        self.flight.figures().target.map(|(_, altitude)| altitude)
    }
}

/// From 5,000 feet it is 7.54 miles down to 3,000 on the usual path. With the altitude five miles before the waypoint
/// the descent begins two and a half minutes sooner.
///
/// [2: FPL-133] [2: VNV-090]
#[test]
fn a_direct_course_leads_down_to_an_altitude_before_its_waypoint() {
    for on in BOTH {
        for (before, minutes) in [(&[][..], 0.0), (&FIVE_MILES, 2.5)] {
            let mut crew = Crew::far(on);
            crew.flight.set_altitude(1, CrewAltitude::Off);
            crew.work(&[DirectTo]);
            assert_eq!(crew.told(), (None, 0));
            crew.work(&[TO_ALTITUDE]);
            assert_eq!(crew.cursor(), Cursor::Altitude);
            crew.work(&THREE_THOUSAND);
            let entry = crew.crossing().entry;
            assert!(matches!(entry, Some(CrossingEntry::Altitude(_))));
            crew.work(&[Enter]);
            assert_eq!(crew.cursor(), Cursor::Before);
            crew.work(before);
            crew.work(&[Enter]);
            assert_eq!(crew.cursor(), Cursor::Activate);
            assert_eq!(crew.told().0, Some(Feet(3_000.0)));
            crew.work(&[Enter]);
            assert_eq!(crew.window(), None);
            assert_eq!(crew.planned(1), at(3_000.0));
            let figures = crew.flight.figures();
            assert_eq!(figures.target.unwrap().1, Feet(3_000.0));
            let Until::Top(Some(time)) = figures.until else {
                panic!("{figures:?}");
            };
            let top_s = (20.0 - TOP_NM) * 30.0 - minutes * 60.0;
            near(Some(time.as_secs_f64()), top_s, 1.0);
        }
    }
}

/// The second waypoint of the plan is flown to, and those before it are left out.
///
/// [2: VNV-091]
#[test]
fn the_altitudes_before_the_waypoint_go_and_those_behind_it_stay() {
    for on in BOTH {
        let limits = [6_000.0, 4_000.0].map(|ft| Some(AltitudeLimit::At(ft)));
        let mut flight = procedure(ProcedureKind::Arrival, limits, NO_ROLE);
        let [first, last] = ["FIRST", "LAST"].map(|ident| flight.place(ident));
        flight.set_altitude(last, at(4_500.0));
        flight.set_altitude(last + 1, at(1_000.0));
        let mut crew = Crew::high(on, flight);
        crew.work_on(Display::MultiFunction, &[Act::FlightPlan]);
        crew.work(&[Act::FlightPlan]);
        if on == Display::MultiFunction {
            crew.work(&[Act::PushFms, LargeFms(1)]);
        }
        crew.work(&[LargeFms(1), DirectTo]);
        assert_eq!(crew.told(), (Some(Feet(4_500.0)), 0));
        // Nothing has changed before it is confirmed.
        crew.work(&[Enter]);
        assert_eq!(crew.planned(first), CrewAltitude::Published);
        crew.work(&[Enter]);
        assert_eq!(crew.flight.goal(), "LAST");
        let planned = [first, last, last + 1].map(|place| crew.planned(place));
        assert_eq!(planned, [CrewAltitude::Off, at(4_500.0), at(1_000.0)]);
    }
}

/// From the field it is counted by the elevation, 597 feet.
///
/// [2: FPL-133] [2: MAP-292]
#[test]
fn at_an_airport_it_is_asked_from_where_the_feet_count() {
    for on in BOTH {
        for (clicks, altitude) in [(-1, 3_000.0), (1, 3_597.0)] {
            let mut crew = Crew::far(on);
            let mut database = few();
            database.0[1].0.elevation_ft = Some(597.0);
            crew.database = Box::new(database);
            crew.work(&[DirectTo]);
            crew.letters(&[11]);
            crew.work(&BACK_TO_ALTITUDE);
            crew.work(&THREE_THOUSAND);
            crew.work(&[Enter]);
            let asks = AltitudeEntry::From(3_000, CountedFrom::Sea);
            assert_eq!(crew.crossing().entry, Some(CrossingEntry::Altitude(asks)));
            crew.work(&[SmallFms(clicks), Enter]);
            assert_eq!(crew.cursor(), Cursor::Before);
            assert_eq!(crew.told(), (Some(Feet(altitude)), 0));
            crew.work(&[Enter, Enter]);
            // Outside the plan it belongs to the direct course alone.
            assert_eq!(crew.flight.deck.navigation().active_place(), None);
            assert_eq!(crew.target(), Some(Feet(altitude)));
            assert_eq!(crew.planned(1), at(3_000.0));
            // The maps have it at the point, beside those of the plan.
            let points = crew.flight.layers.route.points.iter();
            let mut its = points.filter_map(|point| Some(point.constraint?.altitude));
            assert!(its.any(|its| its == Feet(altitude)));
        }
    }
}

/// A mountain or a radio station can have a height too, and nobody counts from it.
///
/// [2: FPL-133]
#[test]
fn at_another_point_the_feet_are_those_above_the_sea() {
    let mut crew = Crew::far(Display::Flight);
    let mut database = few();
    let point = &mut database.0[1].0;
    (point.kind, point.elevation_ft) = (PointKind::Vor, Some(597.0));
    crew.database = Box::new(database);
    crew.work(&[DirectTo]);
    crew.letters(&[11]);
    crew.work(&BACK_TO_ALTITUDE);
    crew.work(&THREE_THOUSAND);
    crew.work(&[Enter]);
    assert_eq!(crew.told(), (Some(Feet(3_000.0)), 0));
}

/// The window opens with what the direct course has, in the plan and outside of it.
///
/// [2: VNV-107]
#[test]
fn a_direct_course_that_is_chosen_again_keeps_its_altitude() {
    for on in BOTH {
        for outside in [false, true] {
            let mut crew = Crew::far(on);
            if outside {
                crew.work(&[DirectTo]);
                crew.letters(&[11]);
                crew.work(&BACK_TO_ALTITUDE);
            } else {
                crew.work(&[DirectTo, TO_ALTITUDE]);
            }
            crew.work(&[SmallFms(-1), SmallFms(-1)]);
            // Before nought there is the flight level.
            crew.work(&[LargeFms(2), SmallFms(9), Enter]);
            let level = CrossingAltitude::Level(90);
            assert_eq!(crew.told(), (Some(level), 0));
            crew.work(&FIVE_MILES);
            crew.work(&[Enter, Enter]);
            let flown = (CrewAltitude::Level(90), 5.0);
            assert_eq!(crew.direct(), flown);
            crew.work(&[DirectTo]);
            assert_eq!(crew.told(), (Some(level), 5));
            crew.work(&[Enter, Enter]);
            assert_eq!(crew.window(), None);
            assert_eq!(crew.direct(), flown);
        }
    }
}

/// [2: VNV-094] [2: VNV-108]
#[test]
fn the_menu_takes_the_altitude_away() {
    for on in BOTH {
        for outside in [false, true] {
            let mut crew = Crew::far(on);
            crew.work(&[DirectTo]);
            if outside {
                crew.letters(&[11]);
                crew.work(&BACK_TO_ALTITUDE);
                crew.work(&THREE_THOUSAND);
                crew.work(&[Enter]);
            }
            crew.work(&[Enter, Enter]);
            assert_eq!(crew.target(), Some(Feet(3_000.0)));
            crew.work(&[DirectTo, Menu]);
            assert_eq!(crew.option(), Some("Clear Vertical Constraints"));
            crew.work(&[SmallFms(1)]);
            assert_eq!(crew.option(), Some("Cancel Direct-To NAV"));
            // One that is open stays as it is.
            crew.work(&[Menu]);
            assert_eq!(crew.option(), Some("Cancel Direct-To NAV"));
            crew.work(&[LargeFms(-1), Enter]);
            assert_eq!(
                (crew.window().unwrap().menu, crew.told()),
                (None, (None, 0))
            );
            // The course goes on, and nothing leads down.
            assert!(
                crew.flight
                    .deck
                    .navigation()
                    .active()
                    .unwrap()
                    .direct()
                    .is_some()
            );
            assert_eq!(crew.target(), None);
            // Only the course is left to be cancelled.
            crew.work(&[Menu]);
            assert_eq!(crew.option(), Some("Cancel Direct-To NAV"));
        }
    }
}

/// [2: VNV-107]
#[test]
fn the_key_that_takes_back_closes_an_entry_alone() {
    for on in BOTH {
        let mut crew = Crew::far(on);
        crew.work(&[DirectTo, TO_ALTITUDE, SmallFms(1), LargeFms(9), SmallFms(7)]);
        // The knob stops at the last figure, and the cursor stays in the field.
        let AltitudeEntry::Feet(figures) = (match crew.crossing().entry {
            Some(CrossingEntry::Altitude(entry)) => entry,
            entry => panic!("{entry:?}"),
        }) else {
            panic!("no feet");
        };
        assert_eq!((figures.number(), figures.place), (3_007, 4));
        crew.work(&[Clear, ClearReleased]);
        assert_eq!(crew.cursor(), Cursor::Altitude);
        assert_eq!(crew.told(), (Some(Feet(3_000.0)), 0));
        crew.work(&[LargeFms(1)]);
        crew.work(&FIVE_MILES);
        crew.work(&[Clear, ClearReleased]);
        assert_eq!((crew.cursor(), crew.told().1), (Cursor::Before, 0));
        // Without an entry the ring goes from field to field, and back.
        crew.work(&[LargeFms(1)]);
        assert_eq!(crew.cursor(), Cursor::Course);
        crew.work(&[LargeFms(-2)]);
        assert_eq!(crew.cursor(), Cursor::Altitude);
        crew.work(&[LargeFms(-1)]);
        assert_eq!(crew.cursor(), Cursor::Waypoint);
        crew.work(&[Clear, ClearReleased]);
        assert_eq!(crew.window(), None);
    }
}

/// It is twenty miles to the waypoint.
///
/// [2: VNV-109 limit]
#[test]
fn the_distance_is_less_than_that_to_the_waypoint_and_belongs_to_an_altitude() {
    for on in BOTH {
        for (tens, ones, is_taken) in [(1, 9, true), (2, 1, false), (9, 9, false)] {
            let mut crew = Crew::far(on);
            crew.work(&[DirectTo, TO_ALTITUDE, LargeFms(1), SmallFms(1)]);
            crew.work(&[LargeFms(1), SmallFms(tens), LargeFms(1), SmallFms(ones)]);
            crew.work(&[Enter]);
            let cursor = if is_taken {
                Cursor::Activate
            } else {
                Cursor::Before
            };
            assert_eq!(crew.cursor(), cursor, "{tens}{ones}");
            assert_eq!(crew.crossing().entry.is_none(), is_taken);
        }
        let mut crew = Crew::far(on);
        crew.flight.set_altitude(1, CrewAltitude::Off);
        crew.work(&[DirectTo, TO_ALTITUDE, LargeFms(1), SmallFms(5)]);
        assert_eq!(crew.told(), (None, 0));
    }
}

/// [2: VNV-107]
#[test]
fn another_waypoint_has_another_altitude() {
    for on in BOTH {
        let mut crew = Crew::far(on);
        crew.work(&[DirectTo, TO_ALTITUDE, LargeFms(1)]);
        crew.work(&FIVE_MILES);
        crew.work(&[Enter, LargeFms(-9)]);
        assert_eq!(crew.told(), (Some(Feet(3_000.0)), 5));
        // The same with one that is highlighted in a list.
        crew.work(&[SmallFms(-1), LargeFms(3)]);
        assert_eq!(crew.stands().0, "TWO");
        assert_eq!(crew.told(), (None, 0));
        crew.work(&[Clear, ClearReleased]);
        assert_eq!(crew.told(), (Some(Feet(3_000.0)), 5));
        crew.letters(&[11]);
        assert_eq!(crew.told(), (None, 0));
    }
}

/// [2: VNV-107]
#[test]
fn the_figure_that_is_entered_flashes() {
    for on in BOTH {
        let mut crew = Crew::far(on);
        crew.work(&[DirectTo, TO_ALTITUDE]);
        for is_entered in [false, true] {
            for field in [Cursor::Altitude, Cursor::Before] {
                assert_eq!(crew.cursor(), field);
                if is_entered {
                    crew.work(&[SmallFms(1)]);
                }
                let mut is_dark = [false; 2];
                for _ in 0..200 {
                    crew.work(&[]);
                    is_dark[usize::from(crew.window().unwrap().is_dark)] = true;
                }
                assert_eq!(is_dark, [true, is_entered], "{on:?} {field:?}");
                // To the other field, or back for the next time.
                let on = if is_entered { Enter } else { LargeFms(1) };
                crew.work(&[on]);
            }
            crew.work(&[LargeFms(-9), TO_ALTITUDE]);
        }
    }
}

/// Behind the final fix the path of the approach leads down, and a missed approach leads up.
///
/// [2: VNV-107 limit]
#[test]
fn a_point_to_which_no_way_down_leads_takes_no_altitude() {
    use FixRole::{Enroute, Final, Initial, Missed, MissedApproachPoint};
    for (roles, can_be) in [
        ([Initial, Final], true),
        ([Final, Enroute], false),
        ([Final, MissedApproachPoint], false),
        ([MissedApproachPoint, Missed], false),
    ] {
        let flight = procedure(ProcedureKind::Approach, [None; 2], roles);
        let mut crew = Crew::high(Display::MultiFunction, flight);
        let last = crew.flight.place("LAST");
        crew.flight.activate(last);
        crew.work(&[DirectTo, TO_ALTITUDE, SmallFms(1)]);
        assert_eq!(crew.crossing().entry.is_some(), can_be, "{roles:?}");
    }
}
