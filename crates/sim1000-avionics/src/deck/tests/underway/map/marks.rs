// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the database and the crew have in the region of the map.

mod asked;
pub(super) mod region;

use avionics_base::navdata::{
    AirportMark, NavDb, NavDbError, NavPoint, NavaidMark, PointKind, Site, Surface, Usage,
};

pub(super) use region::Region;
use region::{airport, point, region};

use super::*;
use crate::map::{Airway, Mark, Marks, SettingValue, Symbol, Symbols};
use crate::user_points::{Comment, Reference, UserPoint};
use crate::waypoint::{Letter, Waypoint};

const ON: Display = Display::MultiFunction;

/// With a waypoint of the crew, which has switched on the intersections too.
fn flight() -> Flight {
    let mut flight = Flight::new(&[]);
    flight.deck.counted.setup.map.symbols.intersection.is_on = true;
    let own = UserPoint {
        ident: Ident::new("OWN").unwrap(),
        at: LatLon::new(0.2, 0.0),
        reference: Reference::Place,
        comment: Comment::EMPTY,
        is_temporary: false,
    };
    assert!(flight.deck.counted.points.add(own));
    flight
}

/// In a region with something of each kind, with a plan.
pub(super) fn airport_and_plan() -> (Flight, Region) {
    let mut flight = flight();
    flight.deck.counted.plan.change(&corner).unwrap();
    (flight, region())
}

/// Takes a step with this in the database, in which these hands work on the display with the map.
fn step_in(flight: &mut Flight, region: &dyn NavDb, acts: &[Act]) {
    step_on(flight, region, ON, acts);
}

/// The same with hands on this display.
pub(super) fn step_on(flight: &mut Flight, region: &dyn NavDb, on: Display, acts: &[Act]) {
    let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
    flight.now = flight.now.after(STEP);
    let (now, deck, last) = (flight.now, &mut flight.deck, flight.events.last());
    let lent = lent(&mut flight.stored, &mut flight.layers);
    flight.says.hand(flight.at, now, |readings| {
        let handed = HandedOver::new(last, readings);
        deck.step_with(now, handed, &hands, region, lent).unwrap();
    });
}

/// Until every kind had its turn.
pub(super) fn settle(flight: &mut Flight, region: &dyn NavDb, acts: &[Act]) {
    step_in(flight, region, acts);
    (0..12).for_each(|_| step_in(flight, region, &[]));
}

fn marks(flight: &Flight) -> &Marks {
    &flight.layers.marks
}

fn names(flight: &Flight) -> Vec<String> {
    let mut names: Vec<_> = marks(flight)
        .iter()
        .map(|mark| mark.name.as_str().to_owned())
        .collect();
    names.sort();
    names
}

fn airways(flight: &Flight) -> Vec<String> {
    let routes = marks(flight)
        .airways()
        .map(|leg: &Airway| leg.route.as_str().to_owned());
    routes.collect()
}

/// Each kind is there up to its range, which is counted to the ring and not from the aircraft, and is asked for once.
///
/// [2: MAP-125]
#[test]
fn each_kind_has_its_longest_range() {
    let (mut flight, region) = (flight(), region());
    settle(&mut flight, &region, &[]);
    let all = [
        "INT", "LARGE", "MEDIUM", "NDB", "OWN", "SMALL", "TOWER", "VOR", "VRP",
    ];
    assert_eq!(names(&flight), all);
    assert_eq!(airways(&flight), Vec::<String>::new());
    assert_eq!(region.asked(), ["airports", "navaids", "fixes"]);
    for (clicks, left) in [
        (1, &["LARGE", "MEDIUM", "TOWER", "VOR"][..]),
        (1, &["LARGE", "MEDIUM", "TOWER", "VOR"]),
        (1, &["LARGE"]),
        (1, &["LARGE"]),
        (1, &[]),
        (-5, &all),
        (-17, &[]),
    ] {
        settle(&mut flight, &region, &[Act::Range(clicks)]);
        assert_eq!(names(&flight), left, "{:?}", range(&flight, ON));
    }
    // Each can be switched off for itself.
    settle(&mut flight, &region, &[Act::Range(17)]);
    type Switch = fn(&mut Symbols) -> &mut Symbol;
    let switches: [(Switch, &[&str]); 8] = [
        (|its| &mut its.large_airport, &["LARGE"]),
        (|its| &mut its.medium_airport, &["MEDIUM", "TOWER"]),
        (|its| &mut its.small_airport, &["SMALL"]),
        (|its| &mut its.intersection, &["INT"]),
        (|its| &mut its.beacon, &["NDB"]),
        (|its| &mut its.station, &["VOR"]),
        (|its| &mut its.visual_point, &["VRP"]),
        (|its| &mut its.user_waypoint, &["OWN"]),
    ];
    for (symbol, gone) in switches {
        symbol(&mut flight.deck.counted.setup.map.symbols).is_on = false;
        settle(&mut flight, &region, &[]);
        let left = all.iter().filter(|name| !gone.contains(name));
        assert_eq!(names(&flight), left.copied().collect::<Vec<_>>());
        symbol(&mut flight.deck.counted.setup.map.symbols).is_on = true;
    }
}

