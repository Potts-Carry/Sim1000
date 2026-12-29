// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::legs::{Length, Side};
use avionics_base::navdata::AltitudeLimit;
use avionics_plan::{CrewAltitude, Direct};

use super::*;
use crate::flight_plan::{Held, Variation};
use crate::navigation_source::{Course, Leads};
use crate::navigation_status::Leg as Shown;
use crate::softkeys::levels::{Look, Softkey};

fn slot(flight: &Flight, labels: &[&str]) -> (u8, Softkey) {
    let unit = flight.deck.flight_display().unwrap().unit;
    let keys = (1..).zip(unit.shown().softkeys);
    let mut keys = keys.filter_map(|(slot, key)| Some((slot, key?)));
    keys.find(|(_, key)| labels.contains(&key.label)).unwrap()
}

/// The label of the key that holds the plan, how it looks, and its bar.
pub(super) fn key(flight: &Flight) -> (&'static str, Look, Option<bool>) {
    let (_, key) = slot(flight, &["OBS", "SUSP"]);
    (key.label, key.look, key.bar)
}

const OFF: (&str, Look, Option<bool>) = ("OBS", Look::Plain, Some(false));
const NOT_NOW: (&str, Look, Option<bool>) = ("OBS", Look::Subdued, Some(false));
const SELECTS: (&str, Look, Option<bool>) = ("OBS", Look::Plain, Some(true));
const WAITS: (&str, Look, Option<bool>) = ("SUSP", Look::Plain, Some(true));

fn press(flight: &mut Flight, labels: &[&str]) {
    let (slot, _) = slot(flight, labels);
    flight.work(&[Act::Softkey(slot)]);
}

pub(super) fn hold(flight: &mut Flight) {
    press(flight, &["OBS", "SUSP"]);
}

pub(super) fn course(flight: &Flight) -> Course {
    flight
        .deck
        .flight_display()
        .unwrap()
        .unit
        .shown()
        .course
        .measured()
        .unwrap()
}

fn leg(flight: &Flight) -> Option<Shown> {
    let unit = flight.deck.flight_display().unwrap().unit;
    unit.shown().navigation.leg
}

fn ident(name: &str) -> Ident {
    Ident::new(name).unwrap()
}

/// Six miles to the south of ONE on the first leg of this plan, where magnetic north lies ten degrees to the
/// west of true north.
fn to_one(plan: Change<'_>) -> Flight {
    let mut flight = Flight::new(&[plan]);
    flight.deck.set_variation(Variation(|_| Some(-10.0)));
    flight.says.east_deg = Some(-10.0);
    flight.activate(1);
    flight.step();
    flight
}

/// The waypoint stays the goal behind it too, and the needle leads from it there.
///
/// [2: SYS-199] [2: PFD-157 normal] [2: PFD-158] [2: PFD-097] [2: ADD-289]
#[test]
fn a_plan_that_the_crew_has_stopped_stays_at_its_waypoint() {
    let mut flight = to_one(&corner);
    assert_eq!((key(&flight), course(&flight).held), (OFF, None));
    hold(&mut flight);
    let shown = course(&flight);
    assert_eq!((key(&flight), shown.held), (SELECTS, Some(Held::ByCrew)));
    assert_eq!((shown.degrees, shown.leads), (Some(10), Some(Leads::To)));
    assert!(shown.deviation.unwrap().right().abs() < 0.01);
    assert_eq!(leg(&flight), Some(Shown::Selected(10, ident("ONE"))));
    assert!(flight.fly(9.0).is_empty());
    assert_eq!(leg(&flight), Some(Shown::Selected(10, ident("ONE"))));
    assert_eq!(course(&flight).leads, Some(Leads::From));
}

