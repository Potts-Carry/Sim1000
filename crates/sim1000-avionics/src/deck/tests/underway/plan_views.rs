// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page with the active flight plan in its views, while the plan is flown.

use core::time::Duration;
use std::format;

use super::altitude_without_pfd::{BOTH, NEITHER, step};
use super::status_box::east_leg;
use super::*;
use crate::dead_reckoning::Placed;
use crate::flight_plan::LEGS as MOST_LEGS;
use crate::leg_name::LegEnd;
use crate::plan_list::{Line, Point};
use crate::plan_view::Coming;
use crate::softkeys::levels::Look;
use crate::totalizer::Entry;

const VIEW: Act = Act::Softkey(5);
const WIDE: Act = Act::Softkey(5);
const NARROW: Act = Act::Softkey(6);
const LEGS: Act = Act::Softkey(8);
const SUMS: Act = Act::Softkey(9);
const BACK: Act = Act::Softkey(11);
const ACTIVATE: Act = Act::Softkey(10);

impl Flight {
    fn page(&mut self, acts: &[Act]) {
        self.work_on(Display::MultiFunction, acts);
    }

    /// The points on the page, with what stands beside each.
    fn beside(&self) -> Vec<(Point, Option<Placed<Coming>>)> {
        let shown = self.right();
        let columns = shown.around_plan.columns.unwrap_or_default();
        let lines = shown.plan.unwrap().lines.into_iter().zip(columns);
        lines
            .filter_map(|(line, column)| match line? {
                Line::Point(point) => Some((point, column)),
                _ => None,
            })
            .collect()
    }

    /// What stands beside the last two points, which are TWO and BBBB.
    fn ahead(&self) -> [Coming; 2] {
        let beside = self.beside();
        [2, 3].map(|at| beside[at].1.unwrap().measured().unwrap())
    }

    /// The tenths of a mile of the four points. None for dashes.
    fn tenths(&self) -> Vec<Option<i32>> {
        let tenths = |nm: f64| (nm * 10.0).round() as i32;
        let points = self.beside().into_iter();
        points
            .map(|(point, _)| point.distance_nm.map(|nm| tenths(nm.either())))
            .collect()
    }

    /// The label of a key, and whether its bar shows on.
    fn key(&self, slot: usize) -> (&'static str, Option<bool>) {
        let key = self.right().softkeys[..slot].last().unwrap().unwrap();
        (key.label, key.bar)
    }

    /// Whether the key that activates a leg can be pressed.
    fn activates(&self) -> bool {
        let key = self.right().softkeys[9].unwrap();
        assert_eq!(key.label, "ACT Leg");
        key.look != Look::Subdued
    }
}

/// On the leg to TWO, 4.2 miles before it, and 10.2 before the end.
fn on_the_page() -> Flight {
    let mut flight = east_leg();
    flight.says.fuel_flow = Some(10.0);
    flight.says.utc_s = Some(36_000.0);
    flight.deck.counted.fuel.enter(Entry::Set(53.0));
    flight.page(&[Act::FlightPlan]);
    flight
}

fn seconds(time: Option<Duration>) -> f64 {
    time.unwrap().as_secs_f64().round()
}

/// [2: FPL-061] [2: FPL-231 normal]
#[test]
fn the_wide_view_tells_of_each_leg_ahead() {
    let mut flight = on_the_page();
    assert_eq!(flight.right().around_plan.columns, None);
    flight.page(&[VIEW]);
    flight.page(&[WIDE]);
    let beside = flight.beside();
    assert_eq!([beside[0].1, beside[1].1], [None, None]);
    let [two, end] = flight.ahead();
    let gallons = [two, end].map(|it| it.fuel_gal.unwrap());
    assert!((gallons[0] - 52.65).abs() < 0.01, "{gallons:?}");
    assert!((gallons[1] - 52.15).abs() < 0.01, "{gallons:?}");
    // 52.65 gallons at ten an hour, to two seconds for a step of the totalizer.
    assert!((seconds(two.endurance) - 18_954.0).abs() < 3.0);
    assert!((seconds(end.endurance) - 18_774.0).abs() < 3.0);
    // The time of each leg alone, and the time of day when all of them are flown.
    assert_eq!([two, end].map(|it| seconds(it.enroute)), [126.0, 180.0]);
    let at = [two, end].map(|it| seconds(it.at));
    assert_eq!(at, [36_126.0, 36_306.0]);
    assert_eq!([two, end].map(|it| it.bearing), [Some(90); 2]);
    // With five gallons left there is not enough for the last leg of six miles at 120 knots and 105 gallons an hour.
    flight.deck.counted.fuel.enter(Entry::Set(5.0));
    flight.says.fuel_flow = Some(105.0);
    flight.step();
    let [two, end] = flight.ahead();
    assert!(two.fuel_gal.unwrap() > 0.0 && two.endurance.is_some());
    assert_eq!((end.fuel_gal, end.endurance), (Some(0.0), None));
    assert_eq!(seconds(end.enroute), 180.0);
    // From beside the course the directions to the points are not those of the legs, and count from magnetic north.
    flight.at = Some(LatLon::new(0.03, 0.03));
    flight.says.east_deg = Some(5.0);
    flight.step();
    assert_eq!(flight.ahead().map(|it| it.bearing), [Some(40), Some(63)]);
}

