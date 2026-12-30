// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The crew flies to a waypoint direct, from either display.

use std::boxed::Box;

use avionics_base::navdata::NavDb;
use avionics_plan::ActiveLeg;

use super::*;
use crate::direct_to::{Cursor, DirectWindow, Over};
use crate::flight_plan::Variation;
use crate::multi_function_display::MultiFunctionDisplay;
use crate::navigation_status::Leg as Shown;
use crate::user_points::UserPoints;
use crate::waypoint::tests::few;

mod kept;
mod listed;
mod worked;

pub(super) const BOTH: [Display; 2] = Display::ALL;

/// From the identifier past the facility, the city, the altitude and the distance before the waypoint.
const TO_COURSE: Act = Act::LargeFms(5);

/// How far the magnetic north of these tests lies to the east.
const EAST_DEG: f64 = 10.0;

/// A crew that works on one of the displays, with a database.
pub(super) struct Crew {
    pub(super) flight: Flight,
    pub(super) on: Display,
    pub(super) database: Box<dyn NavDb>,
}

impl Crew {
    /// On the way to ONE.
    fn along_the_corner(on: Display) -> Self {
        let mut crew = Self::with(on, &[&corner]);
        crew.flight.activate(1);
        crew
    }

    pub(super) fn with(on: Display, changes: &[Change<'_>]) -> Self {
        let mut flight = Flight::new(changes);
        flight.says.east_deg = Some(EAST_DEG);
        flight.deck.set_variation(Variation(|_| Some(EAST_DEG)));
        Self {
            flight,
            on,
            database: Box::new(few()),
        }
    }

    pub(super) fn work(&mut self, acts: &[Act]) {
        self.work_on(self.on, acts);
    }

    pub(super) fn work_on(&mut self, on: Display, acts: &[Act]) {
        let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
        self.hands(&hands);
    }

    /// All these hands come in one step.
    pub(super) fn hands(&mut self, hands: &[Hand]) {
        let flight = &mut self.flight;
        flight.now = flight.now.after(STEP);
        let (now, deck, last) = (flight.now, &mut flight.deck, flight.events.last());
        let lent = Lent {
            checklists: flight.checklists.as_deref(),
            has_card: flight.has_card,
            ..lent(&mut flight.stored, &mut flight.layers)
        };
        flight.says.hand(flight.at, now, |readings| {
            let handed = HandedOver::new(last, readings);
            deck.step_with(now, handed, hands, &*self.database, lent)
                .unwrap();
        });
    }

    pub(super) fn page(&self) -> MultiFunctionDisplay {
        *self
            .flight
            .deck
            .multi_function_display()
            .unwrap()
            .unit
            .shown()
    }

    /// The window on one of the displays.
    fn on(&self, display: Display) -> Option<DirectWindow> {
        match display {
            Display::Flight => {
                let unit = self.flight.deck.flight_display().unwrap().unit;
                unit.shown().direct().copied()
            }
            Display::MultiFunction => self.page().direct().copied(),
        }
    }

    pub(super) fn window(&self) -> Option<DirectWindow> {
        self.on(self.on)
    }

    /// The identifier in the window, and where its cursor stands.
    pub(super) fn stands(&self) -> (String, Cursor) {
        let window = self.window().unwrap();
        let ident = window.search.ident.letters.map(char::from);
        (
            ident.iter().collect::<String>().trim_end().to_owned(),
            window.cursor,
        )
    }

    fn active(&self) -> &ActiveLeg {
        self.flight.deck.navigation().active().unwrap()
    }

    /// Whether it is flown direct to, and to what.
    fn goes(&self) -> (bool, &str) {
        (self.active().direct().is_some(), self.flight.goal())
    }

    /// So many clicks of the small ring to each letter from the blank, one after the other.
    pub(super) fn letters(&mut self, clicks: &[i8]) {
        // The first click opens the entry.
        self.work(&[Act::SmallFms(1)]);
        for (place, clicks) in clicks.iter().enumerate() {
            self.work(&[Act::LargeFms(i8::from(place > 0)), Act::SmallFms(*clicks)]);
        }
    }
}

fn whole(name: &str, cursor: Cursor) -> (String, Cursor) {
    (name.to_owned(), cursor)
}

/// Pressed again the key closes it.
///
/// [2: FPL-021]
#[test]
fn its_key_opens_the_window_on_the_display_where_it_is_pressed() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        crew.work(&[Act::DirectTo]);
        assert!(
            BOTH.iter()
                .all(|one| crew.on(*one).is_some() == (*one == on))
        );
        crew.work(&[Act::DirectTo]);
        assert!(BOTH.iter().all(|one| crew.on(*one).is_none()));
        crew.work(&[Act::DirectTo]);
        crew.work(&[Act::Clear]);
        assert_eq!(crew.window(), None);
    }
}

