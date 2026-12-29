// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The crew takes a waypoint out of a list, for a direct course and for the flight plan.

use std::vec;

use avionics_base::navdata::WantedSurface;

use super::*;
use crate::nearest::Nobody;
use crate::nearest::tests::{around, field};
use crate::plan_work::PlanWindow;
use crate::setup::{NearAirports, Setup};
use crate::submenu::{List, Submenu};

/// To the left and back: the small ring goes from list to list.
const LEFT: Act = Act::SmallFms(-1);
const RIGHT: Act = Act::SmallFms(1);

/// The other one of two displays.
fn other(on: Display) -> Display {
    match on {
        Display::Flight => Display::MultiFunction,
        Display::MultiFunction => Display::Flight,
    }
}

impl Crew {
    /// On the way to ONE, with three airports to the north.
    fn among_airports(on: Display) -> Self {
        let near = [("KAAO", 30.0), ("KAAAA", 60.0), ("KAAA", 90.0)];
        let near = near.map(|(ident, far)| field(ident, far, 5_000.0));
        Self {
            database: Box::new(around(near.to_vec(), Vec::new())),
            ..Self::along_the_corner(on)
        }
    }

    /// Opens the flight plan there and brings the cursor.
    fn open_plan(&mut self) {
        self.work(&[Act::FlightPlan]);
        if self.on == Display::MultiFunction {
            self.work(&[Act::PushFms]);
        }
    }

    /// What stands over the flight plan.
    fn over_the_plan(&self) -> Option<PlanWindow> {
        match self.on {
            Display::Flight => {
                let unit = self.flight.deck.flight_display().unwrap().unit;
                unit.shown().plan().unwrap().window
            }
            Display::MultiFunction => self.page().plan.unwrap().window,
        }
    }

    /// The identifier that stands in the window over the flight plan, and the lists there.
    fn entry(&self) -> (String, Option<Submenu>) {
        let Some(PlanWindow::Entry { search, lists, .. }) = self.over_the_plan() else {
            panic!("no waypoint is entered")
        };
        let ident = String::from(search.ident.ident().as_str());
        (ident, lists)
    }

    /// The points of the plan.
    fn plan(&self) -> Vec<String> {
        let legs = self.flight.deck.navigation().plan().legs().iter();
        let points = legs.filter_map(|leg| leg.ends_at());
        points
            .map(|point| String::from(point.ident.as_str()))
            .collect()
    }
}

fn seen(lists: Option<Submenu>) -> (List, Vec<String>) {
    let lists = lists.unwrap();
    let idents = lists.lines.iter().flatten();
    let idents = idents.map(|ident| String::from(ident.as_str()));
    (lists.list, idents.collect())
}

/// The highlighted one stands in the window at once, with the way there. The first press of the key accepts it, and
/// the second flies there as to the waypoint of the plan that it is.
///
/// [2: FPL-029] [2: FPL-033]
#[test]
fn a_direct_course_takes_a_waypoint_of_the_plan() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        crew.work(&[Act::DirectTo, LEFT]);
        let before = crew.window().unwrap();
        assert_eq!(crew.stands(), whole("ONE", Cursor::Waypoint));
        let listed = ["AAAA", "ONE", "TWO", "BBBB"].map(String::from).to_vec();
        assert_eq!(seen(before.lists), (List::Plan, listed));
        crew.work(&[Act::LargeFms(3)]);
        let after = crew.window().unwrap();
        assert_eq!(crew.stands(), whole("TWO", Cursor::Waypoint));
        assert_eq!(&*after.found.unwrap().waypoint.ident, "TWO");
        assert_ne!(after.way, before.way);
        assert_ne!(after.straight, before.straight);
        assert_eq!(crew.goes(), (false, "ONE"));

        crew.work(&[Act::Enter]);
        assert_eq!(crew.window().unwrap().lists, None);
        assert_eq!(crew.stands(), whole("TWO", Cursor::Activate));
        crew.work(&[Act::Enter]);
        assert_eq!((crew.window(), crew.goes()), (None, (true, "TWO")));
        assert!(crew.flight.deck.navigation().active_place().is_some());
    }
}

