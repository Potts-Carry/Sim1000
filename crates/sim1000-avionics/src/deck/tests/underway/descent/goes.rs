// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! When there is no way down to follow.

use super::super::altitude_without_pfd::{BOTH, DARK, NEITHER, OTHER_DARK, step};
use super::*;
use crate::navigation_source::Source;

/// Nobody sees or hears anything of it.
fn is_gone(flight: &mut Flight) -> bool {
    flight.told() == Told::NOTHING
}

/// The crew sets a higher altitude, so that the descent begins later.
///
/// [2: PFD-079]
#[test]
fn a_plan_that_goes_down_later_takes_it_away() {
    let mut flight = down();
    assert!(flight.told_at(TOP_NM + 1.0, 5_000.0).path.is_some());
    flight.set_altitude(1, at(4_500.0));
    assert!(is_gone(&mut flight));
}

/// [2: PFD-080]
#[test]
fn the_crew_does_not_want_it() {
    let mut flight = on_the_way_down();
    flight.deck.counted.vertical.turn(false);
    assert!(is_gone(&mut flight));
    flight.deck.counted.vertical.turn(true);
    assert_eq!(flight.told().path.unwrap().target, Feet(3_000.0));
    // Cancelled before, the voice is silent too.
    let mut flight = down();
    flight.deck.counted.vertical.turn(false);
    assert_eq!(flight.told_at(TOP_NM + 1.0, 5_000.0), Told::NOTHING);
}

/// A leg that the crew ends lies between the aircraft and the altitude. Behind it the way is known again.
///
/// [2: PFD-081]
#[test]
fn a_leg_of_no_known_length_is_before_it() {
    let mut flight = departs(Code::Fm);
    flight.says.altitude_ft = Some(5_000.0);
    flight.set_altitude(3, at(3_000.0));
    flight.at = Some(LatLon::new(0.7, 0.0));
    for (place, is_there) in [(1, false), (2, false), (3, true)] {
        flight.activate(place);
        assert_eq!(flight.told().path.is_some(), is_there, "{place}");
    }
}

/// [2: PFD-082 limit]
#[test]
fn the_aircraft_is_lower_than_the_altitude() {
    let mut flight = on_the_way_down();
    for (below, is_there) in [(249.0, true), (251.0, false), (249.0, true)] {
        let told = flight.told_at(1.0, 3_000.0 - below);
        assert_eq!(told.path.is_some(), is_there, "{below}");
        // It needs no climb.
        let fpm = told
            .path
            .map(|path| path.line.unwrap().required_fpm.unwrap());
        assert!(fpm.is_none_or(|fpm| fpm == 0.0), "{fpm:?}");
    }
}

/// [2: PFD-083 limit]
#[test]
fn the_aircraft_is_beside_its_course_or_goes_another_way() {
    let mut flight = on_the_way_down();
    let there = flight.at.unwrap();
    for side in [90.0, 270.0] {
        for (nm, is_there) in [(9.9, true), (10.1, false), (9.9, true)] {
            flight.at = Some(there.moved(side, nm));
            assert_eq!(flight.told().path.is_some(), is_there, "{side} {nm}");
        }
    }
    flight.at = Some(there);
    for (track_deg, is_there) in [(89.0, true), (91.0, false), (269.0, false), (271.0, true)] {
        flight.says.track_deg = Some(track_deg);
        let told = flight.told();
        assert_eq!(told.path.is_some(), is_there, "{track_deg}");
        assert_eq!(told.says, None);
    }
}

/// The altitude stays, and nothing leads there.
///
/// [2: PFD-084]
#[test]
fn an_altitude_that_cannot_be_reached_stands_alone() {
    let mut flight = down();
    let told = flight.told_at(2.0, 10_000.0);
    let path = told.path.unwrap();
    assert_eq!((path.target, path.line), (Feet(3_000.0), None));
    assert_eq!((told.is_soon, told.says), (false, None));
}

/// [2: PFD-162 normal] [2: VNV-042]
#[test]
fn a_plan_that_stands_still_leads_nowhere() {
    let mut flight = on_the_way_down();
    flight.deck.set_variation(Variation(|_| Some(0.0)));
    flight.says.east_deg = Some(0.0);
    assert!(flight.told().path.is_some());
    flight.deck.counted.plan.press();
    assert_eq!(flight.deck.navigation().waits(), Some(Waits::Stopped));
    assert!(is_gone(&mut flight));
    flight.deck.counted.plan.press();
    assert!(flight.told().path.is_some());
}