/// What lies behind the aircraft has no distance in any view.
///
/// [2: FPL-060] [2: FPL-062] [2: FPL-231 normal]
#[test]
fn the_keys_choose_the_view() {
    let mut flight = on_the_page();
    let legs = [None, None, Some(42), Some(60)];
    let sums = [None, None, Some(120), Some(180)];
    let level = |flight: &Flight| [5, 6, 8, 9, 11].map(|slot| flight.key(slot));
    assert_eq!(flight.key(5), ("View", None));
    assert_eq!(flight.tenths(), legs);
    flight.page(&[VIEW]);
    let narrow = [
        ("Wide", Some(false)),
        ("Narrow", Some(true)),
        ("Leg-Leg", Some(true)),
        ("CUM", Some(false)),
        ("Back", None),
    ];
    assert_eq!(level(&flight), narrow);
    flight.page(&[SUMS]);
    assert_eq!(
        (flight.tenths(), flight.right().around_plan.columns),
        (sums.to_vec(), None)
    );
    flight.page(&[WIDE]);
    let wide = [
        ("Wide", Some(true)),
        ("Narrow", Some(false)),
        ("Leg-Leg", Some(false)),
        ("CUM", Some(true)),
        ("Back", None),
    ];
    assert_eq!(level(&flight), wide);
    assert!(flight.right().around_plan.columns.is_some());
    // The time of a leg is that of the leg, whichever way the miles are counted.
    let [_, end] = flight.ahead();
    assert_eq!(seconds(end.enroute), 180.0);
    flight.page(&[LEGS]);
    assert_eq!(flight.tenths(), legs);
    flight.page(&[NARROW]);
    assert_eq!(
        (level(&flight), flight.right().around_plan.columns),
        (narrow, None)
    );
    flight.page(&[BACK]);
    assert_eq!(flight.key(5).0, "View");
}

/// The sums count from where the plan begins and need no place.
///
/// [2: FPL-231]
#[test]
fn the_ways_begin_with_the_plan() {
    let mut flight = Flight::new(&[&corner]);
    flight.page(&[Act::FlightPlan]);
    let legs = [None, Some(60), Some(60), Some(60)];
    assert_eq!(flight.tenths(), legs);
    flight.page(&[VIEW]);
    flight.page(&[SUMS]);
    assert_eq!(flight.tenths(), [None, Some(60), Some(120), Some(180)]);
    flight.at = None;
    flight.step();
    assert_eq!(flight.tenths(), [None, Some(60), Some(120), Some(180)]);
}

/// Twelve points in a row, each leg a mile longer than the one before it. Whatever part of the list is in sight, each
/// line has its own figures.
///
/// [2: FPL-231 normal]
#[test]
fn the_figures_go_with_their_lines() {
    let sum = |place: f64| place * (place + 1.0) / 2.0;
    let long = |plan: &mut Plan<MOST_LEGS>, numbers: &mut Numbers| {
        plan.set_origin(airport("AAAA", 0.0), numbers)?;
        (1..=12_u8).try_for_each(|place| {
            let there = LatLon::new(0.0, 0.0).moved(0.0, sum(place.into()));
            plan.add(fix(&format!("P{place}"), there.lat_deg), numbers)
        })
    };
    let mut flight = Flight::new(&[&long]);
    flight.activate(1);
    flight.page(&[Act::FlightPlan]);
    flight.page(&[VIEW]);
    flight.page(&[WIDE]);
    flight.page(&[SUMS]);
    flight.page(&[Act::PushFms]);
    while flight.cursor_at() != Some("P12") {
        flight.page(&[Act::LargeFms(1)]);
        for (point, beside) in flight.beside() {
            let ident = point.name.ident().unwrap();
            let Ok(place) = ident.as_str()[1..].parse::<f64>() else {
                continue;
            };
            let nm = point.distance_nm.unwrap().either();
            assert!((nm - sum(place)).abs() < 0.05, "{ident:?}: {nm}");
            // Two miles a minute.
            let enroute = seconds(beside.unwrap().measured().unwrap().enroute);
            assert!(
                (enroute - 30.0 * place).abs() <= 1.0,
                "{ident:?}: {enroute}"
            );
        }
    }
    assert!(flight.right().plan.unwrap().above > 0);
}