/// A plan can go over a waypoint twice. The leg of the line that the crew has chosen is flown to, and the plan goes on
/// from there.
///
/// [2: FPL-227 normal]
#[test]
fn the_line_that_is_chosen_tells_the_leg() {
    let twice = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        corner(plan, numbers)?;
        let one = plan.legs().iter().find_map(|leg| {
            let point = leg.ends_at()?;
            (*point.ident == *"ONE").then(|| point.clone())
        });
        plan.add(one.unwrap(), numbers)
    };
    for on in BOTH {
        for (line, place) in [(2, 1), (4, 3)] {
            let mut crew = Crew::with(on, &[&twice]);
            crew.flight.activate(2);
            assert_eq!(crew.plan(), ["AAAA", "ONE", "TWO", "ONE", "BBBB"]);
            crew.work(&[Act::DirectTo, LEFT, Act::LargeFms(line)]);
            assert_eq!(crew.stands(), whole("ONE", Cursor::Waypoint));
            crew.work(&[Act::Enter, Act::Enter]);
            assert_eq!(crew.goes(), (true, "ONE"));
            let active = crew.flight.deck.navigation().active_place();
            assert_eq!(active, Some(place), "line {line}");
        }
    }
}

/// The menu of the window takes the place of the lists, which do not come back with the cursor.
///
/// [2: FPL-225 normal]
#[test]
fn the_menu_closes_the_lists() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        crew.work(&[Act::DirectTo, LEFT, Act::LargeFms(3)]);
        crew.work(&[Act::Menu]);
        let window = crew.window().unwrap();
        assert!(window.menu.is_some());
        assert_eq!(window.lists, None);
        crew.work(&[Act::PushFms]);
        assert_eq!(crew.window().unwrap().lists, None);
        assert_eq!(crew.stands(), whole("ONE", Cursor::Waypoint));
    }
}

/// The waypoint of a list goes before the line at the cursor as it was when the lists were opened, whatever leg
/// the aircraft has come to since. Once that line is gone the lists close, and the page says why.
///
/// [2: FPL-094 normal]
#[test]
fn the_lists_keep_the_line_of_the_plan() {
    for on in BOTH {
        let mut crew = Crew::among_airports(on);
        crew.open_plan();
        // The cursor begins at the end of the active leg.
        crew.work(&[LEFT, RIGHT, Act::LargeFms(1)]);
        crew.flight.activate(3);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.plan(), ["AAAA", "KAAO", "ONE", "TWO", "BBBB"]);

        let mut crew = Crew::among_airports(on);
        crew.open_plan();
        crew.work(&[LEFT, RIGHT, Act::LargeFms(1)]);
        let there = other(on);
        crew.work_on(there, &[Act::FlightPlan]);
        if there == Display::MultiFunction {
            crew.work_on(there, &[Act::PushFms]);
        }
        crew.work_on(there, &[Act::Clear, Act::Enter]);
        assert_eq!(crew.plan(), ["AAAA", "TWO", "BBBB"]);
        let told = (on == Display::MultiFunction).then_some(PlanWindow::Modified);
        assert_eq!(crew.over_the_plan(), told);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.over_the_plan(), None);
        assert_eq!(crew.plan(), ["AAAA", "TWO", "BBBB"]);
    }
}

/// What was in the window stays there, also its course. That is not the course to another waypoint of the lists.
///
/// [2: FPL-029] [2: FPL-225]
#[test]
fn the_key_that_takes_back_closes_the_lists_alone() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        // Over the facility and the city to the course, and back.
        crew.work(&[Act::DirectTo, Act::LargeFms(3), RIGHT]);
        let course = crew.window().unwrap().course;
        assert!(course.is_some());
        crew.work(&[Act::LargeFms(-3)]);
        assert_eq!(crew.stands(), whole("ONE", Cursor::Waypoint));
        crew.work(&[LEFT, Act::LargeFms(3)]);
        crew.work(&[Act::PushFms]);
        assert_eq!(crew.stands(), whole("TWO", Cursor::Waypoint));
        assert_eq!(crew.window().unwrap().course, None);
        assert!(crew.window().unwrap().lists.is_some());
        crew.work(&[Act::Clear]);
        assert_eq!(crew.stands(), whole("ONE", Cursor::Waypoint));
        let window = crew.window().unwrap();
        assert_eq!((window.lists, window.course), (None, course));
        crew.work(&[Act::Clear]);
        assert_eq!(crew.window(), None);
    }
}

