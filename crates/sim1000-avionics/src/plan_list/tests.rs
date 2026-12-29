// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::format;
use std::string::String;
use std::vec::Vec;

use avionics_base::earth::LatLon;
use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{Attitude, Message, Range, Reading, UnitKind};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::STEP;
use avionics_plan::PlanCommand;

use super::*;
use crate::deck::{Deck, Hand};
use crate::flight_plan::FlightPlan;
use crate::flight_plan::tests::with_a_runway;
use crate::softkeys::Display;
use crate::unit::Act;

/// The plan from AAAA over ONE and TWO to BBBB, whose legs are 60, 60 and 120 miles long to the north.
/// Magnetic north lies 10 degrees to the east at the equator, and one more for each to the north.
fn flying(place: Option<usize>) -> FlightPlan {
    let mut plan = FlightPlan::default();
    plan.variation = Variation(|at| Some(10.0 + at.lat_deg));
    plan.change(&crate::flight_plan::tests::two_points).unwrap();
    if let Some(place) = place {
        let id = plan.navigation().plan().legs()[place].id();
        plan.command(&PlanCommand::Activate(id));
    }
    plan
}

/// The aircraft half a degree north of the equator, on the way from AAAA to ONE.
const HERE: Here = Here {
    at: Some(LatLon {
        lat_deg: 0.5,
        lon_deg: 0.0,
    }),
};

fn list<const LINES: usize>(plan: &FlightPlan) -> PlanList<LINES> {
    PlanList::of(plan, North::Magnetic, Placed::Measured(HERE), None, false)
}

/// The lines as somebody would read them.
fn read<const LINES: usize>(list: &PlanList<LINES>) -> Vec<String> {
    let line = |line: &Line| match line {
        Line::Heading {
            name,
            airport,
            runway,
        } => {
            let more = [airport, runway].into_iter().flatten();
            more.fold(String::from(*name), |all, one| {
                format!("{all} {}", one.as_str())
            })
        }
        Line::Enroute => String::from("Enroute"),
        Line::Procedure(kind) => format!("{kind:?}"),
        Line::Room => String::from("room"),
        Line::Point(point) => {
            let ident = point.name.ident().unwrap();
            let miles = point.distance_nm.and_then(Placed::measured);
            let miles = miles.map_or(0.0, f64::round);
            format!(
                "{} {:?} {:?} {miles}",
                ident.as_str(),
                point.stands,
                point.course
            )
        }
    };
    list.lines.iter().flatten().map(line).collect()
}

/// [2: FPL-049]
#[test]
fn an_empty_plan_has_its_three_parts_with_room_in_each() {
    let list = list::<10>(&FlightPlan::default());
    let expected = ["Origin", "room", "Enroute", "room", "Destination", "room"];
    assert_eq!(read(&list), expected);
    assert_eq!(list.name.ends, [None, None]);
    assert_eq!((list.above, list.all, list.active), (0, 6, None));
}

/// [2: FPL-046] [2: FPL-052]
#[test]
fn the_points_stand_below_the_headings_of_their_parts() {
    let list = list::<10>(&flying(None));
    let expected = [
        "Origin AAAA",
        "AAAA First None 0",
        "Enroute",
        "ONE Ahead Some(350) 60",
        "TWO Ahead Some(349) 60",
        "room",
        "Destination BBBB",
        "BBBB Ahead Some(348) 120",
    ];
    assert_eq!(read(&list), expected);
    let ends = list.name.ends.map(|end| end.unwrap());
    assert_eq!(ends.each_ref().map(|end| end.as_str()), ["AAAA", "BBBB"]);
    assert_eq!(list.all, 8);
}

/// [2: FPL-052]
#[test]
fn a_runway_stands_in_the_heading_and_is_the_point_below_it() {
    let mut plan = FlightPlan::default();
    plan.change(&with_a_runway).unwrap();
    let read = read(&list::<10>(&plan));
    assert_eq!(read[..2], ["Origin AAAA RW01", "RW01 First None 0"]);
}