/// [2: FPL-026]
#[test]
fn it_begins_with_the_active_waypoint_or_empty() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        crew.work(&[Act::DirectTo]);
        assert_eq!(crew.stands(), whole("ONE", Cursor::Waypoint));
        let window = crew.window().unwrap();
        assert!(window.search.is_whole() && !window.is_dark);
        let way = window.way.measured().unwrap();
        let nm = way.distance_nm.unwrap();
        assert!((nm - 6.0).abs() < 0.01, "{nm}");
        // Straight to the north, which the compass has ten degrees to its left.
        assert!((way.bearing.unwrap().0 - 350.0).abs() < 0.01);

        let mut crew = Crew::with(on, &[]);
        crew.work(&[Act::DirectTo]);
        assert_eq!(crew.stands(), whole("", Cursor::Waypoint));
        assert_eq!(crew.window().unwrap().found, None);
        // There is nothing to accept, and nothing is flown.
        crew.work(&[Act::Enter]);
        assert_eq!(crew.stands(), whole("", Cursor::Waypoint));
        crew.work(&[Act::LargeFms(9), Act::Enter]);
        assert_eq!(crew.stands(), whole("", Cursor::Waypoint));
        assert!(crew.flight.deck.navigation().active().is_none());
    }
}

/// The second waypoint behind the active one, in the window of the plan and on its page.
///
/// [2: FPL-032]
#[test]
fn it_begins_with_the_waypoint_at_the_cursor_of_the_plan() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        crew.work(&[Act::FlightPlan]);
        if on == Display::MultiFunction {
            // The altitude of each waypoint lies between.
            crew.work(&[Act::PushFms, Act::LargeFms(1)]);
        }
        crew.work(&[Act::LargeFms(1), Act::DirectTo]);
        assert_eq!(crew.stands(), whole("TWO", Cursor::Waypoint));
        crew.work(&[Act::Enter, Act::Enter]);
        assert_eq!(crew.window(), None);
        assert_eq!(crew.goes(), (true, "TWO"));
        // It is the leg of the plan, which goes on behind it.
        assert_eq!(crew.flight.deck.navigation().active_place(), Some(2));
    }
}

/// On the line below the waypoints there is none, and the active one comes.
#[test]
fn on_the_empty_line_of_the_plan_it_begins_with_the_active_waypoint() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        crew.work(&[Act::FlightPlan]);
        if on == Display::MultiFunction {
            crew.work(&[Act::PushFms, Act::LargeFms(2)]);
        }
        crew.work(&[Act::LargeFms(2), Act::DirectTo]);
        assert_eq!(crew.stands().0, "ONE");
    }
}

/// Each is found where the crew stands on its page.
#[test]
fn it_begins_with_the_waypoint_of_the_page() {
    let mut points = UserPoints::default();
    for (name, north) in [("ALM", 0.3), ("BAN", 0.4)] {
        assert!(points.make(Ident::new(name).unwrap(), LatLon::new(north, 0.0)));
    }
    let mut crew = Crew::along_the_corner(Display::MultiFunction);
    crew.flight.deck.take_user_points(&points);
    // The first click opens the window of the pages.
    crew.work(&[Act::LargeFms(2), Act::SmallFms(5)]);
    assert_eq!(crew.page().page, "User Waypoint Information");
    // Down to the second one of the list, behind its name and the field for a temporary one.
    crew.work(&[Act::PushFms, Act::LargeFms(3), Act::DirectTo]);
    assert_eq!(crew.stands(), whole("BAN", Cursor::Waypoint));
    crew.work(&[Act::Enter, Act::Enter]);
    assert_eq!(crew.goes(), (true, "BAN"));
}