/// Nothing is highlighted on the name of a list, and the key that confirms closes the lists. In a name that is begun
/// the ring goes through the letters, in both directions.
///
/// [2: FPL-225]
#[test]
fn the_lists_open_on_a_name_without_letters_only() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        crew.work(&[Act::DirectTo, LEFT, Act::Enter]);
        assert_eq!(crew.stands(), whole("ONE", Cursor::Waypoint));
        assert_eq!(crew.window().unwrap().lists, None);
        crew.work(&[Act::SmallFms(3), LEFT]);
        assert_eq!(crew.stands().0, "A");
        assert_eq!(crew.window().unwrap().lists, None);
        // Back at the blank it opens them.
        crew.work(&[LEFT, LEFT]);
        assert!(crew.window().unwrap().lists.is_some());
    }
}

/// The ring opens an empty window to the right, and the window with the lists to the left, also out of an empty one.
/// The waypoint goes before the line at the cursor at once.
///
/// [2: FPL-094] [2: FPL-029] [2: FPL-033] [2: FPL-225]
#[test]
fn the_plan_takes_a_waypoint_of_a_list() {
    for on in BOTH {
        let mut crew = Crew::among_airports(on);
        crew.open_plan();
        crew.work(&[RIGHT]);
        assert_eq!(crew.entry(), (String::new(), None));
        crew.work(&[LEFT]);
        assert_eq!(seen(crew.entry().1).0, List::Plan);
        // One after the other closes.
        crew.work(&[Act::Clear]);
        assert_eq!(crew.entry(), (String::new(), None));
        crew.work(&[Act::Clear]);
        assert_eq!(crew.over_the_plan(), None);

        crew.work(&[LEFT, RIGHT, Act::LargeFms(1)]);
        let (ident, lists) = crew.entry();
        let near = ["KAAO", "KAAAA", "KAAA"].map(String::from).to_vec();
        assert_eq!(
            (ident.as_str(), seen(lists)),
            ("KAAO", (List::Nearest, near))
        );
        assert_eq!(crew.plan(), ["AAAA", "ONE", "TWO", "BBBB"]);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.over_the_plan(), None);
        assert_eq!(crew.plan(), ["AAAA", "KAAO", "ONE", "TWO", "BBBB"]);
    }
}

/// The list of the plan has waypoints only while one of its legs is flown.
///
/// [2: FPL-227]
#[test]
fn a_plan_that_is_not_flown_is_not_listed() {
    for on in BOTH {
        let mut crew = Crew::with(on, &[&corner]);
        crew.work(&[Act::DirectTo, LEFT]);
        assert_eq!(seen(crew.window().unwrap().lists), (List::Plan, vec![]));
        crew.flight.activate(1);
        crew.work(&[RIGHT, LEFT]);
        let listed = seen(crew.window().unwrap().lists).1;
        assert_eq!(listed, ["AAAA", "ONE", "TWO", "BBBB"]);
    }
}

/// What the crew has put into the plan or flown to on one display, the other one lists, the last one first.
///
/// [2: FPL-224]
#[test]
fn both_displays_list_what_the_crew_has_taken_last() {
    for on in BOTH {
        let mut crew = Crew::among_airports(on);
        crew.open_plan();
        crew.work(&[LEFT, RIGHT, Act::LargeFms(3), Act::Enter]);
        crew.work(&[Act::DirectTo, LEFT, Act::LargeFms(3)]);
        assert_eq!(crew.stands().0, "ONE");
        crew.work(&[Act::Enter]);
        // One that was accepted and not flown to does not count.
        let recent = |crew: &Crew, on| seen(crew.on(on).unwrap().lists);
        let there = other(on);
        let open = [Act::DirectTo, LEFT, Act::SmallFms(2)];
        crew.work_on(there, &open);
        assert_eq!(recent(&crew, there), (List::Recent, vec!["KAAA".into()]));
        crew.work_on(there, &[Act::DirectTo]);
        crew.work(&[Act::Enter]);
        crew.work_on(there, &open);
        let both = vec!["ONE".into(), "KAAA".into()];
        assert_eq!(recent(&crew, there), (List::Recent, both));
    }
}