/// A departure begins with a climb straight ahead, and nobody knows where that ends.
///
/// [2: FPL-231 invalid]
#[test]
fn beyond_a_gap_no_sum_is_known() {
    let with_departure = |plan: &mut Plan<MOST_LEGS>, numbers: &mut Numbers| {
        corner(plan, numbers)?;
        let climb = Given {
            course_deg: Some(0.0),
            altitude_ft: Some(800.0),
            ..Given::default()
        };
        let climb = ProcedureLeg {
            leg: Leg::coded(Code::Va, &climb).unwrap(),
            point: None,
        };
        let out = ProcedureLeg::to(fix("OUT", 0.05), FixRole::Enroute);
        plan.load(
            made(ProcedureKind::Departure, "AAAA"),
            &[climb, out],
            numbers,
        )
    };
    let mut flight = Flight::new(&[&with_departure]);
    flight.page(&[Act::FlightPlan]);
    let legs = [None, None, None, Some(30), Some(60), Some(60)];
    assert_eq!(flight.tenths(), legs);
    flight.page(&[VIEW]);
    flight.page(&[SUMS]);
    assert_eq!(flight.tenths(), [None; 6]);
}

/// [2: FPL-231 invalid]
#[test]
fn what_is_not_known_is_dashes() {
    let nothing = Coming {
        format: Coming::default().format,
        ..Coming::default()
    };
    let mut flight = on_the_page();
    flight.page(&[VIEW]);
    flight.page(&[WIDE]);
    flight.page(&[SUMS]);
    // Without a place only the time of the leg that is not begun is known.
    flight.at = None;
    flight.step();
    let [two, end] = flight.ahead();
    assert_eq!(two, nothing);
    assert_eq!(seconds(end.enroute), 180.0);
    assert_eq!(
        Coming {
            enroute: None,
            ..end
        },
        nothing
    );
    assert_eq!(flight.tenths()[2..], [Some(120), Some(180)]);
    // It stands.
    flight.at = Some(LatLon::new(0.1, 0.03));
    flight.says.ground_kt = Some(0.0);
    flight.step();
    let still = Coming {
        bearing: Some(90),
        ..nothing
    };
    assert_eq!(flight.ahead(), [still; 2]);
    assert_eq!(flight.tenths()[2..], [Some(120), Some(180)]);
    // The flow is not known.
    flight.says.ground_kt = Some(120.0);
    flight.says.fuel_flow = None;
    flight.step();
    let [two, _] = flight.ahead();
    assert_eq!((two.fuel_gal, two.endurance), (None, None));
    assert_eq!(seconds(two.enroute), 126.0);
}

/// [2: FPL-231]
#[test]
fn the_view_stays_until_the_power_is_gone() {
    let mut flight = on_the_page();
    flight.page(&[VIEW]);
    flight.page(&[WIDE]);
    flight.page(&[SUMS]);
    let is_wide = |flight: &Flight| flight.right().around_plan.columns.is_some();
    // To the map and back.
    flight.page(&[Act::FlightPlan]);
    assert_eq!(flight.right().plan, None);
    flight.page(&[Act::FlightPlan]);
    assert!(is_wide(&flight));
    step(&mut flight, None, NEITHER, &[]);
    step(&mut flight, None, BOTH, &[]);
    flight.goes_on();
    flight.page(&[Act::FlightPlan]);
    assert!(!is_wide(&flight));
}

/// The key asks what the option of the menu asks, for the leg at the cursor.
///
/// [2: FPL-124]
#[test]
fn the_key_activates_the_leg_at_the_cursor() {
    let mut flight = on_the_page();
    assert!(!flight.activates());
    flight.page(&[ACTIVATE]);
    assert_eq!(flight.right().plan.unwrap().window, None);
    // From the active leg to the next one, past the line for another point and the heading.
    flight.page(&[Act::PushFms]);
    while flight.cursor_at() != Some("BBBB") {
        flight.page(&[Act::LargeFms(1)]);
    }
    assert!(flight.activates());
    let asks = |flight: &Flight| flight.right().plan.unwrap().window.is_some();
    // The window for flying direct lies over the page and has the cursor.
    flight.page(&[Act::DirectTo]);
    assert!(!flight.activates());
    flight.page(&[ACTIVATE, Act::DirectTo]);
    assert_eq!((asks(&flight), flight.activates()), (false, true));
    // Taken back the plan is as before.
    flight.page(&[ACTIVATE]);
    assert!(asks(&flight));
    flight.page(&[Act::Clear]);
    assert_eq!((asks(&flight), flight.goal()), (false, "TWO"));
    flight.page(&[ACTIVATE]);
    flight.page(&[Act::Enter]);
    assert_eq!((asks(&flight), flight.goal()), (false, "BBBB"));
    // What is flown cannot be activated.
    flight.step();
    assert!(!flight.activates());
}

impl Flight {
    /// The name of the point at the cursor of the page.
    fn cursor_at(&self) -> Option<&str> {
        let plan = self.right().plan.as_ref()?;
        let line = plan.cursor?.line.checked_sub(plan.above)?;
        match plan.lines.get(line)?.as_ref()? {
            Line::Point(point) => match &point.name.end {
                LegEnd::Point(ident) => Some(ident.as_str()),
                _ => None,
            },
            _ => None,
        }
    }
}
