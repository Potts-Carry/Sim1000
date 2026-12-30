// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window of a waypoint to which a direct course is flown already, in the plan or outside of it.

use avionics_plan::Part;

use super::*;
use crate::flight_plan::tests::fix;
use crate::leg_name::LegEnd;

const CLEAR: Option<&str> = Some("Clear Vertical Constraints");
const CANCEL: Option<&str> = Some("Cancel Direct-To NAV");

/// The letters K and O from the blank.
const K: i8 = 11;
const O: i8 = 15;

/// AAAA, ONE at 3,000 feet, TWO, ONE again at 1,000 feet, and BBBB.
fn one_twice() -> Flight {
    let again: Change<'_> = &|plan, numbers| plan.add(fix("ONE", 1.0), numbers);
    let mut flight = Flight::new(&[&two_points, again]);
    flight.activate(1);
    flight.set_altitude(1, at(3_000.0));
    flight.set_altitude(3, at(1_000.0));
    flight
}

impl Crew {
    /// Flies direct to KAAA, which is not in the plan, to be five miles before it at 3,000 feet.
    fn to_the_airport(on: Display) -> Self {
        let mut crew = Self::far(on);
        crew.enters(K);
        crew.work(&THREE_THOUSAND);
        crew.work(&[Enter]);
        crew.work(&FIVE_MILES);
        crew.work(&[Enter, Enter]);
        assert_eq!(crew.flight.deck.navigation().active_place(), None);
        assert_eq!(crew.direct(), (at(3_000.0), 5.0));
        crew
    }

    /// Opens the window and finds a waypoint by its first letter. The cursor goes to the altitude.
    fn enters(&mut self, letter: i8) {
        self.work(&[DirectTo]);
        self.letters(&[letter]);
        self.work(&BACK_TO_ALTITUDE);
    }

    fn command(&mut self, command: &PlanCommand) {
        let here = Here { at: self.flight.at };
        self.flight.deck.counted.plan.command_at(command, here);
    }

    /// The other display puts the waypoint that is flown to into the plan before BBBB, at this altitude.
    fn puts_it_into_the_plan(&mut self, altitude: CrewAltitude) {
        let navigation = self.flight.deck.navigation();
        let point = navigation.active().unwrap().leg().ends_at().unwrap();
        let (point, last) = (point.clone(), navigation.plan().legs()[3].id());
        self.command(&PlanCommand::Insert {
            point,
            before: Some(last),
        });
        self.flight.set_altitude(3, altitude);
        assert_eq!(self.flight.deck.navigation().active_place(), None);
    }
}

/// The course still leads to the altitude that the crew gave it, so that this one is shown and flown on to.
///
/// [2: VNV-107]
#[test]
fn a_waypoint_that_comes_into_the_plan_keeps_the_altitude_of_the_course() {
    for on in BOTH {
        for planned in [CrewAltitude::Off, at(1_000.0)] {
            let mut crew = Crew::to_the_airport(on);
            crew.puts_it_into_the_plan(planned);
            crew.work(&[DirectTo]);
            assert_eq!(crew.told(), (Some(Feet(3_000.0)), 5), "{on:?}");
            crew.work(&[Enter, Enter]);
            assert_eq!(crew.window(), None);
            assert_eq!(crew.flight.deck.navigation().active_place(), Some(3));
            assert_eq!(crew.direct(), (at(3_000.0), 5.0));
            assert_eq!(crew.planned(3), at(3_000.0));
        }
    }
}

/// What the window shows is taken away. Then it shows what the plan has there, which can be taken away too.
///
/// [2: VNV-107] [2: VNV-108]
#[test]
fn the_menu_takes_the_altitude_of_the_course_before_that_of_the_plan() {
    for on in BOTH {
        let mut crew = Crew::to_the_airport(on);
        crew.puts_it_into_the_plan(at(1_000.0));
        crew.work(&[DirectTo, Menu]);
        assert_eq!(crew.option(), CLEAR);
        crew.work(&[Enter]);
        assert_eq!(crew.direct(), (CrewAltitude::Off, 0.0));
        assert_eq!(crew.planned(3), at(1_000.0));
        assert_eq!(crew.told(), (Some(Feet(1_000.0)), 0));
        crew.work(&[Menu, Enter]);
        assert_eq!(crew.told(), (None, 0));
        assert_eq!(crew.planned(3), CrewAltitude::Off);
        crew.work(&[Menu]);
        assert_eq!(crew.option(), CANCEL);
    }
}