/// The legs lead to true north, and each has the course from magnetic north where it begins, wherever the
/// aircraft is. What is flown already has no figures, and of the active leg the way that is left counts.
///
/// [2: FPL-047]
#[test]
fn the_legs_have_their_courses_and_the_active_one_the_way_that_is_left() {
    let list = list::<10>(&flying(Some(1)));
    assert_eq!(read(&list)[3], "ONE Active Some(350) 30");
    let active = ActiveLines {
        from: Some(1),
        to: 3,
    };
    assert_eq!(list.active, Some(active));

    let list = self::list::<10>(&flying(Some(2)));
    let expected = [
        "ONE Behind None 0",
        "TWO Active Some(349) 90",
        "room",
        "Destination BBBB",
        "BBBB Ahead Some(348) 120",
    ];
    assert_eq!(read(&list)[3..], expected);
    // From the point before it, over the heading between them.
    let last = self::list::<10>(&flying(Some(3))).active.unwrap();
    assert_eq!((last.from, last.to), (Some(4), 7));
}

#[test]
fn without_a_place_or_a_variation_there_is_no_value_in_its_place() {
    let mut plan = flying(Some(1));
    let active = |plan: &FlightPlan| {
        let list = PlanList::<10>::of(plan, North::Magnetic, Placed::default(), None, false);
        let Some(Line::Point(point)) = list.lines[3] else {
            panic!("{list:?}");
        };
        assert_eq!(point.stands, Stands::Active);
        (point.course, point.distance_nm)
    };
    // The leg lies in the plan, so its course needs no place of the aircraft.
    assert_eq!(active(&plan), (Some(350), None));
    plan.variation = Variation::default();
    assert_eq!(active(&plan), (None, None));
    let ahead = read(&list::<10>(&plan));
    assert_eq!(ahead[4], "TWO Ahead None 60");
}

/// Flown direct, the leg does not begin at the point before it.
#[test]
fn a_direct_course_begins_at_no_point_of_the_list() {
    let mut plan = flying(None);
    let leg = plan.navigation().plan().legs()[2].id();
    let direct = avionics_plan::Direct::default();
    plan.command_at(&PlanCommand::DirectTo { leg, direct }, HERE);
    let list = list::<10>(&plan);
    let active = ActiveLines { from: None, to: 4 };
    assert_eq!(list.active, Some(active));
    assert_eq!(read(&list)[4], "TWO Active Some(350) 90");
}

#[test]
fn the_active_leg_stands_in_the_middle_of_a_long_list() {
    for (active, above) in [(None, 0), (Some(1), 1), (Some(2), 2), (Some(3), 3)] {
        let list = list::<5>(&flying(active));
        assert_eq!((list.above, list.all), (above, 8), "{active:?}");
        assert_eq!(read(&list).len(), 5);
    }
}

#[test]
fn due_north_is_360() {
    for (true_deg, east_deg, shown) in [
        (0.0, 0.0, 360),
        (10.2, 10.0, 360),
        (359.7, 0.0, 360),
        (5.0, 10.0, 355),
        (350.0, -15.0, 5),
    ] {
        assert_eq!(from_north(true_deg, east_deg), Some(shown), "{true_deg}");
    }
}

/// Lets the crew do these things on the flight display, one after the other and with the nose this high,
/// and says whether the window is open.
fn after(deck: &mut Deck, now: &mut Time, pitch: f64, acts: &[Act]) -> bool {
    for act in acts.iter().map(Some).chain([None]) {
        *now = now.after(STEP);
        let lies = Attitude {
            pitch: Reading::measured(pitch, Range::new(-90.0, 90.0).unwrap()),
            bank: Reading::measured(0.0, Range::new(-90.0, 90.0).unwrap()),
            ..Attitude::default()
        };
        let lies = [Message::measured(*now, UnitKind::Attitude, 1, lies)];
        let readings = Readings {
            attitude: &lies,
            ..Readings::NONE
        };
        let hands = act.map(|act| Hand {
            on: Display::Flight,
            act: *act,
        });
        let handed = HandedOver::new(Events::new().last(), &readings);
        deck.step(*now, handed, hands.as_slice(), &EmptyNavDb)
            .unwrap();
    }
    deck.flight_display().unwrap().unit.shown().plan().is_some()
}

