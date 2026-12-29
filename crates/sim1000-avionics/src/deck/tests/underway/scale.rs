// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The scale that the crew chooses for the course along the plan, and that over an ocean.

use core::cell::Cell;
use core::ops::ControlFlow;

use avionics_base::navdata::{Count, Found, NavDbError};

use super::*;
use crate::flight_plan::Phase;
use crate::navigation_source::Course;
use crate::setup::ScaleChoice;
use crate::setup_page::Field;

/// A database of one airport alone, or of none, or one that does not answer.
pub(super) struct Coast {
    pub(super) airport: Result<Option<LatLon>, NavDbError>,
    /// Whether it covers what lies around.
    pub(super) covers: bool,
    /// One more airport is there that it cannot read.
    leaves_out: bool,
    /// How often it was asked.
    pub(super) asked: Cell<u32>,
}

impl Coast {
    pub(super) const fn at(airport: Result<Option<LatLon>, NavDbError>) -> Self {
        Self {
            airport,
            covers: true,
            leaves_out: false,
            asked: Cell::new(0),
        }
    }
}

impl NavDb for Coast {
    fn nearest(
        &self,
        kind: PointKind,
        _: LatLon,
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        assert_eq!(kind, PointKind::Airport);
        self.asked.set(self.asked.get().wrapping_add(1));
        let mut count = Count::of(most);
        if let Some(at) = self.airport? {
            let ident = Ident::new("CCCC").unwrap();
            // The search is over whether or not more is wanted.
            let _flow = count.give(|| each(&NavPoint::new(ident, kind, at)));
        }
        if !self.covers {
            count.uncovered();
        }
        if self.leaves_out {
            count.leave_out();
        }
        Ok(count.found())
    }
}

/// North along a leg of 60 miles from AAAA, 240 miles before BBBB.
fn north() -> Flight {
    let mut flight = Flight::new(&[&two_points]);
    flight.activate(1);
    flight.says.east_deg = Some(0.0);
    flight
}

/// The course once the aircraft is so many nautical miles to the north of AAAA, a tenth of one to the right.
fn shown(flight: &mut Flight, database: &dyn NavDb, north_nm: f64) -> Course {
    flight.at = Some(LatLon::new(north_nm / 60.0, 0.0).moved(90.0, 0.1));
    flight.now = flight.now.after(STEP);
    let (now, deck, last) = (flight.now, &mut flight.deck, flight.events.last());
    flight.says.hand(flight.at, now, |readings| {
        let handed = HandedOver::new(last, readings);
        deck.step(now, handed, &[], database).unwrap();
    });
    let course = flight.deck.flight_display().unwrap().unit.shown().course;
    course.measured().unwrap()
}

/// The deviation at the second dot, nautical miles.
fn full_nm(course: &Course) -> f64 {
    (course.across_nm.unwrap() / course.deviation.unwrap().right()).abs()
}

fn choose(flight: &mut Flight, scale: ScaleChoice) {
    let mut setup = *flight.deck.setup();
    setup.scale = scale;
    flight.deck.take_setup(setup);
}

const NOWHERE: &dyn NavDb = &EmptyNavDb;
/// Enroute, and near the airport of departure.
const ENROUTE_NM: f64 = 42.0;
const TERMINAL_NM: f64 = 6.0;

/// [2: PFD-128]
#[test]
fn a_chosen_scale_counts_where_that_of_the_phase_would_be_wider() {
    use ScaleChoice::{Automatic, One, ThreeTenths, Two};
    for (north_nm, phase, cases) in [
        (
            ENROUTE_NM,
            Phase::Enroute,
            [
                (Automatic, None, 2.0),
                (Two, None, 2.0),
                (One, Some(1.0), 1.0),
                (ThreeTenths, Some(0.3), 0.3),
            ],
        ),
        (
            TERMINAL_NM,
            Phase::Terminal,
            [
                (Automatic, None, 1.0),
                (Two, None, 1.0),
                (One, None, 1.0),
                (ThreeTenths, Some(0.3), 0.3),
            ],
        ),
    ] {
        let mut flight = north();
        flight.open_setup();
        for (chosen, named, wide) in cases {
            choose(&mut flight, chosen);
            // Another choice counts at once, though a scale changes along the way otherwise.
            let course = shown(&mut flight, NOWHERE, north_nm);
            assert_eq!((course.phase, course.chosen_nm), (Some(phase), named));
            let full = full_nm(&course);
            assert!((full - wide).abs() < 1e-6, "{chosen:?}: {full}");
            assert_eq!(flight.setup_page().moment.scale_nm, Some(wide));
        }
    }
}

