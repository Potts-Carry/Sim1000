// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The way down along the plan: when the crew is told of it, and when there is none.
//!
//! At 120 knots the aircraft flies two miles in a minute, and the usual path goes down 265.3 feet in each. From
//! 5,000 feet it comes down to 3,000 over 7.54 miles, so that the descent begins so far before ONE.

mod along;
mod by_hand;
mod counts;
mod direct;
mod entered;
mod goes;
mod messages;
mod on_map;
mod page;
mod recorded;

use avionics_base::navdata::AltitudeLimit;
use avionics_plan::{CrewAltitude, Direct};

use super::*;
use crate::altitude_entry::CrossingAltitude::{self, Feet};
use crate::vertical_navigation::VerticalPath;
use crate::voices::Saying;

/// How far before ONE the usual path to 3,000 feet leaves 5,000.
const TOP_NM: f64 = 7.539;
/// So far the aircraft flies in a second.
const SECOND_NM: f64 = 1.0 / 30.0;

/// What the crew sees and hears after a step.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Told {
    path: Option<VerticalPath>,
    /// The box at the top says that the descent begins within a minute.
    is_soon: bool,
    says: Option<Saying>,
}

impl Told {
    const NOTHING: Self = Self {
        path: None,
        is_soon: false,
        says: None,
    };
}

impl Flight {
    /// The crew sets the altitude at the end of the leg at this place.
    fn set_altitude(&mut self, place: usize, altitude: CrewAltitude) {
        let plan = &mut self.deck.counted.plan;
        let leg = plan.navigation().plan().legs()[place].id();
        let here = Here { at: self.at };
        plan.command_at(&PlanCommand::SetAltitude { leg, altitude }, here);
    }

    /// Takes a step so many miles before ONE at this altitude.
    fn told_at(&mut self, nm: f64, feet: f64) -> Told {
        self.at = Some(LatLon::new(1.0, 0.0).moved(180.0, nm));
        self.says.altitude_ft = Some(feet);
        self.told()
    }

    /// Takes a step where the aircraft is.
    fn told(&mut self) -> Told {
        self.step();
        let shown = self.deck.flight_display().unwrap().unit.shown();
        Told {
            path: shown.navigation.way_down,
            is_soon: shown.navigation.begins_descent,
            says: self.deck.sounds().says,
        }
    }
}

const fn at(feet: f64) -> CrewAltitude {
    CrewAltitude::Own(AltitudeLimit::At(feet))
}

/// On the way to ONE, which is to be crossed at 3,000 feet.
fn down() -> Flight {
    let mut flight = Flight::new(&[&two_points]);
    flight.activate(1);
    flight.set_altitude(1, at(3_000.0));
    flight
}

/// The same while the descent is under way, a mile behind its beginning.
fn on_the_way_down() -> Flight {
    let mut flight = down();
    let _soon = flight.told_at(TOP_NM + 1.0, 5_000.0);
    assert_eq!(
        flight.told_at(TOP_NM - 1.0, 4_735.0).path.unwrap().target,
        Feet(3_000.0)
    );
    flight
}

/// Everything appears at once, and the voice speaks once.
///
/// [2: PFD-078 normal] [2: PFD-058 normal] [2: PFD-059 normal] [2: ANN-049 normal] [2: AFC-163] [2: VNV-001]
#[test]
fn a_minute_before_the_descent_the_crew_is_told_of_it() {
    let mut flight = down();
    let minute = TOP_NM + 2.0;
    assert_eq!(flight.told_at(minute + SECOND_NM, 5_000.0), Told::NOTHING);
    let told = flight.told_at(minute - SECOND_NM, 5_000.0);
    assert!(told.is_soon);
    assert_eq!(told.says, Some(Saying::VerticalTrack));
    let path = told.path.unwrap();
    assert_eq!(path.target, Feet(3_000.0));
    // The path is drawn on upward: two miles and a little before its top it is 522 feet above the aircraft.
    let line = path.line.unwrap();
    assert!((line.above - 0.522).abs() < 0.001, "{line:?}");
    // From 9.51 miles it is 2,000 feet in 285 seconds.
    assert!((line.required_fpm.unwrap() + 420.9).abs() < 1.0, "{line:?}");
    let next = flight.told();
    assert_eq!(
        (next.path, next.is_soon, next.says),
        (Some(path), true, None)
    );
}