/// One window has the corner at a time.
///
/// [2: SYS-038] [2: PFD-227]
#[test]
fn the_key_opens_the_window_and_what_opens_another_closes_it() {
    let (deck, now) = (&mut Deck::default(), &mut Time::START.after(STEP));
    let is_there = |deck: &Deck| {
        let flight = deck.flight_display().unwrap().unit;
        let shown = flight.shown();
        [shown.references().is_some(), shown.alerts().is_some()]
    };
    let [references, alerts] = [10, 12].map(Act::Softkey);
    assert!(!after(deck, now, 0.0, &[]));
    assert!(after(deck, now, 0.0, &[Act::FlightPlan]));
    assert!(!after(deck, now, 0.0, &[Act::FlightPlan]));
    assert!(!after(deck, now, 0.0, &[Act::FlightPlan, Act::Clear]));
    assert!(!after(deck, now, 0.0, &[Act::FlightPlan, references]));
    assert_eq!(is_there(deck), [true, false]);
    assert!(after(deck, now, 0.0, &[Act::FlightPlan]));
    assert_eq!(is_there(deck), [false, false]);
    assert!(!after(deck, now, 0.0, &[alerts]));
    assert_eq!(is_there(deck), [false, true]);
    assert!(after(deck, now, 0.0, &[Act::FlightPlan]));
    assert_eq!(is_there(deck), [false, false]);
    // At an unusual attitude it closes and cannot be opened.
    assert!(!after(deck, now, 40.0, &[]));
    assert!(!after(deck, now, 40.0, &[Act::FlightPlan]));
    assert!(!after(deck, now, 0.0, &[]));
}

fn step_nav(deck: &mut Deck, now: &mut Time, acts: &[Act]) {
    use avionics_base::readings::{Position, Track, Variation as FieldThere};
    *now = now.after(STEP);
    let at = HERE.at.unwrap();
    let position = [Message::measured(
        *now,
        UnitKind::SatelliteReceiver,
        1,
        Position {
            latitude: Reading::measured(at.lat_deg, Range::new(-90.0, 90.0).unwrap()),
            longitude: Reading::measured(at.lon_deg, Range::new(-180.0, 180.0).unwrap()),
            ..Position::default()
        },
    )];
    let track = [Message::measured(
        *now,
        UnitKind::SatelliteReceiver,
        1,
        Track {
            true_track: Reading::measured(0.0, Range::new(0.0, 360.0).unwrap()),
            ground_speed: Reading::measured(120.0, Range::new(0.0, 900.0).unwrap()),
        },
    )];
    let field = Message::measured(
        *now,
        UnitKind::SatelliteReceiver,
        1,
        FieldThere {
            east: Reading::measured(10.5, Range::new(-180.0, 180.0).unwrap()),
        },
    );
    let readings = Readings {
        position: &position,
        track: &track,
        variation: Some(field),
        ..Readings::NONE
    };
    let hands: Vec<_> = acts
        .iter()
        .map(|&act| Hand {
            on: Display::Flight,
            act,
        })
        .collect();
    let handed = HandedOver::new(Events::new().last(), &readings);
    deck.step(*now, handed, &hands, &EmptyNavDb).unwrap();
}

/// Enters the first waypoint whose name begins with the letter so many clicks from the blank.
fn enter_point(deck: &mut Deck, now: &mut Time, letter: i8) {
    // One click more, which opens the entry.
    let acts = [Act::SmallFms(letter.saturating_add(1)), Act::Enter];
    step_nav(deck, now, &acts);
}