/// An airport is as large as its longest runway or its tower makes it, and one whose runways nobody knows is small.
///
/// [2: MAP-140, MAP-141, MAP-142 limit]
#[test]
fn the_runway_and_the_tower_say_how_large_an_airport_is() {
    let mut region = region();
    region.airports = std::vec![
        airport("A", Some(8_100.0), false),
        airport("B", Some(8_099.0), false),
        airport("C", Some(5_000.0), false),
        airport("D", Some(4_999.0), false),
        airport("E", Some(4_999.0), true),
        airport("F", None, false),
        airport("G", None, true),
        airport("H", Some(f64::NAN), false),
    ];
    let mut flight = flight();
    let only = |setup: &mut MapSetup, which: usize| {
        let symbols = &mut setup.symbols;
        let its = [
            &mut symbols.large_airport,
            &mut symbols.medium_airport,
            &mut symbols.small_airport,
        ];
        for (place, symbol) in its.into_iter().enumerate() {
            symbol.is_on = place == which;
        }
        symbols.station.is_on = false;
        symbols.beacon.is_on = false;
        symbols.intersection.is_on = false;
        symbols.visual_point.is_on = false;
        symbols.user_waypoint.is_on = false;
    };
    for (which, its) in [
        (0, &["A"][..]),
        (1, &["B", "C", "E", "G"]),
        (2, &["D", "F", "H"]),
    ] {
        only(&mut flight.deck.counted.setup.map, which);
        settle(&mut flight, &region, &[]);
        assert_eq!(names(&flight), its, "{which}");
    }
}

/// Without an airway and a plan there is none of them on the maps until the crew switches them on in the window.
///
/// [2: MAP-269 normal] [2: MAP-290 normal]
#[test]
fn the_crew_switches_the_intersections_on() {
    let (mut flight, region) = (Flight::new(&[]), region());
    settle(&mut flight, &region, &[]);
    assert!(names(&flight).contains(&"VRP".to_owned()));
    assert!(!names(&flight).contains(&"INT".to_owned()));
    // The group for aviation, and in it past the switches and the ranges of the airports.
    let to_group = [Act::Menu, Act::Enter, Act::SmallFms(2), Act::Enter];
    settle(&mut flight, &region, &to_group);
    settle(&mut flight, &region, &[Act::Enter; 9]);
    let switch = [Act::SmallFms(1), Act::Enter, Act::PushFms];
    settle(&mut flight, &region, &switch);
    assert!(names(&flight).contains(&"INT".to_owned()));
}

/// One of which no runway is paved is told from the others, with the same sign on the map and on its page.
///
/// [2: MAP-144]
#[test]
fn an_airport_has_one_sign_everywhere() {
    let of = |surface, usage, towered| AirportMark {
        surface,
        usage,
        ..airport("HERE", Some(4_000.0), towered)
    };
    for (airport, is_soft, letter) in [
        (of(Surface::Hard, Usage::Public, false), false, None),
        (of(Surface::Soft, Usage::Public, false), true, None),
        (of(Surface::Soft, Usage::Public, true), true, None),
        (of(Surface::Unknown, Usage::Public, false), false, None),
        (
            of(Surface::Soft, Usage::Private, false),
            true,
            Some(Letter::Restricted),
        ),
    ] {
        let point = airport.point.clone();
        let region = Region {
            airports: std::vec![airport],
            ..Region::default()
        };
        let mut flight = flight();
        settle(&mut flight, &region, &[]);
        let mut its = marks(&flight).iter();
        let sign = its.next().unwrap().sign;
        assert_eq!((sign.is_soft, sign.letter), (is_soft, letter));
        let page = Waypoint::of_the_database(&point, &region);
        assert_eq!(page.sign(), sign);
    }
}

