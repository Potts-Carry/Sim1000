// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The lines that prolong the runways of the airports in the flight plan.

use core::cell::{Cell, RefCell};

use avionics_base::navdata::{
    Airport, NavDb, NavDbError, NavPoint, PointKind, Runway, RunwayEnd, RunwayLights,
    RunwaySurface, Site, Usage,
};

use super::marks::{settle, step_on};
use super::*;
use crate::map::Spot;

const ON: Display = Display::MultiFunction;

/// A database with airports of one runway each, which writes down for which of them it is asked.
#[derive(Default)]
struct Runways {
    /// The place of each and the course of its runway.
    airports: Vec<(String, LatLon, f64)>,
    asked: RefCell<Vec<String>>,
    fails: Cell<Option<NavDbError>>,
}

impl NavDb for Runways {
    fn airport(&self, ident: &str, take: &mut dyn FnMut(&Airport<'_>)) -> Result<bool, NavDbError> {
        self.asked.borrow_mut().push(ident.to_owned());
        if let Some(error) = self.fails.get() {
            return Err(error);
        }
        let mut all = self.airports.iter();
        let Some((_, at, course_deg)) = all.find(|(name, ..)| name == ident) else {
            return Ok(false);
        };
        let end = |ident, course_deg: f64| RunwayEnd {
            ident,
            threshold: at.moved(course_deg + 180.0, 0.5),
            course_deg,
            elevation_ft: 0.0,
            displaced_ft: 0.0,
            traffic: None,
        };
        take(&Airport {
            point: NavPoint::new(Ident::new(ident).unwrap(), PointKind::Airport, *at),
            city: "",
            usage: Usage::Public,
            site: Site::Land,
            fuel: None,
            fuels: &[],
            runways: &[Runway {
                length_ft: 6_076.0,
                width_ft: 100.0,
                surface: RunwaySurface::Hard,
                lights: RunwayLights::Unknown,
                ends: [end("A", *course_deg), end("B", course_deg + 180.0)],
            }],
            frequencies: &[],
            time_zone: None,
        });
        Ok(true)
    }
}

impl Runways {
    /// The two of the plan, and one that is not in it.
    fn new() -> Self {
        let airport = |name: &str, lon_deg, course_deg| {
            (name.to_owned(), LatLon::new(0.1, lon_deg), course_deg)
        };
        Self {
            airports: std::vec![
                airport("AAAA", 0.0, 90.0),
                airport("BBBB", 0.2, 30.0),
                airport("CCCC", 0.1, 0.0),
            ],
            ..Self::default()
        }
    }