/// The new line is there with the picture of the same step.
///
/// [2: SYS-028] [2: SYS-029] [2: AFC-139]
#[test]
fn the_knob_turns_the_course_through_the_waypoint() {
    let mut flight = to_one(&corner);
    hold(&mut flight);
    // To the east it goes through ONE, six miles to the left.
    flight.work(&[Act::SelectedCourse(90)]);
    let shown = course(&flight);
    assert_eq!(shown.degrees, Some(100));
    assert!((shown.across_nm.unwrap() - 6.0).abs() < 0.02);
    assert_eq!(leg(&flight), Some(Shown::Selected(100, ident("ONE"))));
    flight.work(&[Act::SelectedCourse(-100), Act::SelectedCourse(-1)]);
    assert_eq!(course(&flight).degrees, Some(359));
    flight.work(&[Act::PushCourse]);
    let shown = course(&flight);
    assert_eq!((shown.degrees, shown.leads), (Some(10), Some(Leads::To)));
    assert!(shown.across_nm.unwrap().abs() < 0.02);
    // To the east of ONE the course to it leads to the west.
    flight.at = Some(LatLon::new(0.1, 0.1));
    flight.step();
    flight.work(&[Act::PushCourse]);
    let shown = course(&flight);
    assert_eq!((shown.degrees, shown.leads), (Some(280), Some(Leads::To)));
}

/// The other display has the same knob.
///
/// [2: SYS-028]
#[test]
fn the_knob_of_the_other_display_turns_it_too() {
    let mut flight = to_one(&corner);
    hold(&mut flight);
    let on = Display::MultiFunction;
    let act = Act::SelectedCourse(5);
    flight.now = flight.now.after(STEP);
    let (now, deck) = (flight.now, &mut flight.deck);
    flight.says.hand(flight.at, now, |readings| {
        let handed = HandedOver::new(Events::new().last(), readings);
        deck.step(now, handed, &[Hand { on, act }], &EmptyNavDb)
            .unwrap();
    });
    assert_eq!(course(&flight).degrees, Some(15));
}

/// While the plan goes on by itself the course is its own.
///
/// [2: SYS-028 limit]
#[test]
fn the_knob_does_not_turn_the_course_of_the_plan() {
    let mut flight = to_one(&corner);
    flight.work(&[Act::SelectedCourse(20), Act::PushCourse]);
    let shown = course(&flight);
    assert_eq!((shown.degrees, shown.held), (Some(10), None));
    assert_eq!(
        leg(&flight),
        Some(Shown::Between(ident("AAAA"), ident("ONE")))
    );
}

/// The figure stays, and north is that at ONE from then on, two degrees farther to the west.
///
/// [2: PFD-160]
#[test]
fn the_selected_course_goes_by_the_north_of_the_waypoint() {
    let mut flight = to_one(&corner);
    let there = |at: LatLon| Some(if at.lat_deg > 0.05 { -12.0 } else { -10.0 });
    flight.deck.set_variation(Variation(there));
    hold(&mut flight);
    let shown = course(&flight);
    assert_eq!(shown.degrees, Some(10));
    let across = 6.0 * 2.0_f64.to_radians().sin();
    assert!((shown.across_nm.unwrap().abs() - across).abs() < 0.02);
    // So does the one that leads there straight.
    flight.work(&[Act::PushCourse]);
    let shown = course(&flight);
    assert_eq!(shown.degrees, Some(12));
    assert!(shown.across_nm.unwrap().abs() < 0.02);
}

/// Along the course that the crew has selected, which is that of the plan from then on.
///
/// [2: PFD-161] [2: ADD-289 normal]
#[test]
fn a_plan_that_goes_on_keeps_the_selected_course_to_its_waypoint() {
    let mut flight = to_one(&corner);
    hold(&mut flight);
    // From three miles to the west of the first leg to ONE.
    flight.at = flight.at.map(|at| at.moved(270.0, 3.0));
    flight.step();
    flight.work(&[Act::PushCourse]);
    let selected = course(&flight).degrees;
    assert!(selected.is_some_and(|degrees| (35..=38).contains(&degrees)));
    hold(&mut flight);
    let shown = course(&flight);
    assert_eq!((key(&flight), shown.held), (OFF, None));
    assert_eq!(shown.degrees, selected);
    assert!(shown.across_nm.unwrap().abs() < 0.06);
    assert_eq!(leg(&flight), Some(Shown::Direct(ident("ONE"))));
    assert_eq!(names(&flight.fly(8.0)), ["TWO"]);
}

