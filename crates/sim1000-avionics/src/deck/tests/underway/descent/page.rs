// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The altitudes in the list of the active flight plan, and the way down in figures below it.

use core::time::Duration;

use super::super::held::rounds_behind;
use super::counts::{AT, NO_ROLE, procedure};
use super::*;
use crate::leg_name::LegEnd;
use crate::plan_list::{CursorOn, Line};
use crate::vertical_navigation::PointAltitude::{self, Blank, Counts, Expected, Published, Room};
use crate::vertical_navigation::{Until, VerticalProfile};

const OPEN: PointAltitude = Room { is_open: true };
const CLOSED: PointAltitude = Room { is_open: false };
/// The key that begins and ends to lead the crew down.
pub(super) const LEAD: Act = Act::Softkey(7);

/// One that the database or the crew has, and that can be flown.
const fn counts(ft: f64, is_own: bool) -> PointAltitude {
    Counts {
        altitude: Feet(ft),
        is_own,
        is_barred: false,
    }
}

impl Flight {
    pub(super) fn on_the_page(mut self) -> Self {
        self.work_on(Display::MultiFunction, &[Act::FlightPlan]);
        self
    }

    /// What stands beside the end of each leg.
    pub(super) fn altitudes(&self) -> Vec<PointAltitude> {
        let lines = self.right().plan.unwrap().lines;
        let points = lines.into_iter().flatten().filter_map(|line| match line {
            Line::Point(point) => Some(point.altitude),
            _ => None,
        });
        points.collect()
    }

    pub(super) fn figures(&mut self) -> VerticalProfile {
        self.step();
        self.right().around_plan.way_down.unwrap()
    }

    /// Whether the menu of the page has this option, and it can be chosen now.
    pub(super) fn offers(&mut self, option: &str) -> bool {
        self.work_on(Display::MultiFunction, &[Act::Menu]);
        let menu = self.right().menu.unwrap();
        self.work_on(Display::MultiFunction, &[Act::Clear, Act::ClearReleased]);
        let is_it = |it: &crate::menu::MenuOption| it.label == option;
        menu.options().find(is_it).unwrap().is_available
    }

    /// Chooses this option of it.
    pub(super) fn choose_option(&mut self, option: &str) {
        self.work_on(Display::MultiFunction, &[Act::Menu]);
        let menu = self.right().menu.unwrap();
        let available = || menu.options().filter(|option| option.is_available);
        let place = available().position(|it| it.label == option).unwrap();
        let now = available().position(|it| Some(it.label) == menu.chosen());
        let [place, now] = [place, now.unwrap()].map(|place| i8::try_from(place).unwrap());
        let clicks = place.saturating_sub(now);
        self.work_on(Display::MultiFunction, &[Act::SmallFms(clicks), Act::Enter]);
        assert_eq!(self.right().menu, None);
    }

    /// The label of the key that begins and ends it.
    fn lead(&self) -> &'static str {
        self.right().softkeys[6].unwrap().label
    }
}

pub(super) fn near(value: Option<f64>, wanted: f64, within: f64) {
    let value = value.expect("it is not there");
    assert!((value - wanted).abs() < within, "{value} for {wanted}");
}

/// ONE is sixty miles away and to be crossed at 3,000 feet.
///
/// [2: VNV-006] [2: VNV-008] [2: VNV-016] [2: VNV-023]
#[test]
fn an_altitude_of_the_crew_stands_beside_its_point() {
    let mut flight = Flight::new(&[&two_points]);
    flight.activate(1);
    flight.says.altitude_ft = Some(5_000.0);
    let mut flight = flight.on_the_page();
    assert_eq!(flight.altitudes()[..2], [Blank, OPEN]);
    flight.set_altitude(1, at(3_000.0));
    flight.step();
    assert_eq!(flight.altitudes()[1], counts(3_000.0, true));
    flight.set_altitude(1, CrewAltitude::Off);
    flight.step();
    assert_eq!(flight.altitudes()[1], OPEN);
}