/// Without a place, a direction or an altitude there is nothing, and with them it is there again. The voice does not
/// say it twice.
///
/// [2: PFD-059 invalid] [2: PFD-058 invalid] [2: PFD-078 failure]
#[test]
fn it_needs_the_place_the_direction_and_the_altitude() {
    let mut flight = down();
    assert!(flight.told_at(TOP_NM + 1.0, 5_000.0).is_soon);
    let (says, at) = (flight.says, flight.at);
    let losses: [fn(&mut Flight); 3] = [
        |flight| flight.at = None,
        |flight| flight.says.track_deg = None,
        |flight| flight.says.altitude_ft = None,
    ];
    for loses in losses {
        loses(&mut flight);
        assert!(is_gone(&mut flight));
        (flight.says, flight.at) = (says, at);
        let told = flight.told();
        assert!(told.is_soon && told.path.is_some());
        assert_eq!(told.says, None);
    }
}

/// [2: PFD-059 failure]
#[test]
fn a_place_that_is_only_reckoned_leads_nowhere() {
    let mut flight = on_the_way_down();
    flight.says.mach = Some(0.2);
    flight.says.nose_deg = Some(0.0);
    flight.says.east_deg = Some(0.0);
    flight.deck.set_variation(Variation(|_| Some(0.0)));
    assert!(flight.told().path.is_some());
    flight.at = None;
    flight.says.track_deg = None;
    flight.says.ground_kt = None;
    for _ in 0..500 {
        assert_eq!(flight.told(), Told::NOTHING);
    }
    assert!(flight.deck.is_reckoning());
}

/// While one display stands in for the other the crew is led down to no altitude but that at the end of a direct
/// course.
///
/// [2: VNV-040]
#[test]
fn in_reversion_only_a_direct_course_leads_down() {
    let mut flight = on_the_way_down();
    flight.work(&[Act::DisplayBackup]);
    assert!(is_gone(&mut flight));
    let here = Here { at: flight.at };
    let plan = &mut flight.deck.counted.plan;
    let leg = plan.navigation().plan().legs()[1].id();
    let direct = Direct {
        altitude: at(3_000.0),
        ..Direct::default()
    };
    plan.command_at(&PlanCommand::DirectTo { leg, direct }, here);
    assert_eq!(flight.told().path.unwrap().target, Feet(3_000.0));
}

/// [2: VNV-095]
#[test]
fn new_power_leads_down_again_and_a_new_flight_does_not() {
    let mut flight = on_the_way_down();
    flight.deck.counted.vertical.turn(false);
    flight.deck.new_flight();
    assert!(!flight.deck.counted.vertical.is_on());
    flight.deck.counted.lose_power();
    assert!(flight.deck.counted.vertical.is_on());
}

/// [2: VNV-095 failure]
#[test]
fn one_dark_display_leaves_it_as_the_crew_has_set_it() {
    for on in [true, false] {
        for dark in [DARK, OTHER_DARK] {
            let mut flight = down();
            step(&mut flight, Some(5_000.0), BOTH, &[]);
            flight.deck.counted.vertical.turn(on);
            for power in [dark, BOTH] {
                step(&mut flight, Some(5_000.0), power, &[]);
                assert_eq!(flight.deck.counted.vertical.is_on(), on, "{power:?}");
            }
            step(&mut flight, Some(5_000.0), NEITHER, &[]);
            assert!(flight.deck.counted.vertical.is_on());
        }
    }
}

/// [2: VNV-112]
#[test]
fn the_plan_leads_down_beside_the_course_of_a_radio() {
    let mut flight = on_the_way_down();
    let path = flight.told().path;
    assert!(path.is_some());
    for source in [true, true, false] {
        let shown = flight.deck.flight_display().unwrap().unit.shown();
        let mut keys = shown.softkeys.into_iter().zip(1..);
        let key = keys.find(|(key, _)| key.is_some_and(|key| key.label == "CDI"));
        flight.work(&[Act::Softkey(key.unwrap().1)]);
        let by_radio = flight.deck.counted.instruments.source() != Source::Satellites;
        assert_eq!((by_radio, flight.told().path), (source, path));
    }
}