/// A mile to the right of it the bar moves, and the figure is still the course and not the way to ONE.
///
/// [2: PFD-161] [2: ADD-302]
#[test]
fn beside_the_course_that_the_plan_has_kept_the_figure_stays() {
    let mut flight = to_one(&corner);
    hold(&mut flight);
    hold(&mut flight);
    flight.at = flight.at.map(|at| at.moved(90.0, 1.0));
    flight.step();
    let shown = course(&flight);
    assert_eq!((shown.degrees, shown.leads), (Some(10), Some(Leads::To)));
    assert!((shown.across_nm.unwrap() - 1.0).abs() < 0.01);
}

/// [2: PFD-161 limit]
#[test]
fn a_plan_that_goes_on_behind_its_waypoint_takes_the_next_leg() {
    let mut flight = to_one(&corner);
    hold(&mut flight);
    flight.fly(7.0);
    assert_eq!(flight.goal(), "ONE");
    hold(&mut flight);
    assert_eq!(flight.goal(), "TWO");
    assert_eq!((key(&flight), course(&flight).held), (OFF, None));
}

/// Also when the crew has turned the course there.
///
/// [2: PFD-161 limit]
#[test]
fn a_course_that_was_turned_behind_the_waypoint_is_behind_it_too() {
    let mut flight = to_one(&corner);
    hold(&mut flight);
    flight.fly(7.0);
    flight.work(&[Act::SelectedCourse(1)]);
    assert_eq!(course(&flight).leads, Some(Leads::From));
    hold(&mut flight);
    assert_eq!(flight.goal(), "TWO");
}

/// The turn is that of the plan, on which the compass has the course of the next leg.
#[test]
fn from_a_selected_course_the_plan_turns_onto_the_next_leg() {
    let mut flight = to_one(&corner);
    hold(&mut flight);
    hold(&mut flight);
    let nm = 6.0 - flight.fly_to_the_turn();
    assert!((0.7..0.9).contains(&nm), "{nm}");
    flight.step();
    assert_eq!((flight.goal(), course(&flight).degrees), ("ONE", Some(100)));
}

/// [2: PFD-157 invalid] [2: SYS-199 limit]
#[test]
fn without_a_leg_a_place_or_north_there_is_nothing_to_select() {
    let mut flight = Flight::new(&[&corner]);
    flight.deck.set_variation(Variation(|_| Some(-10.0)));
    flight.says.east_deg = Some(-10.0);
    flight.step();
    assert_eq!(key(&flight), NOT_NOW);
    let is_refused = |flight: &mut Flight| {
        flight.step();
        assert_eq!(key(flight), NOT_NOW);
        hold(flight);
        assert_eq!(course(flight).held, None);
    };
    let mut flight = to_one(&corner);
    let at = flight.at.take();
    is_refused(&mut flight);
    flight.at = at;
    flight.says.east_deg = None;
    is_refused(&mut flight);
    flight.says.east_deg = Some(-10.0);
    flight.deck.set_variation(Variation(|_| None));
    is_refused(&mut flight);
}

/// Another leg that the crew activates is flown as the plan has it.
#[test]
fn a_leg_that_is_activated_is_not_held() {
    let mut flight = to_one(&corner);
    hold(&mut flight);
    flight.activate(2);
    flight.step();
    let shown = course(&flight);
    assert_eq!((key(&flight), shown.held), (OFF, None));
    assert_eq!(
        leg(&flight),
        Some(Shown::Between(ident("ONE"), ident("TWO")))
    );
}

/// One that was taken out of the plan while it was flown to.
///
/// [2: PFD-158]
#[test]
fn the_course_to_a_waypoint_outside_the_plan_can_be_selected() {
    let mut flight = to_one(&corner);
    let plan = &mut flight.deck.counted.plan;
    let id = plan.navigation().plan().legs()[1].id();
    plan.command_at(&PlanCommand::Remove(id), Here { at: flight.at });
    flight.step();
    hold(&mut flight);
    flight.work(&[Act::SelectedCourse(3)]);
    assert_eq!(leg(&flight), Some(Shown::Selected(13, ident("ONE"))));
    assert_eq!(flight.deck.navigation().active_place(), None);
}

