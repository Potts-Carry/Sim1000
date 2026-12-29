// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Turns behind legs that are not simply straight ones between two points.

use super::*;

/// What the crew was told of the turn at the end of the second leg.
pub(super) struct Told {
    /// What follows, and onto which figure. None: nothing was said.
    pub(super) says: Option<(Follows, u16)>,
    /// How long it was counted down, and how long it was there at once, seconds.
    pub(super) before_s: f64,
    pub(super) at_once_s: f64,
    /// The arrow turned over while the next leg was flown.
    pub(super) turned_over: bool,
}

/// Flies the second leg to its end and half a minute of the third.
pub(super) fn told_of_the_end(flight: &mut Flight) -> Told {
    let place = |flight: &Flight| flight.deck.navigation().active_place();
    while place(flight) != Some(2) {
        flight.fly(STEP_NM / 2.0);
    }
    let mut told = Told {
        says: None,
        before_s: 0.0,
        at_once_s: 0.0,
        turned_over: false,
    };
    let mut flown_nm = 0.0;
    while place(flight) == Some(2) {
        flight.fly(STEP_NM / 2.0);
        flown_nm += STEP_NM;
        assert!(flown_nm < 40.0);
        let Some((follows, degrees, seconds)) = flight.is_told() else {
            continue;
        };
        let says = Some((follows, degrees));
        assert!(told.says.is_none() || told.says == says, "{says:?}");
        told.says = says;
        *match seconds {
            Some(_) => &mut told.before_s,
            None => &mut told.at_once_s,
        } += STEP_NM / SECOND_NM;
    }
    assert_eq!(place(flight), Some(3));
    for _ in 0..200 {
        told.turned_over |= held::course(flight).leads == Some(Leads::From);
        flight.fly(STEP_NM / 2.0);
    }
    told
}

/// A point so far from DEPA.
fn off(ident: &str, course_deg: f64, nm: f64) -> NavPoint {
    NavPoint {
        at: LatLon::new(0.1, 0.0).moved(course_deg, nm),
        ..fix(ident, 0.0)
    }
}

/// To the right round a point three miles to the east of DEPA, as far as north of it. The leg behind it goes on to the
/// right too, round another centre: what is flown of the arc is no part of that turn.
///
/// [2: MAP-244] [2: ADD-297 normal]
#[test]
fn an_arc_is_no_part_of_the_turn_behind_it() {
    let centre = LatLon::new(0.1, 0.0).moved(90.0, 3.0);
    let top = NavPoint {
        at: centre.moved(0.0, 3.0),
        ..fix("DEPB", 0.0)
    };
    let end = NavPoint {
        at: top.at.moved(150.0, 10.0),
        ..fix("DEPC", 0.0)
    };
    for code in [Code::Rf, Code::Af] {
        let given = Given {
            fix: Some(Fix {
                ident: top.ident,
                at: top.at,
            }),
            turn: Some(Side::Right),
            centre: Some(centre),
            station: Some(centre),
            ..Given::default()
        };
        let arc = ProcedureLeg {
            leg: Leg::coded(code, &given).unwrap(),
            point: Some(top.clone()),
        };
        let next = ProcedureLeg::to(end.clone(), FixRole::Enroute);
        let told = told_of_the_end(&mut turns_at([arc, next]));
        assert_eq!(told.says, Some((RIGHT, 160)), "{code:?}");
        assert!((9.0..=11.0).contains(&told.before_s), "{code:?}");
    }
}

/// The published way round is the long one here.
///
/// [2: ADD-297 normal] [2: ANN-266 normal]
#[test]
fn a_turn_goes_to_the_side_that_is_published() {
    let there = off("DEPB", 0.0, 6.0);
    let end = NavPoint {
        at: there.at.moved(100.0, 10.0),
        ..fix("DEPC", 0.0)
    };
    for side in [Side::Left, Side::Right] {
        let mut next = along(Code::Cf, end.clone(), 100.0);
        next.leg.turn = Some(side);
        let first = ProcedureLeg::to(there.clone(), FixRole::Enroute);
        let told = told_of_the_end(&mut turns_at([first, next]));
        assert_eq!(told.says, Some((Follows::Turn(side), 110)));
        assert!((9.0..=11.0).contains(&told.before_s), "{}", told.before_s);
    }
}

/// The turn begins over the point then, and no sooner.
///
/// [2: ADD-297 limit] [2: PFD-294 limit]
#[test]
fn a_point_that_is_flown_over_is_not_cut() {
    let there = off("DEPB", 0.0, 6.0);
    let end = NavPoint {
        at: there.at.moved(60.0, 10.0),
        ..fix("DEPC", 0.0)
    };
    for overfly in [false, true] {
        let mut first = ProcedureLeg::to(there.clone(), FixRole::Enroute);
        first.leg.overfly = overfly;
        let next = ProcedureLeg::to(end.clone(), FixRole::Enroute);
        let told = told_of_the_end(&mut turns_at([first, next]));
        assert_eq!(told.says, Some((RIGHT, 70)));
        assert!((9.0..=11.0).contains(&told.before_s), "{}", told.before_s);
        assert_eq!(told.turned_over, !overfly);
        assert_eq!(told.at_once_s < 1.0, overfly, "{}", told.at_once_s);
    }
}

/// Its barb is no turn at the point where it begins.
///
/// [2: MAP-244 normal]
#[test]
fn no_turn_is_told_before_a_procedure_turn() {
    let there = off("DEPB", 0.0, 6.0);
    let first = ProcedureLeg::to(there.clone(), FixRole::Enroute);
    let barb = along(Code::Pi, there, 45.0);
    let told = told_of_the_end(&mut turns_at([first, barb]));
    assert_eq!(told.says, None);
}

/// The line of the next leg is so near that it is met while the aircraft still turns onto this one. The turn back is
/// another turn then, round another centre.
///
/// [2: MAP-244 limit]
#[test]
fn a_turn_that_breaks_off_another_is_not_told_too_early() {
    let beyond = NavPoint {
        at: LatLon::new(0.5, 0.012),
        ..fix("DEPB", 0.5)
    };
    let mut flight = turns_at([
        along(Code::Ci, fix("DEPA", 0.1), 90.0),
        along(Code::Cf, beyond, 0.0),
    ]);
    let told = told_of_the_end(&mut flight);
    assert_eq!(told.says, Some((Follows::Turn(Side::Left), 10)));
    assert!(told.at_once_s < 1.0, "{} {}", told.at_once_s, told.before_s);
}