/// [2: PFD-059] [2: PFD-298]
#[test]
fn the_word_goes_when_the_descent_begins_and_the_path_stays() {
    let mut flight = down();
    assert!(flight.told_at(TOP_NM + 1.0, 5_000.0).is_soon);
    assert!(flight.told_at(TOP_NM + 0.01, 5_000.0).is_soon);
    let begun = flight.told_at(TOP_NM - 0.01, 5_000.0);
    assert!(!begun.is_soon && begun.says.is_none());
    assert!(begun.path.unwrap().line.unwrap().above.abs() < 0.01);
    // Half way down on the path.
    let line = flight
        .told_at(TOP_NM / 2.0, 4_000.0)
        .path
        .unwrap()
        .line
        .unwrap();
    assert!(line.above.abs() < 0.001, "{line:?}");
    assert!((line.required_fpm.unwrap() + 530.6).abs() < 1.0, "{line:?}");
    // The second dot is a thousand feet.
    let line = flight
        .told_at(TOP_NM / 2.0, 5_000.0)
        .path
        .unwrap()
        .line
        .unwrap();
    assert!((line.above + 1.0).abs() < 0.001, "{line:?}");
}

/// The aircraft trembles around the place where the minute begins, and then it is well before it again.
///
/// [2: PFD-298 limit] [2: PFD-079 normal]
#[test]
fn what_the_crew_was_told_is_taken_back_ten_seconds_later() {
    let mut flight = down();
    let seconds = |seconds: f64| TOP_NM + seconds * SECOND_NM;
    assert_eq!(
        flight.told_at(seconds(59.0), 5_000.0).says,
        Some(Saying::VerticalTrack)
    );
    for more in [61.0, 59.0, 69.0, 59.0] {
        let told = flight.told_at(seconds(more), 5_000.0);
        assert!(told.is_soon && told.path.is_some(), "{more}");
        assert_eq!(told.says, None, "{more}");
    }
    assert_eq!(flight.told_at(seconds(71.0), 5_000.0), Told::NOTHING);
    assert_eq!(flight.told_at(seconds(69.0), 5_000.0), Told::NOTHING);
    assert_eq!(
        flight.told_at(seconds(59.0), 5_000.0).says,
        Some(Saying::VerticalTrack)
    );
}

/// An aircraft that is there already hears nothing, and sees no path that is over in seconds.
///
/// [2: PFD-298 limit]
#[test]
fn a_descent_of_hardly_anything_is_not_told() {
    for (above, is_told) in [(-100.0, false), (0.0, false), (100.0, false), (101.0, true)] {
        let mut flight = down();
        let mut was_told = false;
        for nm in [5.0, 2.0, 1.0, 0.3, 0.1, 0.01] {
            was_told |= flight.told_at(nm, 3_000.0 + above) != Told::NOTHING;
        }
        assert_eq!(was_told, is_told, "{above}");
    }
}

/// Behind the first altitude the second one counts, and its path begins far ahead.
///
/// [2: VNV-045] [2: PFD-079] [2: ANN-049 limit]
#[test]
fn each_altitude_is_told_for_itself() {
    let mut flight = down();
    flight.set_altitude(2, at(1_000.0));
    assert_eq!(
        flight.told_at(TOP_NM + 1.0, 5_000.0).says,
        Some(Saying::VerticalTrack)
    );
    let path = flight.told_at(0.05, 3_000.0).path.unwrap();
    assert_eq!(path.target, Feet(3_000.0));
    // The leg to TWO becomes the active one there.
    let _over = flight.told_at(-0.05, 3_000.0);
    assert_eq!(flight.goal(), "TWO");
    assert_eq!(flight.told_at(-1.0, 3_000.0), Told::NOTHING);
    let told = flight.told_at(TOP_NM + 1.0 - 60.0, 3_000.0);
    assert_eq!(told.path.unwrap().target, Feet(1_000.0));
    assert_eq!(
        (told.is_soon, told.says),
        (true, Some(Saying::VerticalTrack))
    );
}

/// Both voices are asked for in the same step. Basis of what is done then: assumed.
///
/// [2: PFD-298]
#[test]
fn the_voice_of_the_minimum_altitude_goes_first() {
    let mut flight = down();
    flight.says.altitude_ft = Some(5_300.0);
    flight.work(&[
        Act::Softkey(10),
        Act::LargeFms(8),
        Act::SmallFms(1),
        Act::Enter,
        Act::SmallFms(120),
        Act::SmallFms(120),
        Act::SmallFms(120),
        Act::SmallFms(120),
        Act::SmallFms(20),
    ]);
    let _above = flight.told_at(50.0, 5_300.0);
    let both = flight.told_at(TOP_NM + 1.0, 4_999.0);
    assert_eq!((both.is_soon, both.says), (true, Some(Saying::Minimums)));
    assert_eq!(flight.told().says, Some(Saying::VerticalTrack));
    assert_eq!(flight.told().says, None);
}