/// The crew has given the waypoint an altitude together with the direct course.
#[test]
fn a_selected_course_keeps_the_altitude_of_the_waypoint() {
    let mut flight = to_one(&corner);
    let plan = &mut flight.deck.counted.plan;
    let direct = Direct {
        altitude: CrewAltitude::Own(AltitudeLimit::AtOrAbove(3_000.0)),
        before_nm: 2.0,
        ..Direct::default()
    };
    let leg = plan.navigation().plan().legs()[1].id();
    let here = Here { at: flight.at };
    plan.command_at(&PlanCommand::DirectTo { leg, direct }, here);
    flight.step();
    hold(&mut flight);
    let flown = flight.deck.navigation().active().unwrap().direct().unwrap();
    assert_eq!((flown.altitude, flown.before_nm), (direct.altitude, 2.0));
    assert!(flown.course_deg.is_some());
}

/// Only with the satellites as the source can the crew stop it. Then it stays so with a radio too, whose
/// course the knob turns.
///
/// [2: PFD-157 limit]
#[test]
fn a_radio_as_the_source_has_its_own_course() {
    let mut flight = to_one(&corner);
    press(&mut flight, &["CDI"]);
    assert_eq!(key(&flight), NOT_NOW);
    for _ in 0..2 {
        press(&mut flight, &["CDI"]);
    }
    hold(&mut flight);
    press(&mut flight, &["CDI"]);
    assert_eq!((key(&flight), course(&flight).held), (SELECTS, None));
    flight.work(&[Act::SelectedCourse(-5)]);
    assert_eq!(course(&flight).degrees, Some(355));
    for _ in 0..2 {
        press(&mut flight, &["CDI"]);
    }
    let shown = course(&flight);
    assert_eq!((shown.degrees, shown.held), (Some(10), Some(Held::ByCrew)));
}

/// North over the final approach fix FAF and the missed approach point MAP to MISS, six miles each.
pub(super) fn approaches(plan: &mut Plan<LEGS>, numbers: &mut Numbers) -> Result<(), PlanRefusal> {
    let to = |ident, north, role| ProcedureLeg::to(fix(ident, north), role);
    let legs = [
        to("FAF", 0.1, FixRole::Final),
        to("MAP", 0.2, FixRole::MissedApproachPoint),
        to("MISS", 0.3, FixRole::Missed),
    ];
    plan.set_destination(airport("BBBB", -0.1), numbers)?;
    plan.load(made(ProcedureKind::Approach, "BBBB"), &legs, numbers)
}

/// The final course is not for the crew to select. At its end the plan waits, and goes on with the missed
/// approach when the key is pressed, whatever the source is.
///
/// [2: PFD-163] [2: PFD-164] [2: PRC-089] [2: ADD-290] [2: ADD-291] [2: ADD-292]
#[test]
fn at_the_missed_approach_point_the_plan_waits_for_the_crew() {
    for by_radio in [false, true] {
        let mut flight = to_one(&approaches);
        assert_eq!((flight.goal(), key(&flight)), ("FAF", OFF));
        assert_eq!(names(&flight.fly(8.0)), ["MAP"]);
        assert_eq!(key(&flight), NOT_NOW);
        hold(&mut flight);
        assert_eq!(course(&flight).held, None);
        assert!(flight.fly(5.0).is_empty());
        let shown = course(&flight);
        assert_eq!((key(&flight), shown.held), (WAITS, Some(Held::ByPlan)));
        assert_eq!(shown.leads, Some(Leads::From));
        // It is not the course of the crew that it waits on.
        flight.work(&[Act::SelectedCourse(4), Act::PushCourse]);
        assert_eq!(course(&flight).degrees, Some(10));
        if by_radio {
            press(&mut flight, &["CDI"]);
            assert_eq!(key(&flight), WAITS);
        }
        hold(&mut flight);
        assert_eq!(flight.goal(), "MISS");
        assert_eq!(key(&flight), if by_radio { NOT_NOW } else { OFF });
    }
}

/// North to DEPA and round there, with the inbound course to the north.
pub(super) fn rounds(code: Code) -> Flight {
    rounds_behind(&[], code)
}