/// [2: VNV-003] [2: VNV-004] [2: VNV-005] [2: VNV-011] [2: VNV-016] [2: VNV-022] [2: VNV-023]
#[test]
fn what_the_database_has_counts_until_the_crew_takes_it_away() {
    let between = AltitudeLimit::Between(5_000.0, 7_000.0);
    let flight = procedure(ProcedureKind::Arrival, [Some(between), None], NO_ROLE);
    let mut flight = flight.on_the_page();
    let first = flight.place("FIRST");
    for (altitude, shown) in [
        (CrewAltitude::Published, counts(5_000.0, false)),
        // The crew has confirmed the one that is there.
        (at(5_000.0), counts(5_000.0, false)),
        (at(5_100.0), counts(5_100.0, true)),
        (CrewAltitude::Off, Published(between)),
    ] {
        flight.set_altitude(first, altitude);
        flight.step();
        assert_eq!(flight.altitudes()[first], shown, "{altitude:?}");
    }
}

/// The points of a climb have what the database has, and nothing is worked out for them: 02177-03b#fig-5-57.
///
/// [2: VNV-006] [2: VNV-021] [2: VNV-022]
#[test]
fn nothing_is_worked_out_for_a_climb() {
    let flight = procedure(ProcedureKind::Departure, [AT, None], NO_ROLE);
    let mut flight = flight.on_the_page();
    let (first, last) = (flight.place("FIRST"), flight.place("LAST"));
    let end = flight.place("BBBB");
    flight.set_altitude(end, at(1_000.0));
    flight.step();
    let shown = flight.altitudes();
    let limit = AltitudeLimit::At(5_000.0);
    assert_eq!([shown[first], shown[last]], [Published(limit), OPEN]);
    assert_eq!(shown[end], counts(1_000.0, true));
}

/// Behind the final fix nothing can be entered, and where the approach ends nothing stands: 02177-03b#fig-5-55.
///
/// [2: VNV-006] [2: VNV-009] [2: VNV-022]
#[test]
fn an_approach_is_open_up_to_its_final_fix() {
    use FixRole::{Enroute, Final, Missed, MissedApproachPoint};
    for (roles, altitudes, shown) in [
        (
            [Final, MissedApproachPoint],
            [AT, AT],
            [counts(5_000.0, false), Blank],
        ),
        ([Final, MissedApproachPoint], [None, None], [OPEN, Blank]),
        ([Final, Enroute], [None, None], [OPEN, CLOSED]),
        (
            [Final, Enroute],
            [None, AT],
            [OPEN, Published(AltitudeLimit::At(5_000.0))],
        ),
        ([MissedApproachPoint, Missed], [None, None], [Blank, CLOSED]),
    ] {
        let flight = procedure(ProcedureKind::Approach, altitudes, roles);
        let mut flight = flight.on_the_page();
        flight.step();
        let places = ["FIRST", "LAST"].map(|ident| flight.place(ident));
        let all = flight.altitudes();
        assert_eq!(places.map(|place| all[place]), shown, "{roles:?}");
    }
}

/// Nothing stands beside the rounds of a hold, nor where the crew ends a leg, and the cursor finds no room there:
/// 02177-03b#fig-5-57.
///
/// [2: VNV-006 limit]
#[test]
fn rounds_and_what_the_crew_ends_have_no_altitude() {
    // The crew ends the one, and the other is left at its fix.
    let flight = [Code::Hm, Code::Hf].map(|code| {
        let flight = rounds_behind(&[], code).on_the_page();
        let round = flight.place("DEPA").saturating_add(1);
        assert_eq!(flight.altitudes()[round], Blank, "{code:?}");
        flight
    });
    let [mut flight, _] = flight;
    flight.work_on(Display::MultiFunction, &[Act::PushFms]);
    let mut with_room = Vec::new();
    for _ in 0..8 {
        flight.work_on(Display::MultiFunction, &[Act::LargeFms(1)]);
        let (name, on) = flight.cursor();
        if matches!(on, CursorOn::Altitude(_)) {
            with_room.push(name);
        }
    }
    assert_eq!(with_room, ["DEPA", "DEPB", "ONE", "TWO"]);
    let leg = |code, altitude_ft| ProcedureLeg {
        leg: Leg::coded(
            code,
            &Given {
                course_deg: Some(0.0),
                altitude_ft,
                ..Given::default()
            },
        )
        .unwrap(),
        point: None,
    };
    let legs = [leg(Code::Va, Some(2_000.0)), leg(Code::Vm, None)];
    let departure = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        two_points(plan, numbers)?;
        plan.load(made(ProcedureKind::Departure, "AAAA"), &legs, numbers)
    };
    let mut flight = Flight::new(&[&departure]).on_the_page();
    flight.step();
    assert_eq!(flight.altitudes()[2], Blank);
    // Where a stored plan has a leg to an altitude there is no room for another one: 02177-03b#fig-5-66.
    let legs = flight.deck.navigation().plan().legs();
    let stored = |place: usize| PointAltitude::stored(&legs[place]);
    assert_eq!([stored(1), stored(2)], [Blank, OPEN]);
}