/// [2: PFD-127]
#[test]
fn the_page_says_what_is_allowed_and_the_scale_that_there_is() {
    let mut flight = north();
    // The first of them is what is set at first.
    let all = [
        ScaleChoice::Automatic,
        ScaleChoice::Two,
        ScaleChoice::One,
        ScaleChoice::ThreeTenths,
    ];
    assert_eq!(flight.deck.setup().scale, all[0]);
    flight.open_setup();
    flight.go_to(Field::Scale);
    for wanted in &all[1..] {
        flight.set_up(&[Act::SmallFms(1)]);
        let shown = flight.setup_page().setup.scale;
        assert_eq!(shown, *wanted);
        assert_ne!(flight.deck.setup().scale, *wanted);
        flight.set_up(&[Act::Enter]);
        assert_eq!(flight.deck.setup().scale, *wanted);
    }
    choose(&mut flight, ScaleChoice::Automatic);
    // While it goes over from one phase to the next the page tells it as it is.
    let mut scale = |north_nm| {
        shown(&mut flight, NOWHERE, north_nm);
        flight.setup_page().moment.scale_nm.unwrap()
    };
    assert_eq!(scale(20.0), 1.0);
    assert_eq!(scale(29.9), 1.0);
    let half = (scale(30.2), scale(30.4)).1;
    assert!((1.4..1.6).contains(&half), "{half}");
    assert_eq!(scale(40.0), 2.0);
}

/// Without a leg there is no course, and the page says how wide one would be.
#[test]
fn without_a_leg_the_scale_is_that_of_a_flight_enroute() {
    let mut flight = Flight::new(&[]);
    flight.open_setup();
    assert_eq!(flight.setup_page().moment.scale_nm, Some(2.0));
    choose(&mut flight, ScaleChoice::One);
    flight.step();
    assert_eq!(flight.setup_page().moment.scale_nm, Some(1.0));
}

/// [2: PFD-129]
#[test]
fn a_choice_that_is_not_confirmed_is_taken_back_by_the_knob_or_the_key() {
    for back in [&[Act::PushFms][..], &[Act::Clear, Act::ClearReleased]] {
        let mut flight = north();
        flight.open_setup();
        flight.go_to(Field::Scale);
        flight.set_up(&[Act::SmallFms(2)]);
        assert_eq!(flight.setup_page().setup.scale, ScaleChoice::One);
        flight.set_up(back);
        assert_eq!(flight.setup_page().setup.scale, ScaleChoice::Automatic);
        assert_eq!(flight.deck.setup().scale, ScaleChoice::Automatic);
        let course = shown(&mut flight, NOWHERE, ENROUTE_NM);
        assert_eq!(course.chosen_nm, None);
    }
}

/// [2: PFD-136] [2: PFD-136 limit] [2: PFD-145]
#[test]
fn a_flight_is_oceanic_where_no_airport_is_within_two_hundred_miles() {
    let far = |nm: f64| LatLon::new(1.5, 0.0).moved(90.0, nm);
    for (airport, phase, wide) in [
        (Some(far(199.0)), Phase::Enroute, 2.0),
        (Some(far(202.0)), Phase::Oceanic, 4.0),
        (None, Phase::Oceanic, 4.0),
    ] {
        let mut flight = north();
        let database = Coast::at(Ok(airport));
        let course = shown(&mut flight, &database, 90.0);
        assert_eq!(course.phase, Some(phase), "{airport:?}");
        assert!((full_nm(&course) - wide).abs() < 1e-6, "{airport:?}");
        // Neither at the departure nor before the end.
        for north_nm in [10.0, 220.0] {
            let course = shown(&mut flight, &database, north_nm);
            assert_eq!(course.phase, Some(Phase::Terminal), "{north_nm}");
        }
    }
}

/// [2: PFD-136 invalid] [2: PFD-272 invalid]
#[test]
fn a_database_that_does_not_know_makes_no_ocean() {
    let partly = Coast {
        covers: false,
        ..Coast::at(Ok(None))
    };
    let damaged = Coast {
        leaves_out: true,
        ..Coast::at(Ok(None))
    };
    for database in [
        partly,
        damaged,
        Coast::at(Err(NavDbError::Missing)),
        Coast::at(Err(NavDbError::Unreadable)),
        Coast::at(Err(NavDbError::NotCovered)),
    ] {
        let mut flight = north();
        let course = shown(&mut flight, &database, 90.0);
        assert_eq!(course.phase, Some(Phase::Enroute));
        assert_eq!(database.asked.get(), 1);
    }
}

/// That the crew's scale counts over an ocean as it does over land is assumed.
///
/// [2: PFD-273]
#[test]
fn over_an_ocean_every_chosen_scale_is_narrower() {
    let mut flight = north();
    let database = Coast::at(Ok(None));
    for (chosen, wide) in [
        (ScaleChoice::Two, 2.0),
        (ScaleChoice::One, 1.0),
        (ScaleChoice::ThreeTenths, 0.3),
    ] {
        choose(&mut flight, chosen);
        let course = shown(&mut flight, &database, 90.0);
        assert_eq!(course.chosen_nm, Some(wide));
        assert!((full_nm(&course) - wide).abs() < 1e-6);
    }
}

#[test]
fn the_airports_are_looked_for_once_in_a_mile_and_only_between_the_ends() {
    let mut flight = north();
    let database = Coast::at(Ok(None));
    for step in 0..50 {
        shown(&mut flight, &database, 90.0 + f64::from(step) * 0.05);
    }
    assert_eq!(database.asked.get(), 3);
    shown(&mut flight, &database, 10.0);
    shown(&mut flight, &database, 15.0);
    assert_eq!(database.asked.get(), 3);
}