/// The same with these waypoints before DEPA.
pub(super) fn rounds_behind(before: &[NavPoint], code: Code) -> Flight {
    let there = fix("DEPA", 0.1);
    let given = Given {
        fix: Some(Fix {
            ident: there.ident,
            at: there.at,
        }),
        course_deg: Some(0.0),
        turn: Some(Side::Right),
        length: Some(Length::Distance(3.0)),
        ..Given::default()
    };
    let round = ProcedureLeg {
        leg: Leg::coded(code, &given).unwrap(),
        point: Some(there.clone()),
    };
    let to = |point| ProcedureLeg::to(point, FixRole::Enroute);
    let mut legs: Vec<_> = before.iter().cloned().map(to).collect();
    legs.extend([to(there), round, to(fix("DEPB", 0.3))]);
    let departure = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        two_points(plan, numbers)?;
        plan.load(made(ProcedureKind::Departure, "AAAA"), &legs, numbers)
    };
    to_one(&departure)
}

/// Its course is not for the crew to select. One that the crew ends is left with the key, at its fix.
///
/// [2: ADD-290] [2: FPL-163]
#[test]
fn a_hold_is_left_with_the_key() {
    let mut once = rounds(Code::Hf);
    once.fly(8.0);
    assert_eq!(once.deck.navigation().active_place(), Some(2));
    assert_eq!(key(&once), NOT_NOW);
    let mut flight = rounds(Code::Hm);
    flight.fly(30.0);
    assert_eq!(flight.deck.navigation().active_place(), Some(2));
    assert_eq!(
        (key(&flight), course(&flight).held),
        (WAITS, Some(Held::ByPlan))
    );
    hold(&mut flight);
    assert_eq!(course(&flight).held, None);
    assert_eq!(names(&flight.fly(11.0)), ["DEPB"]);
}

#[test]
fn a_leg_that_the_crew_ends_is_left_with_the_key() {
    let mut flight = departs(Code::Fm);
    flight.fly(9.0);
    assert_eq!(key(&flight), WAITS);
    hold(&mut flight);
    assert_eq!((flight.goal(), key(&flight).0), ("DEPB", "OBS"));
}

/// It goes on by itself, at an altitude.
#[test]
fn a_leg_that_ends_at_an_altitude_does_not_wait() {
    let mut flight = departs(Code::Fa);
    flight.says.altitude_ft = Some(1_000.0);
    flight.fly(9.0);
    assert_eq!(flight.deck.navigation().waits(), Some(Waits::ForAltitude));
    assert_eq!(key(&flight), NOT_NOW);
}

#[test]
fn obs_course_beyond_waypoint_includes_meridian_convergence() {
    let there = LatLon::new(60.0, 0.0);
    let east = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.set_origin(airport("AAAA", 60.0), numbers)?;
        plan.add(NavPoint::new(ident("ONE"), PointKind::Fix, there), numbers)
    };
    let mut flight = Flight::new(&[&east]);
    flight.deck.set_variation(Variation(|_| Some(0.0)));
    flight.says.east_deg = Some(0.0);
    flight.at = Some(there.moved(270.0, 10.0));
    flight.says.track_deg = Some(90.0);
    flight.activate(1);
    flight.step();
    hold(&mut flight);
    assert_eq!(course(&flight).degrees, Some(90));
    // 50 NM east of 60 N converges by ~1.44 deg.
    flight.at = Some(there.moved(90.0, 50.0));
    flight.step();
    hold(&mut flight);
    let beyond = course(&flight);
    assert_eq!(
        (beyond.held, beyond.leads, beyond.degrees),
        (None, Some(Leads::From), Some(91))
    );
    // 50 NM west of 60 N also uses the great-circle course at the abeam point.
    flight.at = Some(there.moved(270.0, 50.0));
    flight.step();
    let before = course(&flight);
    assert_eq!((before.leads, before.degrees), (Some(Leads::To), Some(89)));
    // Within NEAR_NM, keeps the selected course.
    flight.at = Some(there.moved(90.0, 0.05));
    flight.step();
    assert_eq!(course(&flight).degrees, Some(90));
}