/// From BBBB at 1,000 feet the usual path of 265.3 feet in a mile goes up over 6 and 24 miles. Higher than it is, or
/// than the altitude that is selected, the aircraft does not come. The figures stay while nobody is led down, and
/// behind the aircraft there are none: 02177-03b#fig-5-57.
///
/// [2: VNV-010] [2: VNV-012] [2: VNV-021] [2: VNV-099]
#[test]
fn before_an_altitude_stands_how_high_the_aircraft_will_be() {
    let flight = procedure(ProcedureKind::Arrival, [None; 2], NO_ROLE);
    let mut flight = flight.on_the_page();
    let [first, last, end] = ["FIRST", "LAST", "BBBB"].map(|ident| flight.place(ident));
    flight.set_altitude(end, at(1_000.0));
    flight.says.altitude_ft = Some(5_000.0);
    flight.step();
    let expected = |altitude: PointAltitude| match altitude {
        Expected(ft) => ft.round(),
        other => panic!("{other:?}"),
    };
    let two = |flight: &Flight| {
        let all = flight.altitudes();
        [first, last].map(|place| expected(all[place]))
    };
    assert_eq!(two(&flight), [5_000.0, 2_593.0]);
    flight.work(&[Act::SelectAltitude(3_000)]);
    assert_eq!(two(&flight), [5_000.0, 2_593.0]);
    flight.work(&[Act::SelectAltitude(7_000)]);
    assert_eq!(two(&flight), [7_000.0, 2_593.0]);
    flight.work(&[Act::SelectAltitude(9_000)]);
    assert_eq!(two(&flight), [7_371.0, 2_593.0]);
    flight.work_on(Display::MultiFunction, &[LEAD]);
    assert_eq!(two(&flight), [7_371.0, 2_593.0]);
    flight.set_altitude(end, at(1_500.0));
    flight.step();
    assert_eq!(two(&flight), [7_871.0, 3_093.0]);
    flight.activate(last);
    flight.step();
    assert_eq!(flight.altitudes()[first], CLOSED);
    // Without its altitude nobody knows how high it will be.
    flight.says.altitude_ft = None;
    flight.step();
    assert_eq!(flight.altitudes()[last], OPEN);
}

/// It is higher than the one before it.
///
/// [2: VNV-015] [2: VNV-024]
#[test]
fn an_altitude_that_cannot_be_flown_is_barred() {
    let flight = procedure(ProcedureKind::Arrival, [AT, None], NO_ROLE);
    let mut flight = flight.on_the_page();
    let last = flight.place("LAST");
    for (feet, is_barred) in [(5_001.0, true), (5_000.0, false)] {
        flight.set_altitude(last, at(feet));
        flight.step();
        let shown = Counts {
            altitude: Feet(feet),
            is_own: true,
            is_barred,
        };
        assert_eq!(flight.altitudes()[last], shown);
    }
}

/// Far before the descent the target and the path are there with the time, and what the flight display does not show
/// yet is not.
///
/// [2: VNV-036] [2: VNV-046 normal] [2: VNV-048] [2: VNV-100] [2: FPL-048]
#[test]
fn the_box_tells_the_way_down_in_figures() {
    let mut flight = down().on_the_page();
    let _far = flight.told_at(TOP_NM + 20.0, 5_000.0);
    let far = flight.figures();
    let (name, altitude) = far.target.unwrap();
    assert!(matches!(name.end, LegEnd::Point(ident) if ident.as_str() == "ONE"));
    assert_eq!(altitude, Feet(3_000.0));
    // 265.3 feet in a mile at two miles a minute.
    near(far.path_fpm, -530.6, 0.5);
    near(far.angle_deg, -2.5, 0.001);
    let Until::Top(Some(time)) = far.until else {
        panic!("{far:?}");
    };
    near(Some(time.as_secs_f64()), 600.0, 1.0);
    assert_eq!((far.required_fpm, far.above_ft), (None, None));
    // Half a minute before the top, and a mile behind it.
    let _soon = flight.told_at(TOP_NM + 1.0, 5_000.0);
    let soon = flight.figures();
    near(soon.above_ft, -265.3, 0.5);
    near(soon.required_fpm, -468.5, 1.0);
    let _begun = flight.told_at(TOP_NM - 1.0, 5_000.0);
    let begun = flight.figures();
    near(begun.above_ft, 265.3, 0.5);
    let Until::Bottom(Some(time)) = begun.until else {
        panic!("{begun:?}");
    };
    near(Some(time.as_secs_f64()), (TOP_NM - 1.0) * 30.0, 1.0);
}