    fn asked(&self) -> Vec<String> {
        self.asked.take()
    }
}

/// With a plan from AAAA to BBBB and the lines switched on by hand.
fn flight(runways: &Runways) -> Flight {
    let mut flight = Flight::new(&[&corner]);
    switch_on(&mut flight, runways, &[]);
    settle(&mut flight, runways, &[]);
    flight
}

/// Switches them on in the window, and goes on there with these hands.
fn switch_on(flight: &mut Flight, runways: &Runways, then: &[Act]) {
    step_on(flight, runways, ON, &[Act::Menu]);
    step_on(flight, runways, ON, &[Act::Enter]);
    step_on(flight, runways, ON, &[Act::SmallFms(2)]);
    if window_is_on_group(flight) {
        step_on(flight, runways, ON, &[Act::Enter]);
    }
    for _ in 0..40 {
        let on_line = flight
            .deck
            .multi_function_display()
            .unwrap()
            .unit
            .shown()
            .map_settings
            .unwrap()
            .lines
            .into_iter()
            .flatten()
            .any(|line| line.name == "Runway Extension" && line.cursor.is_some());
        if on_line {
            break;
        }
        step_on(flight, runways, ON, &[Act::LargeFms(1)]);
    }
    step_on(flight, runways, ON, &[Act::SmallFms(1)]);
    step_on(flight, runways, ON, &[Act::Enter]);
    for act in then {
        step_on(flight, runways, ON, &[*act]);
    }
    step_on(flight, runways, ON, &[Act::PushFms]);
}

fn window_is_on_group(flight: &Flight) -> bool {
    flight
        .deck
        .multi_function_display()
        .unwrap()
        .unit
        .shown()
        .map_settings
        .unwrap()
        .is_on_group
}

fn lines(flight: &Flight) -> Vec<[Spot; 2]> {
    flight.layers.extensions.lines.iter().copied().collect()
}

fn has(flight: &Flight, on: Display) -> bool {
    map(flight, on).unwrap().has_extensions
}

/// Two for each runway of the airports of the plan, from its ends outwards. The other airport has none.
///
/// [2: MAP-188] [2: MAP-299]
#[test]
fn the_runways_of_the_plan_are_prolonged() {
    let runways = Runways::new();
    let mut flight = flight(&runways);
    let of = |at: LatLon, course_deg: f64| {
        [course_deg + 180.0, course_deg].map(|way| [0.5, 10.5].map(|nm| at.moved(way, nm)))
    };
    let wanted = [
        of(LatLon::new(0.1, 0.0), 90.0),
        of(LatLon::new(0.1, 0.2), 30.0),
    ]
    .concat();
    let seen = lines(&flight);
    assert_eq!(seen.len(), wanted.len());
    for (line, wanted) in seen.iter().zip(wanted) {
        for (at, wanted) in line.iter().zip(wanted) {
            assert!(at.place().distance_nm(wanted) < 0.01, "{at:?} {wanted:?}");
        }
    }
    // They are there while the range is no longer than the one that is set.
    flight.work_on(Display::Flight, &TO_INSET);
    for on in Display::ALL {
        flight.work_on(on, &[Act::Range(-128)]);
        for range in all_ranges() {
            assert_eq!(has(&flight, on), range <= MapRange::NM_7_5, "{range:?}");
            flight.work_on(on, &[Act::Range(1)]);
        }
    }
}

/// They are off at first, and then nobody asks for a runway. The range up to which they are seen can be set.
///
/// [2: MAP-146] [2: MAP-299]
#[test]
fn nobody_prolongs_a_runway_before_the_crew_wants_it() {
    let runways = Runways::new();
    let mut flight = Flight::new(&[&corner]);
    flight.work_on(ON, &[Act::Range(-3)]);
    settle(&mut flight, &runways, &[]);
    assert!(!has(&flight, ON) && lines(&flight).is_empty());
    assert_eq!(runways.asked(), Vec::<String>::new());
    let its = MapSetup::default().symbols.runway_extension;
    assert_eq!((its.is_on, its.longest), (false, MapRange::NM_7_5));
    switch_on(&mut flight, &runways, &[Act::SmallFms(127), Act::Enter]);
    let its = flight.deck.setup().map.symbols.runway_extension;
    assert_eq!((its.is_on, its.longest), (true, MapRange::NM_150));
    settle(&mut flight, &runways, &[]);
    assert_eq!(lines(&flight).len(), 4);
    // Switching them off clears the lines.
    step_on(&mut flight, &runways, ON, &[Act::Menu]);
    step_on(&mut flight, &runways, ON, &[Act::Enter]);
    step_on(&mut flight, &runways, ON, &[Act::SmallFms(2)]);
    if window_is_on_group(&flight) {
        step_on(&mut flight, &runways, ON, &[Act::Enter]);
    }
    for _ in 0..40 {
        let on_line = flight
            .deck
            .multi_function_display()
            .unwrap()
            .unit
            .shown()
            .map_settings
            .unwrap()
            .lines
            .into_iter()
            .flatten()
            .any(|line| line.name == "Runway Extension" && line.cursor.is_some());
        if on_line {
            break;
        }
        step_on(&mut flight, &runways, ON, &[Act::LargeFms(1)]);
    }
    step_on(&mut flight, &runways, ON, &[Act::SmallFms(-1)]);
    step_on(&mut flight, &runways, ON, &[Act::Enter]);
    step_on(&mut flight, &runways, ON, &[Act::PushFms]);
    settle(&mut flight, &runways, &[]);
    assert!(lines(&flight).is_empty());
}

/// Each airport is asked for once and one in a step, and again when it is in another plan.
///
/// [2: MAP-299]
#[test]
fn an_airport_is_asked_for_once() {
    let runways = Runways::new();
    let mut flight = flight(&runways);
    assert_eq!(runways.asked(), ["AAAA", "BBBB"]);
    let end = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        let at = LatLon::new(0.1, 0.1);
        let point = NavPoint::new(Ident::new("CCCC").unwrap(), PointKind::Airport, at);
        plan.set_destination(Some(PlanEnd::at(point)), numbers)
    };
    flight.deck.counted.plan.change(&end).unwrap();
    for (asked, count) in [("AAAA", 2), ("CCCC", 4)] {
        step_on(&mut flight, &runways, ON, &[]);
        assert_eq!(
            (runways.asked(), lines(&flight).len()),
            (std::vec![asked.to_owned()], count)
        );
    }
    settle(&mut flight, &runways, &[]);
    assert_eq!(runways.asked(), Vec::<String>::new());
    // One that the database does not have has no runway, and is not a fault.
    let mut runways = Runways::new();
    runways.airports.remove(0);
    let flight = self::flight(&runways);
    assert_eq!(lines(&flight).len(), 2);
    assert!(!flight.layers.extensions.has_failed());
}

/// A database that fails is told, and is asked again after a while.
///
/// [2: MAP-299 failure]
#[test]
fn a_database_that_fails_is_asked_again() {
    let runways = Runways::new();
    runways.fails.set(Some(NavDbError::Unreadable));
    let mut flight = flight(&runways);
    assert!(flight.layers.extensions.has_failed() && lines(&flight).is_empty());
    let asked = runways.asked();
    assert!(
        asked.len() < 4 && asked.iter().all(|name| name == "AAAA"),
        "{asked:?}"
    );
    runways.fails.set(None);
    flight.now = flight.now.after(core::time::Duration::from_secs(10));
    settle(&mut flight, &runways, &[]);
    assert!(!flight.layers.extensions.has_failed());
    assert_eq!(lines(&flight).len(), 4);
}

/// A plan with more airports than have room says so.
///
/// [2: MAP-299 limit]
#[test]
fn so_many_airports_have_room() {
    for (between, is_cut) in [(14_u8, false), (15, true)] {
        let mut runways = Runways::new();
        let names: Vec<_> = (0..between).map(|place| std::format!("X{place}")).collect();
        for (place, name) in (0_u8..).zip(&names) {
            let at = LatLon::new(0.1, 0.01 * f64::from(place));
            runways.airports.push((name.clone(), at, 0.0));
        }
        let mut flight = flight(&runways);
        let add = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
            for (name, at, _) in &runways.airports[3..] {
                let ident = Ident::new(name).unwrap();
                plan.add(NavPoint::new(ident, PointKind::Airport, *at), numbers)?;
            }
            Ok(())
        };
        flight.deck.counted.plan.change(&add).unwrap();
        (0..2).for_each(|_| settle(&mut flight, &runways, &[]));
        assert_eq!(lines(&flight).len(), 32);
        assert_eq!(flight.layers.extensions.is_cut(), is_cut);
    }
}