/// The course begins where the aircraft was, on the great circle. Another one takes its place, and so does the same
/// from another place.
///
/// [2: FPL-031] [2: FPL-036]
#[test]
fn the_second_time_it_is_confirmed_it_is_flown_from_here() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        let from = LatLon::new(0.02, -0.05);
        crew.flight.at = Some(from);
        crew.work(&[Act::DirectTo, Act::Enter]);
        assert_eq!(crew.stands(), whole("ONE", Cursor::Activate));
        assert_eq!(crew.goes(), (false, "ONE"));
        crew.work(&[Act::Enter]);
        assert_eq!(crew.window(), None);
        assert_eq!(
            (crew.goes(), crew.active().from()),
            ((true, "ONE"), Some(from))
        );
        let shown = crew.flight.deck.flight_display().unwrap().unit;
        let there = LatLon::new(0.1, 0.0);
        let status = shown.shown().navigation;
        assert_eq!(status.leg, Some(Shown::Direct(Ident::new("ONE").unwrap())));
        let course = shown.shown().course.measured().unwrap();
        assert!(course.deviation.unwrap().right().abs() < 1e-3);
        let want = from.course_deg(there) - EAST_DEG;
        assert!((f64::from(course.degrees.unwrap()) - want).abs() < 0.6);

        // Beside the course now, and again from there.
        crew.flight.at = Some(LatLon::new(0.02, 0.05));
        crew.work(&[]);
        let aside = |crew: &Crew| {
            let unit = crew.flight.deck.flight_display().unwrap().unit;
            let course = unit.shown().course.measured().unwrap();
            course.deviation.unwrap().right()
        };
        assert!(aside(&crew).abs() > 0.5, "{}", aside(&crew));
        crew.work(&[Act::DirectTo, Act::Enter, Act::Enter]);
        assert!(aside(&crew).abs() < 1e-3, "{}", aside(&crew));
        assert_eq!(crew.active().from(), crew.flight.at);
        // The plan goes on behind its waypoint.
        assert_eq!(crew.flight.fly(12.5).first().unwrap().0, "TWO");
    }
}

/// The one to which the plan leads now, and by their letters one of the database and another of the plan. The one
/// outside the plan is the last.
///
/// [2: FPL-025] [2: SYS-037]
#[test]
fn a_waypoint_of_the_database_or_of_the_plan_is_entered() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        crew.work(&[Act::DirectTo, Act::Enter, Act::Enter]);
        assert_eq!(crew.goes(), (true, "ONE"));
        // K is the eleventh letter.
        crew.work(&[Act::DirectTo]);
        crew.letters(&[11]);
        assert_eq!(crew.stands(), whole("KAAA", Cursor::Waypoint));
        crew.work(&[Act::Enter, Act::Enter]);
        assert_eq!(crew.goes(), (true, "KAAA"));
        assert_eq!(crew.flight.deck.navigation().active_place(), None);
        assert_eq!(crew.active().leg().ends_at(), Some(&few().0[1].0));
        // It is the active one now, though the plan does not have it.
        crew.work(&[Act::DirectTo]);
        assert_eq!(crew.stands().0, "KAAA");
        crew.work(&[Act::DirectTo]);

        let two = crew.flight.deck.navigation().plan().legs()[2]
            .ends_at()
            .cloned();
        let mut database = few();
        database.0.push((two.unwrap(), ""));
        crew.database = Box::new(database);
        crew.work(&[Act::DirectTo]);
        crew.letters(&[20]);
        assert_eq!(crew.stands().0, "TWO");
        crew.work(&[Act::Enter, Act::Enter]);
        assert_eq!(crew.flight.deck.navigation().active_place(), Some(2));
    }
}

/// The nearest one is shown first. Taking back leads to the letters again.
#[test]
fn of_several_with_one_name_the_crew_chooses_which_is_flown_to() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        crew.work(&[Act::DirectTo]);
        crew.letters(&[9]);
        assert!(crew.window().unwrap().found.unwrap().has_others);
        crew.work(&[Act::Enter]);
        let highlighted = |crew: &Crew| {
            let window = crew.window().unwrap();
            let Some(Over::Duplicates(all)) = window.over else {
                panic!("{:?}", window.over);
            };
            // The way is that to the one that is highlighted.
            let nm = window.way.measured().unwrap().distance_nm.unwrap();
            (all.chosen().unwrap().at.lat_deg, (nm / 60.0).round())
        };
        assert_eq!(highlighted(&crew), (2.0, 2.0));
        crew.work(&[Act::LargeFms(1)]);
        assert_eq!(highlighted(&crew), (5.0, 5.0));
        crew.work(&[Act::Clear]);
        assert_eq!(crew.stands(), whole("IA", Cursor::Waypoint));
        // Whoever goes past the letters is asked too, and not taken to one of them.
        crew.work(&[Act::LargeFms(9), Act::Enter, Act::SmallFms(1)]);
        assert_eq!(highlighted(&crew), (5.0, 5.0));
        crew.work(&[Act::Enter]);
        assert_eq!(crew.stands(), whole("IA", Cursor::Activate));
        crew.work(&[Act::Enter]);
        assert_eq!(crew.active().leg().ends_at().unwrap().at.lat_deg, 5.0);
    }
}