/// Who may land there, helicopters, and an airport of which no runway is known have a letter.
///
/// [2: MAP-144, MAP-272]
#[test]
fn some_airports_have_a_letter() {
    let private = AirportMark {
        usage: Usage::Private,
        ..airport("PRIV", Some(4_000.0), false)
    };
    let heliport = AirportMark {
        site: Site::Heliport,
        ..private.clone()
    };
    let cases = [
        (airport("PLAIN", Some(4_000.0), false), None),
        (private, Some(Letter::Restricted)),
        (heliport, Some(Letter::Heliport)),
        (airport("DARK", None, false), Some(Letter::Unknown)),
    ];
    for (airport, letter) in cases {
        let region = Region {
            airports: std::vec![airport],
            ..Region::default()
        };
        let mut flight = flight();
        settle(&mut flight, &region, &[]);
        let of = |mark: &&Mark| mark.sign.kind == PointKind::Airport;
        assert_eq!(marks(&flight).iter().find(of).unwrap().sign.letter, letter);
    }
}

/// Each level of detail takes away more. The airways stay, with the points at their ends.
///
/// [2: MAP-198] [2: MAP-183]
#[test]
fn the_detail_takes_symbols_away() {
    let (mut flight, region) = (flight(), region());
    let to_airways = [Act::Softkey(3), Act::Softkey(5), Act::Softkey(12)];
    settle(&mut flight, &region, &to_airways);
    let airports = ["LARGE", "MEDIUM", "SMALL", "TOWER"];
    assert_eq!(names(&flight).len(), 9);
    for (level, left) in [
        (Detail::Three, 9),
        (Detail::Two, 4),
        (Detail::One, 0),
        (Detail::All, 9),
    ] {
        settle(&mut flight, &region, &[Act::Softkey(10)]);
        assert_eq!(detail(&flight, ON), level);
        assert_eq!(names(&flight).len(), left, "{level:?}");
        if level == Detail::Two {
            assert_eq!(names(&flight), airports);
        }
        assert_eq!(airways(&flight), ["V1", "J1"]);
        let ends = marks(&flight).airways().flat_map(|leg| leg.ends);
        assert_eq!(ends.count(), 4);
    }
}

/// The key takes from the map of its own display, and after the last level all is back.
///
/// [2: MAP-008, MAP-200]
#[test]
fn the_key_for_the_detail_takes_from_both_maps() {
    for on in Display::ALL {
        let (mut flight, region) = (flight(), region());
        step_on(&mut flight, &region, Display::Flight, &TO_INSET);
        let key = match on {
            Display::Flight => {
                step_on(&mut flight, &region, on, &TO_DETAIL[..1]);
                TO_DETAIL[1]
            }
            Display::MultiFunction => Act::Softkey(10),
        };
        let count = |flight: &Flight| {
            let (pages, its) = (&flight.layers.marks, &flight.layers.on_flight);
            [its, pages].map(|marks| marks.iter().count())
        };
        settle(&mut flight, &region, &[]);
        assert_eq!(count(&flight), [9; 2]);
        for left in [9, 4, 0, 9] {
            step_on(&mut flight, &region, on, &[key]);
            settle(&mut flight, &region, &[]);
            let wanted = match on {
                Display::Flight => [left, 9],
                Display::MultiFunction => [9, left],
            };
            assert_eq!(count(&flight), wanted, "{on:?}");
        }
    }
}