/// What the crew reads in the window over the plan is what it flies to, and not the line at the cursor.
///
/// [2: FPL-034]
#[test]
fn the_direct_to_key_takes_what_stands_over_the_plan() {
    for on in BOTH {
        let mut crew = Crew::among_airports(on);
        crew.open_plan();
        crew.work(&[LEFT, RIGHT, Act::LargeFms(2), Act::DirectTo]);
        assert_eq!(crew.stands(), whole("KAAAA", Cursor::Waypoint));
        // Out of the list of the plan it is the leg, after which the plan goes on.
        let mut crew = Crew::among_airports(on);
        crew.open_plan();
        crew.work(&[LEFT, Act::LargeFms(3), Act::DirectTo]);
        assert_eq!(crew.stands(), whole("TWO", Cursor::Waypoint));
        crew.work(&[Act::Enter, Act::Enter]);
        assert_eq!(crew.goes(), (true, "TWO"));
        assert_eq!(crew.flight.deck.navigation().active_place(), Some(2));
    }
}

/// The other display puts a waypoint before the highlighted one while the crew reads it. It is still that one.
///
/// [2: FPL-226]
#[test]
fn what_is_highlighted_is_taken_wherever_it_stands_now() {
    for on in BOTH {
        let mut crew = Crew::among_airports(on);
        crew.work(&[Act::DirectTo, LEFT, Act::LargeFms(3)]);
        assert_eq!(crew.stands().0, "TWO");
        let there = other(on);
        crew.work_on(there, &[Act::FlightPlan]);
        if there == Display::MultiFunction {
            crew.work_on(there, &[Act::PushFms]);
        }
        crew.work_on(there, &[LEFT, RIGHT, Act::LargeFms(1), Act::Enter]);
        assert_eq!(crew.plan(), ["AAAA", "KAAO", "ONE", "TWO", "BBBB"]);
        crew.work(&[Act::Enter, Act::Enter]);
        assert_eq!(crew.goes(), (true, "TWO"));
    }
}

/// [2: FPL-224]
#[test]
fn the_waypoints_taken_last_outlive_the_flight_and_the_power() {
    let mut crew = Crew::among_airports(Display::Flight);
    crew.open_plan();
    crew.work(&[LEFT, RIGHT, Act::LargeFms(3), Act::Enter]);
    crew.flight.deck.new_flight();
    for power in [altitude_without_pfd::NEITHER, altitude_without_pfd::BOTH] {
        altitude_without_pfd::step(&mut crew.flight, None, power, &[]);
    }
    crew.work(&[Act::DirectTo, LEFT, Act::SmallFms(2)]);
    let recent = seen(crew.window().unwrap().lists);
    assert_eq!(recent, (List::Recent, vec!["KAAA".into()]));
}

/// Without a position nobody knows what is near, and the plan still goes on.
///
/// [2: WPT-108]
#[test]
fn without_a_position_the_list_of_the_nearest_says_so() {
    for on in BOTH {
        let mut crew = Crew::with(on, &[&corner]);
        crew.flight.at = None;
        crew.work(&[Act::DirectTo, LEFT, RIGHT]);
        let lists = crew.window().unwrap().lists.unwrap();
        assert_eq!((lists.all, lists.nobody), (0, Some(Nobody::NoPosition)));
    }
}

/// [2: WPT-117]
#[test]
fn the_list_of_the_nearest_has_the_airports_that_the_crew_wants() {
    for on in BOTH {
        let mut crew = Crew::among_airports(on);
        let near = [("KAAO", 2_900.0), ("KAAAA", 3_000.0), ("KAAA", 6_000.0)];
        let near = near.into_iter().zip([30.0, 60.0, 90.0]);
        let near = near.map(|((ident, feet), far)| field(ident, far, feet));
        crew.database = Box::new(around(near.collect(), Vec::new()));
        for (surface, runway_ft, names) in [
            (WantedSurface::HardOnly, 3_000, &["KAAAA", "KAAA"][..]),
            (WantedSurface::HardOnly, 3_001, &["KAAA"]),
            (WantedSurface::Any, 0, &["KAAO", "KAAAA", "KAAA"]),
            (WantedSurface::WaterOnly, 0, &[]),
        ] {
            crew.flight.deck.take_setup(Setup {
                near_airports: NearAirports { surface, runway_ft },
                ..Setup::default()
            });
            // The one that is selected would stay in a window that is open.
            crew.work(&[Act::DirectTo, LEFT, RIGHT]);
            let (list, listed) = seen(crew.window().unwrap().lists);
            assert_eq!(list, List::Nearest);
            assert_eq!(listed, names, "{surface:?} {runway_ft}");
            crew.work(&[Act::DirectTo]);
            assert!(crew.window().is_none());
        }
    }
}