/// [2: FPL-044]
#[test]
fn obs_mode_shows_course_in_active_plan_list_row() {
    use crate::user_points::{Comment, Reference, UserPoint, UserPoints};
    let mut deck = std::boxed::Box::<Deck>::default();
    deck.set_variation(Variation(|at| Some(10.0 + at.lat_deg)));
    let mut points = UserPoints::default();
    for (name, lat_deg) in [("AAAA", 0.0), ("ONE", 1.0)] {
        points.add(UserPoint {
            ident: Ident::new(name).unwrap(),
            at: LatLon::new(lat_deg, 0.0),
            reference: Reference::Place,
            comment: Comment::EMPTY,
            is_temporary: false,
        });
    }
    deck.take_user_points(&points);
    let mut now = Time::START;
    let active_course = |deck: &Deck| {
        let plan = deck.flight_display().unwrap().unit.shown().plan().unwrap();
        plan.lines
            .into_iter()
            .flatten()
            .find_map(|line| match line {
                Line::Point(point) if point.stands == Stands::Active => Some(point.course),
                _ => None,
            })
    };
    let obs_slot = |deck: &Deck| {
        let keys = deck.flight_display().unwrap().unit.shown().softkeys;
        (1u8..)
            .zip(keys)
            .find_map(|(slot, key)| key.filter(|key| key.label == "OBS").map(|_| slot))
    };
    step_nav(&mut deck, &mut now, &[Act::FlightPlan]);
    enter_point(&mut deck, &mut now, 1);
    enter_point(&mut deck, &mut now, 15);
    assert_eq!(
        deck.navigation()
            .active()
            .unwrap()
            .leg()
            .ends_at()
            .unwrap()
            .ident,
        Ident::new("ONE").unwrap()
    );
    assert_eq!(active_course(&deck), Some(Some(350)));
    let obs = obs_slot(&deck).unwrap();
    step_nav(&mut deck, &mut now, &[Act::Softkey(obs)]);
    assert_eq!(active_course(&deck), Some(Some(350)));
    step_nav(&mut deck, &mut now, &[Act::SelectedCourse(10)]);
    assert_eq!(active_course(&deck), Some(Some(360)));
    step_nav(&mut deck, &mut now, &[Act::Softkey(obs)]);
    assert_eq!(
        deck.flight_display()
            .unwrap()
            .unit
            .shown()
            .course
            .measured()
            .unwrap()
            .held,
        None
    );
    assert_eq!(active_course(&deck), Some(Some(360)));
}

/// The page comes over every other one, also when a menu is open there, and goes back to it.
///
/// [2: SYS-038] [2: FPL-041] [2: FPL-055]
#[test]
fn on_the_other_display_the_key_opens_the_page_and_goes_back() {
    let (deck, now) = (&mut Deck::default(), &mut Time::START.after(STEP));
    let page = |deck: &mut Deck, now: &mut Time, act: Act| {
        *now = now.after(STEP);
        let hands = [Hand {
            on: Display::MultiFunction,
            act,
        }];
        let handed = HandedOver::new(Events::new().last(), &Readings::NONE);
        deck.step(*now, handed, &hands, &EmptyNavDb).unwrap();
        let shown = *deck.multi_function_display().unwrap().unit.shown();
        let has_plan = shown.plan.map(|plan| plan.all);
        (shown.page, has_plan, shown.menu.is_some())
    };
    let open = ("Active Flight Plan", Some(6), false);
    assert_eq!(page(deck, now, Act::Menu), ("Navigation Map", None, true));
    assert_eq!(page(deck, now, Act::FlightPlan), open);
    let back = page(deck, now, Act::FlightPlan);
    assert_eq!(back, ("Navigation Map", None, false));
    // The first click only opens the window of the page groups. That key closes it too.
    let (other, ..) = page(deck, now, Act::SmallFms(2));
    assert_ne!(other, "Navigation Map");
    assert_eq!(page(deck, now, Act::FlightPlan), open);
    // From another page of the plan it leads back to the same one.
    let (catalog, plan, _) = page(deck, now, Act::SmallFms(2));
    assert_eq!((catalog, plan), ("Flight Plan Catalog", None));
    assert_eq!(page(deck, now, Act::FlightPlan), (other, None, false));
    assert!(deck.flight_display().unwrap().unit.shown().plan().is_none());
}