/// Where it goes the aircraft cannot follow the path. What it leads to stays.
///
/// [2: VNV-100 failure] [2: VNV-046 invalid]
#[test]
fn off_the_track_the_path_stays_and_the_time_goes() {
    let mut flight = on_the_way_down().on_the_page();
    flight.says.track_deg = Some(180.0);
    let off = flight.figures();
    assert_eq!(off.target.unwrap().1, Feet(3_000.0));
    near(off.angle_deg, -2.5, 0.001);
    assert_eq!(off.until, Until::Bottom(None));
    assert_eq!((off.required_fpm, off.above_ft), (None, None));
    // Nobody knows how fast it goes.
    let mut flight = on_the_way_down().on_the_page();
    flight.says.ground_kt = None;
    let slow = flight.figures();
    assert_eq!(slow.path_fpm, None);
    assert_eq!(slow.until, Until::Bottom(None));
}

/// Too high to come down in time the target alone is left, as on the flight display.
///
/// [2: VNV-046 failure]
#[test]
fn an_altitude_out_of_reach_has_no_path_in_the_box() {
    let mut flight = on_the_way_down().on_the_page();
    let _high = flight.told_at(1.0, 9_000.0);
    let high = flight.figures();
    assert_eq!(high.target.unwrap().1, Feet(3_000.0));
    let left = VerticalProfile {
        target: high.target,
        ..VerticalProfile::default()
    };
    assert_eq!(high, left);
}

/// [2: VNV-037] [2: VNV-038] [2: VNV-039] [2: VNV-044] [2: VNV-045]
#[test]
fn the_softkey_and_the_menu_end_it_and_begin_it_again() {
    let mut flight = on_the_way_down().on_the_page();
    for by_key in [true, false] {
        assert_eq!(flight.lead(), "Cncl VNV");
        assert!(flight.told().path.is_some());
        if by_key {
            flight.work_on(Display::MultiFunction, &[LEAD]);
        } else {
            flight.choose_option("Cancel VNV");
        }
        assert_eq!(flight.lead(), "ENBL VNV");
        assert_eq!(flight.told().path, None);
        assert_eq!(flight.figures(), VerticalProfile::default());
        // It stays so until the crew wants it again.
        flight.now = flight.now.after(Duration::from_secs(600));
        assert_eq!(flight.told().path, None);
        if by_key {
            flight.work_on(Display::MultiFunction, &[LEAD]);
        } else {
            flight.choose_option("Enable VNV");
        }
        assert_eq!(flight.figures().target.unwrap().1, Feet(3_000.0));
    }
}

/// The box belongs to the page of the active plan, and a stored plan keeps no altitude.
///
/// [2: VNV-035]
#[test]
fn a_stored_plan_has_neither_the_box_nor_altitudes() {
    let mut flight = down().on_the_page();
    flight.stored.store(&flight.deck.counted.plan).unwrap();
    let work = |flight: &mut Flight, act| flight.work_on(Display::MultiFunction, &[act]);
    work(&mut flight, Act::SmallFms(1));
    work(&mut flight, Act::SmallFms(1));
    assert_eq!(flight.right().title, "Flight Plan Catalog");
    assert_eq!(flight.right().around_plan.way_down, None);
    for act in [Act::PushFms, Act::Menu] {
        work(&mut flight, act);
    }
    let menu = flight.right().menu.unwrap();
    let labels: Vec<_> = menu.options().map(|option| option.label).collect();
    assert!(!labels.contains(&"Cancel VNV"), "{labels:?}");
}