/// The other display takes the leg out of the plan that is flown direct to, while the window is open or before.
///
/// [2: VNV-107 failure] [2: VNV-108]
#[test]
fn a_leg_that_is_taken_out_of_the_plan_keeps_its_altitude_while_it_is_flown() {
    for on in BOTH {
        for is_open in [false, true] {
            let mut crew = Crew::high(on, one_twice());
            crew.work(&[DirectTo, Enter, Enter]);
            assert_eq!(crew.direct(), (at(3_000.0), 0.0));
            if is_open {
                crew.work(&[DirectTo]);
            }
            let first = crew.flight.deck.navigation().plan().legs()[1].id();
            crew.command(&PlanCommand::Remove(first));
            crew.work(if is_open { &[] } else { &[DirectTo] });
            assert_eq!(crew.told(), (Some(Feet(3_000.0)), 0), "{on:?} {is_open}");
            crew.work(&[Menu, Enter]);
            assert_eq!(crew.direct().0, CrewAltitude::Off);
            assert_eq!(crew.planned(2), at(1_000.0));
            assert_eq!(crew.told(), (Some(Feet(1_000.0)), 0));
        }
    }
}

/// The altitude is one that the arrival has published. The aircraft is still led down to it once the arrival is out of
/// the plan.
///
/// [2: VNV-107] [2: VNV-108]
#[test]
fn a_published_altitude_stays_with_the_course_when_its_arrival_goes() {
    for on in BOTH {
        let limits = [None, Some(AltitudeLimit::At(4_000.0))];
        let mut flight = procedure(ProcedureKind::Arrival, limits, NO_ROLE);
        let last = flight.place("LAST");
        flight.activate(last);
        let mut crew = Crew::high(on, flight);
        crew.work(&[DirectTo, Enter, Enter]);
        assert_eq!(crew.flight.goal(), "LAST");
        crew.command(&PlanCommand::RemovePart(Part::Arrival));
        assert_eq!(crew.flight.deck.navigation().active_place(), None);
        assert_eq!(crew.direct().0, CrewAltitude::Published);
        crew.work(&[DirectTo]);
        assert_eq!(crew.told(), (Some(Feet(4_000.0)), 0), "{on:?}");
        crew.work(&[Enter, Enter]);
        assert_eq!(crew.window(), None);
        assert_eq!(crew.target(), Some(Feet(4_000.0)));
        crew.work(&[DirectTo, Menu]);
        assert_eq!(crew.option(), CLEAR);
        crew.work(&[Enter]);
        assert_eq!(crew.told(), (None, 0));
        assert_eq!(crew.target(), None);
    }
}

/// The plan has no altitude there, and that of the course goes all the same.
///
/// [2: VNV-107] [2: VNV-108 limit]
#[test]
fn the_altitude_of_the_course_to_the_airport_of_departure_goes_too() {
    for on in BOTH {
        let mut crew = Crew::far(on);
        crew.choose_place(0);
        crew.work(&[LargeFms(-3)]);
        crew.work(&THREE_THOUSAND);
        crew.work(&[Enter, Enter, Enter]);
        assert_eq!(crew.flight.goal(), "AAAA");
        assert_eq!(crew.planned(0), CrewAltitude::Published);
        crew.work(&[DirectTo]);
        assert_eq!(crew.told(), (Some(Feet(3_000.0)), 0));
        assert_eq!(crew.direct(), (at(3_000.0), 0.0));
        // One that the crew has entered and not flown yet goes along with it.
        crew.work(&[TO_ALTITUDE, SmallFms(1), LargeFms(1), SmallFms(1), Enter]);
        assert_eq!(crew.told(), (Some(Feet(4_000.0)), 0));
        crew.work(&[Menu]);
        assert_eq!(crew.option(), CLEAR);
        crew.work(&[Enter]);
        assert_eq!(crew.told(), (None, 0));
        assert_eq!(crew.direct(), (CrewAltitude::Off, 0.0));
        assert_eq!(crew.flight.goal(), "AAAA");
        // The way leads down to what the plan has next.
        let (name, altitude) = crew.flight.figures().target.unwrap();
        assert!(matches!(name.end, LegEnd::Point(ident) if ident.as_str() == "ONE"));
        assert_eq!(altitude, Feet(3_000.0));
    }
}