/// By its city, the third field.
#[test]
fn a_waypoint_is_found_by_its_city_too() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        // W is the 23rd letter.
        crew.work(&[Act::DirectTo, Act::LargeFms(2), Act::SmallFms(23)]);
        assert_eq!(crew.stands(), whole("KAAO", Cursor::Waypoint));
        crew.work(&[Act::Enter, Act::Enter]);
        assert_eq!(crew.goes(), (true, "KAAO"));
    }
}

/// From the south to a point in the north, on a line that comes from the west. The figures begin with the great circle.
///
/// [2: FPL-028] [2: FPL-035]
#[test]
fn a_course_that_is_entered_is_flown_instead_of_the_great_circle() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        crew.work(&[Act::DirectTo, TO_COURSE]);
        assert_eq!(crew.stands().1, Cursor::Course);
        assert_eq!(crew.window().unwrap().course, None);
        // 350 is shown. The first figure goes from 3 round to 0, the second from 5 to 8.
        crew.work(&[Act::SmallFms(1), Act::LargeFms(1), Act::SmallFms(3)]);
        let entry = crew.window().unwrap().course.unwrap();
        assert_eq!((entry.figures, entry.place), ([0, 8, 0], 1));
        crew.work(&[Act::Enter]);
        assert_eq!(crew.stands().1, Cursor::Activate);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.goes(), (true, "ONE"));
        // Straight to the east for true north, and the aircraft is far to the right of that line.
        assert_eq!(crew.active().direct().unwrap().course_deg, Some(90.0));
        let shown = crew.flight.deck.flight_display().unwrap().unit;
        let course = shown.shown().course.measured().unwrap();
        assert_eq!(course.degrees, Some(80));
        assert!((course.across_nm.unwrap() - 6.0).abs() < 0.05);
    }
}

/// The plan goes on along its closest leg. Without a direct course there is nothing to choose.
///
/// [2: FPL-039]
#[test]
fn the_menu_cancels_the_direct_course() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        crew.work(&[Act::DirectTo, Act::Menu]);
        let menu = |crew: &Crew| crew.window().unwrap().menu.unwrap();
        let options: Vec<_> = menu(&crew).options().map(|one| one.label).collect();
        assert_eq!(
            options,
            ["Clear Vertical Constraints", "Cancel Direct-To NAV"]
        );
        assert_eq!(menu(&crew).chosen(), None);
        crew.work(&[Act::Enter]);
        assert_eq!(menu(&crew).chosen(), None);
        crew.work(&[Act::Clear]);
        assert_eq!(crew.window().unwrap().menu, None);

        // To the airport, while the aircraft is beside the leg to TWO.
        crew.letters(&[11]);
        crew.work(&[Act::Enter, Act::Enter]);
        assert_eq!(crew.goes(), (true, "KAAA"));
        crew.flight.at = Some(LatLon::new(0.11, 0.05));
        crew.work(&[Act::DirectTo, Act::Menu]);
        assert_eq!(menu(&crew).chosen(), Some("Cancel Direct-To NAV"));
        crew.work(&[Act::Enter]);
        assert_eq!(crew.window(), None);
        assert_eq!(crew.goes(), (false, "TWO"));
    }
}

/// Nothing is left to fly then, and that is no fault.
#[test]
fn without_a_plan_cancelling_ends_the_navigation() {
    for on in BOTH {
        let mut crew = Crew::with(on, &[]);
        crew.work(&[Act::DirectTo]);
        crew.letters(&[11]);
        crew.work(&[Act::Enter, Act::Enter]);
        assert_eq!(crew.goes(), (true, "KAAA"));
        crew.work(&[Act::DirectTo, Act::Menu, Act::Enter]);
        assert_eq!(crew.window(), None);
        assert!(crew.flight.deck.navigation().active().is_none());
    }
}