/// The softkey goes from none to both, to the low ones, to the high ones and back, and says so.
///
/// [2: MAP-193] [2: MAP-269] [2: SYS-232]
#[test]
fn the_softkey_goes_through_the_airways() {
    let (mut flight, region) = (flight(), region());
    let said = |flight: &Flight| {
        let row = flight.right().softkeys;
        row.into_iter()
            .flatten()
            .find(|key| key.label == "AWY")
            .unwrap()
            .choice
    };
    settle(&mut flight, &region, &[Act::Softkey(3)]);
    assert_eq!((said(&flight), airways(&flight).len()), (Some("Off"), 0));
    for (word, routes) in [
        ("On", &["V1", "J1"][..]),
        ("LO", &["V1"]),
        ("HI", &["J1"]),
        ("Off", &[]),
    ] {
        settle(&mut flight, &region, &[Act::Softkey(5)]);
        assert_eq!(said(&flight), Some(word));
        assert_eq!(airways(&flight), routes);
    }
}

/// Above their range there are none, and it is set in the window as well as whether they are there.
///
/// [2: MAP-185, MAP-186, MAP-194]
#[test]
fn the_airways_have_a_range_of_their_own() {
    let (mut flight, region) = (flight(), region());
    settle(
        &mut flight,
        &region,
        &[Act::Menu, Act::Enter, Act::SmallFms(4), Act::Enter],
    );
    // Both on, and the high ones up to 75 miles.
    let on = [Act::SmallFms(1), Act::Enter];
    settle(&mut flight, &region, &on);
    settle(&mut flight, &region, &[Act::Enter]);
    settle(&mut flight, &region, &on);
    settle(
        &mut flight,
        &region,
        &[Act::SmallFms(1), Act::Enter, Act::PushFms],
    );
    let its = flight.deck.setup().map.symbols;
    assert_eq!(
        (its.low_airway.is_on, its.low_airway.longest.figure()),
        (true, 50.0)
    );
    assert_eq!(
        (its.high_airway.is_on, its.high_airway.longest.figure()),
        (true, 75.0)
    );
    for (clicks, routes) in [
        (0, &["V1", "J1"][..]),
        (2, &["V1", "J1"]),
        (1, &["J1"]),
        (1, &[]),
    ] {
        settle(&mut flight, &region, &[Act::Range(clicks)]);
        assert_eq!(airways(&flight), routes, "{:?}", range(&flight, ON));
    }
}

/// The knob stops at the longest range that a kind can have.
///
/// [2: MAP-126, MAP-147, MAP-148, MAP-149, MAP-151 limit]
#[test]
fn no_kind_can_be_seen_from_farther_than_its_largest_range() {
    let mut flight = flight();
    let longest = |flight: &Flight| {
        let window = flight.right().map_settings.unwrap();
        let lines = window.lines.into_iter().flatten();
        lines
            .filter(|line| line.is_available)
            .filter_map(|line| match line.value? {
                SettingValue::Range(range) => Some((line.name, range.figure())),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    flight.work_on(ON, &[Act::Menu, Act::Enter, Act::SmallFms(1), Act::Enter]);
    assert_eq!(longest(&flight), [("User Waypoint", 25.0)]);
    flight.work_on(ON, &[Act::Enter, Act::SmallFms(127), Act::Enter]);
    assert_eq!(longest(&flight), [("User Waypoint", 1_000.0)]);
    flight.work_on(ON, &[Act::PushFms, Act::Menu, Act::Enter, Act::SmallFms(2)]);
    let first = [
        ("Large Airport", 100.0),
        ("Medium Airport", 50.0),
        ("Small Airport", 25.0),
        ("Runway Extension", 7.5),
        ("INT", 25.0),
        ("NDB", 25.0),
        ("VOR", 50.0),
        ("VRP", 25.0),
        ("VNAV Constraints", 1_000.0),
    ];
    assert_eq!(longest(&flight), first);
    flight.work_on(ON, &[Act::Enter]);
    for _ in 0..20 {
        // On a switch that is on already this changes nothing.
        flight.work_on(ON, &[Act::SmallFms(127), Act::Enter]);
    }
    let most = [
        1_000.0, 400.0, 150.0, 150.0, 40.0, 50.0, 250.0, 40.0, 1_000.0,
    ];
    assert_eq!(
        longest(&flight)
            .iter()
            .map(|(_, most)| *most)
            .collect::<Vec<_>>(),
        most
    );
}