/// [2: VNV-108 failure]
#[test]
fn another_waypoint_at_the_same_place_has_nothing_of_the_course() {
    for on in BOTH {
        let mut crew = Crew::to_the_airport(on);
        let mut database = few();
        database.0.push((fix("OTHER", 3.0), ""));
        crew.database = Box::new(database);
        crew.enters(O);
        assert_eq!(crew.stands().0, "OTHER");
        assert_eq!(crew.told(), (None, 0));
        crew.work(&[Menu]);
        assert_eq!(crew.option(), CANCEL);
        assert_eq!(crew.direct(), (at(3_000.0), 5.0));
    }
}

/// The list of the plan has another waypoint at the place of ONE.
///
/// [2: VNV-107]
#[test]
fn what_was_entered_does_not_go_on_to_another_waypoint_at_the_same_place() {
    let beside: Change<'_> = &|plan, numbers| plan.add(fix("OTHER", 1.0), numbers);
    for on in BOTH {
        let mut flight = Flight::new(&[&two_points, beside]);
        flight.activate(1);
        let mut crew = Crew::high(on, flight);
        crew.work(&[DirectTo, TO_ALTITUDE]);
        crew.work(&THREE_THOUSAND);
        crew.work(&[Enter, LargeFms(-9)]);
        assert_eq!(crew.told(), (Some(Feet(3_000.0)), 0));
        crew.work(&[SmallFms(-1), LargeFms(4), Enter]);
        assert_eq!(crew.stands().0, "OTHER");
        assert_eq!(crew.told(), (None, 0));
    }
}

/// [2: VNV-107]
#[test]
fn the_waypoint_that_is_flown_to_is_the_same_by_its_name() {
    for on in BOTH {
        let mut crew = Crew::to_the_airport(on);
        crew.enters(K);
        assert_eq!(crew.told(), (Some(Feet(3_000.0)), 5));
        crew.work(&[LargeFms(3), Enter]);
        assert_eq!(crew.window(), None);
        assert_eq!(crew.direct(), (at(3_000.0), 5.0));
    }
}

/// The list of the plan gives ONE another altitude while the window is open.
///
/// [2: VNV-109]
#[test]
fn another_altitude_takes_the_offset_away_in_an_open_window_too() {
    for on in BOTH {
        let mut crew = Crew::far(on);
        crew.work(&[DirectTo, TO_ALTITUDE, LargeFms(1)]);
        crew.work(&FIVE_MILES);
        crew.work(&[Enter, Enter, DirectTo]);
        assert_eq!(crew.told(), (Some(Feet(3_000.0)), 5));
        crew.flight.set_altitude(1, at(4_000.0));
        crew.work(&[]);
        assert_eq!(crew.told(), (Some(Feet(4_000.0)), 0));
        crew.work(&[Enter, Enter]);
        assert_eq!(crew.direct(), (at(4_000.0), 0.0));
    }
}

/// The leg that is flown or the next ahead, and one that is behind only without them.
///
/// [2: VNV-107 normal]
#[test]
fn of_several_legs_to_one_waypoint_the_next_is_meant() {
    for on in BOTH {
        for (active, altitude_ft) in [(1, 3_000.0), (2, 1_000.0), (3, 1_000.0), (4, 3_000.0)] {
            let mut crew = Crew::high(on, one_twice());
            crew.flight.activate(active);
            crew.finds_one();
            assert_eq!(crew.told(), (Some(Feet(altitude_ft)), 0), "{active}");
        }
    }
}

/// A plan with a waypoint that nobody knows is not flown, and its altitudes lead nowhere.
///
/// [2: VNV-107 invalid]
#[test]
fn a_plan_that_cannot_be_flown_has_no_altitude_for_the_window() {
    for on in BOTH {
        let mut crew = Crew::high(on, one_twice());
        let plan = &mut crew.flight.deck.counted.plan;
        let lost = plan.navigation().plan().legs()[2].id();
        plan.change(&|plan, _| plan.look_up(lost, None)).unwrap();
        assert!(plan.navigation().plan().is_locked());
        crew.finds_one();
        assert_eq!(crew.told(), (None, 0));
    }
}

impl Crew {
    /// Finds ONE by its name.
    fn finds_one(&mut self) {
        let mut database = few();
        database.0.push((fix("ONE", 1.0), ""));
        self.database = Box::new(database);
        self.enters(O);
        assert_eq!(self.stands().0, "ONE");
    }
}
