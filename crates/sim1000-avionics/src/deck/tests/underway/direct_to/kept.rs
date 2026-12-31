// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What becomes of the window when something else changes meanwhile.

use avionics_base::navdata::NavDbError;

use super::*;
use crate::plan_work::PlanFault;
use crate::waypoint::tests::{Failing, Few};

/// The other one of two displays.
fn other(on: Display) -> Display {
    match on {
        Display::Flight => Display::MultiFunction,
        Display::MultiFunction => Display::Flight,
    }
}

/// The leg is no longer there, and its waypoint is still what the crew has accepted.
#[test]
fn a_leg_that_the_other_display_takes_out_is_flown_to_as_a_waypoint() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        crew.work(&[Act::DirectTo, Act::Enter]);
        crew.work_on(other(on), &[Act::FlightPlan]);
        if other(on) == Display::MultiFunction {
            crew.work_on(other(on), &[Act::PushFms]);
        }
        crew.work_on(other(on), &[Act::Clear, Act::Enter]);
        assert_eq!(crew.flight.deck.navigation().plan().legs().len(), 3);
        assert_eq!(crew.stands(), whole("ONE", Cursor::Activate));
        crew.work(&[Act::Enter]);
        assert_eq!(crew.window(), None);
        assert_eq!(crew.goes(), (true, "ONE"));
        assert_eq!(crew.flight.deck.navigation().active_place(), None);
    }
}

/// One of the crew that is deleted after it was accepted is not flown to.
#[test]
fn a_waypoint_that_is_gone_is_not_flown_to() {
    for on in BOTH {
        let mut points = UserPoints::default();
        assert!(points.make(Ident::new("ALM").unwrap(), LatLon::new(0.3, 0.0)));
        let mut crew = Crew::along_the_corner(on);
        crew.flight.deck.take_user_points(&points);
        crew.work(&[Act::DirectTo]);
        crew.letters(&[1]);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.stands(), whole("ALM", Cursor::Activate));
        crew.flight.deck.take_user_points(&UserPoints::default());
        crew.work(&[Act::Enter]);
        assert_eq!(crew.stands(), whole("ALM", Cursor::Waypoint));
        assert_eq!(crew.window().unwrap().found, None);
        assert_eq!(crew.goes(), (false, "ONE"));
    }
}

/// Nothing of what the database gives before it fails is offered, and the crew is told why there is nothing: by
/// the identifier, by the facility and by the city.
///
/// [2: WPT-105 failure]
#[test]
fn a_database_that_cannot_be_read_is_told() {
    for (on, given, fields, letter) in [
        (Display::Flight, 0, 0, 11),
        (Display::MultiFunction, 1, 0, 11),
        (Display::Flight, 1, 1, 3),
        (Display::MultiFunction, 1, 2, 23),
    ] {
        let mut crew = Crew::along_the_corner(on);
        crew.database = Box::new(Failing(few(), given, NavDbError::Unreadable));
        // The first click opens an empty identifier. The other fields begin with their first letter.
        let clicks = letter + i8::from(fields == 0);
        crew.work(&[Act::DirectTo, Act::LargeFms(fields), Act::SmallFms(clicks)]);
        assert_eq!(crew.window().unwrap().found, None);
        crew.work(&[Act::Enter]);
        let told = Some(Over::Fault(PlanFault::DatabaseUnreadable));
        assert_eq!(crew.window().unwrap().over, told);
        crew.work(&[Act::Enter]);
        let window = crew.window().unwrap();
        assert_eq!((window.over, window.cursor), (None, Cursor::Waypoint));
        assert_eq!(crew.goes(), (false, "ONE"));
    }
}

/// It answers while the letters are entered and fails when they are confirmed. Neither the crew's own waypoint of
/// that name nor the one that was shown is accepted then, where others may have it too.
///
/// [2: WPT-105 failure]
#[test]
fn only_the_waypoint_that_is_shown_is_accepted() {
    let told = Some(Over::Fault(PlanFault::DatabaseUnreadable));
    for (on, own) in [
        (Display::Flight, None),
        (Display::MultiFunction, Some(40.0)),
        // Nearer than the airport, so that it is the one that is shown.
        (Display::Flight, Some(0.1)),
    ] {
        let mut crew = Crew::along_the_corner(on);
        let mut points = UserPoints::default();
        if let Some(north) = own {
            assert!(points.make(Ident::new("KAAA").unwrap(), LatLon::new(north, 0.0)));
        }
        crew.flight.deck.take_user_points(&points);
        crew.work(&[Act::DirectTo]);
        crew.letters(&[11]);
        let shown = crew.window().unwrap().found.unwrap();
        assert_eq!(shown.has_others, own.is_some());
        assert_eq!(shown.waypoint.at.lat_deg == 0.1, own == Some(0.1));
        crew.database = Box::new(Failing(few(), 0, NavDbError::Unreadable));
        crew.work(&[Act::Enter]);
        let window = crew.window().unwrap();
        assert_eq!((window.over, window.cursor), (told, Cursor::Waypoint));
        assert_eq!(crew.goes(), (false, "ONE"));
    }
}

/// The list of one name does not close in silence, and the crew's own waypoint in it needs no database.
#[test]
fn a_list_stays_true_while_the_database_fails() {
    for on in BOTH {
        for own in [false, true] {
            let mut crew = Crew::along_the_corner(on);
            let mut points = UserPoints::default();
            if own {
                assert!(points.make(Ident::new("IA").unwrap(), LatLon::new(0.01, 0.0)));
            }
            crew.flight.deck.take_user_points(&points);
            crew.work(&[Act::DirectTo]);
            crew.letters(&[9]);
            crew.work(&[Act::Enter]);
            assert!(matches!(
                crew.window().unwrap().over,
                Some(Over::Duplicates(_))
            ));
            crew.database = Box::new(Failing(few(), 0, NavDbError::Unreadable));
            crew.work(&[Act::Enter]);
            let window = crew.window().unwrap();
            if own {
                assert_eq!((window.over, window.cursor), (None, Cursor::Activate));
                assert_eq!(window.found.unwrap().waypoint.at, LatLon::new(0.01, 0.0));
            } else {
                let told = Some(Over::Fault(PlanFault::DatabaseUnreadable));
                assert_eq!((window.over, window.cursor), (told, Cursor::Waypoint));
            }
        }
    }
}

/// The letters found nothing, and the name is there when it is confirmed: it is shown first.
#[test]
fn a_waypoint_that_was_not_shown_is_shown_before_it_is_accepted() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        crew.database = Box::new(Failing(few(), 0, NavDbError::Unreadable));
        crew.work(&[Act::DirectTo]);
        crew.letters(&[11, 1, 1, 1]);
        assert_eq!(crew.window().unwrap().found, None);
        crew.database = Box::new(few());
        crew.work(&[Act::Enter]);
        assert_eq!(crew.stands(), whole("KAAA", Cursor::Waypoint));
        assert!(crew.window().unwrap().found.is_some());
        crew.work(&[Act::Enter]);
        assert_eq!(crew.stands(), whole("KAAA", Cursor::Activate));
        crew.work(&[Act::Enter]);
        assert_eq!(crew.goes(), (true, "KAAA"));
    }
}

/// Another database has the name elsewhere. That place is shown first, without the course that was entered for the
/// one before.
#[test]
fn a_waypoint_that_lies_elsewhere_now_is_shown_before_it_is_accepted() {
    let elsewhere = LatLon::new(0.2, 0.0);
    // One that the crew knows alone, and one of several, past which it has gone without a choice.
    for (letter, name, has_course) in [(11, "KAAA", true), (9, "IA", false)] {
        for on in BOTH {
            let mut crew = Crew::along_the_corner(on);
            crew.work(&[Act::DirectTo]);
            crew.letters(&[letter]);
            crew.work(&[Act::LargeFms(20)]);
            assert_eq!(crew.stands().1, Cursor::Hold);
            crew.work(&[Act::LargeFms(-1)]);
            assert_eq!(crew.stands().1, Cursor::Activate);
            if has_course {
                crew.work(&[Act::LargeFms(-1), Act::SmallFms(1), Act::LargeFms(-9)]);
                assert!(crew.window().unwrap().course.is_some());
            }
            let mut there = few().0;
            there.retain(|(point, _)| *point.ident == *name);
            there.truncate(1);
            there[0].0.at = elsewhere;
            crew.database = Box::new(Few(there));
            crew.work(&[Act::Enter]);
            let window = crew.window().unwrap();
            let at = window.found.map(|found| found.waypoint.at);
            assert_eq!((at, window.course), (Some(elsewhere), None));
            assert_eq!((window.cursor, window.over), (Cursor::Waypoint, None));
            crew.work(&[Act::Enter, Act::Enter]);
            assert_eq!(crew.window(), None);
            let ends = crew.active().leg().ends_at().unwrap();
            assert_eq!((ends.ident.as_str(), ends.at), (name, elsewhere));
        }
    }
}

/// The other display deletes what the letters have found, or makes what they have not. The window shows what is
/// there now, and only the next confirmation counts.
#[test]
fn the_letters_follow_what_the_other_display_does() {
    let made = |names: &[&str]| {
        let mut points = UserPoints::default();
        for name in names {
            assert!(points.make(Ident::new(name).unwrap(), LatLon::new(0.3, 0.0)));
        }
        points
    };
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        crew.flight.deck.take_user_points(&made(&["ALM", "ANY"]));
        crew.work(&[Act::DirectTo]);
        crew.letters(&[1]);
        assert_eq!(crew.stands(), whole("ALM", Cursor::Waypoint));
        for (there, shown) in [(&["ANY"][..], "ANY"), (&[], "A"), (&["A"], "A")] {
            crew.flight.deck.take_user_points(&made(there));
            crew.work(&[Act::Enter]);
            assert_eq!(crew.stands(), whole(shown, Cursor::Waypoint));
            let found = crew.window().unwrap().found;
            let name = found.map(|found| found.waypoint.ident);
            assert_eq!(name.as_deref(), there.first().copied());
        }
        crew.work(&[Act::Enter, Act::Enter]);
        assert_eq!(crew.goes(), (true, "A"));
    }
}

/// While it is flown to it stays the active one, and can be flown to from here again.
#[test]
fn a_waypoint_that_is_deleted_while_it_is_flown_to_stays_the_goal() {
    let mut points = UserPoints::default();
    assert!(points.make(Ident::new("ALM").unwrap(), LatLon::new(0.3, 0.0)));
    let mut crew = Crew::along_the_corner(Display::Flight);
    crew.flight.deck.take_user_points(&points);
    crew.work(&[Act::DirectTo]);
    crew.letters(&[1]);
    crew.work(&[Act::Enter, Act::Enter]);
    crew.flight.deck.take_user_points(&UserPoints::default());
    crew.flight.at = Some(LatLon::new(0.01, 0.04));
    crew.work(&[Act::DirectTo, Act::Enter, Act::Enter]);
    assert_eq!(crew.goes(), (true, "ALM"));
    assert_eq!(crew.active().from(), crew.flight.at);
}

/// The course that the crew selects with the softkey ends with the direct course to a waypoint, and cannot be
/// cancelled as one.
#[test]
fn a_selected_course_gives_way_to_the_direct_one() {
    let mut crew = Crew::along_the_corner(Display::Flight);
    crew.work(&[]);
    crew.flight.deck.counted.plan.press();
    let selected = |crew: &Crew| crew.flight.deck.counted.plan.selected();
    assert_eq!(selected(&crew), Some(350));
    crew.work(&[Act::DirectTo, Act::Menu, Act::Enter]);
    assert_eq!(crew.window().unwrap().menu.unwrap().chosen(), None);
    crew.work(&[Act::Clear, Act::Enter, Act::Enter]);
    assert_eq!(crew.window(), None);
    assert_eq!((selected(&crew), crew.goes()), (None, (true, "ONE")));
    assert_eq!(crew.flight.deck.navigation().waits(), None);
}

/// The way there is not known, and no course can begin anywhere. The window waits for the position.
#[test]
fn without_a_position_the_way_is_not_known() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        crew.flight.at = None;
        crew.work(&[Act::DirectTo]);
        let way = crew.window().unwrap().way.measured().unwrap();
        assert_eq!((way.distance_nm, way.bearing), (None, None));
        // The figures of a course begin with noughts then.
        crew.work(&[TO_COURSE, Act::SmallFms(1)]);
        assert_eq!(crew.window().unwrap().course.unwrap().figures, [1, 0, 0]);
        crew.work(&[Act::SmallFms(-1), Act::DirectTo, Act::DirectTo]);
        crew.work(&[Act::Enter, Act::Enter]);
        assert_eq!(
            crew.window().unwrap().over,
            Some(Over::Fault(PlanFault::NoPosition))
        );
        assert_eq!(crew.goes(), (false, "ONE"));
        crew.flight.at = Some(LatLon::new(0.03, 0.03));
        crew.work(&[Act::Enter]);
        assert_eq!(crew.stands(), whole("ONE", Cursor::Activate));
        crew.work(&[Act::Enter]);
        assert_eq!(crew.goes(), (true, "ONE"));
        assert_eq!(crew.active().from(), crew.flight.at);
    }
}

/// Where nobody knows how far magnetic north is, a course of the crew cannot be flown. The great circle can.
#[test]
fn a_course_without_a_north_is_refused() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        crew.flight.deck.set_variation(Variation(|_| None));
        crew.work(&[Act::DirectTo, TO_COURSE, Act::SmallFms(1)]);
        crew.work(&[Act::Enter, Act::Enter]);
        assert_eq!(
            crew.window().unwrap().over,
            Some(Over::Fault(PlanFault::Invalid))
        );
        assert_eq!(crew.goes(), (false, "ONE"));
        crew.work(&[Act::Enter]);
        assert_eq!(crew.window().unwrap().over, None);
        crew.work(&[Act::DirectTo, Act::DirectTo, Act::Enter, Act::Enter]);
        assert_eq!(crew.goes(), (true, "ONE"));
    }
}

/// Figures above a whole turn are not accepted, and go as the cursor leaves them. Another waypoint has another
/// course.
///
/// [2: FPL-223]
#[test]
fn a_course_is_entered_figure_by_figure() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        let figures = |crew: &Crew| crew.window().unwrap().course.map(|course| course.figures);
        crew.work(&[Act::DirectTo, TO_COURSE]);
        crew.work(&[Act::LargeFms(1), Act::LargeFms(-1), Act::SmallFms(4)]);
        // 350 was shown, and the first figure has gone round once.
        assert_eq!(figures(&crew), Some([3, 5, 0]));
        crew.work(&[Act::LargeFms(1), Act::SmallFms(4), Act::Enter]);
        assert_eq!(figures(&crew), Some([3, 9, 0]));
        assert_eq!(crew.stands().1, Cursor::Course);
        crew.work(&[Act::LargeFms(2)]);
        assert_eq!(figures(&crew), None);
        assert_eq!(crew.stands().1, Cursor::Activate);

        // North, which is ten degrees for true north.
        crew.work(&[Act::LargeFms(-1), Act::SmallFms(1)]);
        crew.work(&[Act::LargeFms(1), Act::SmallFms(5)]);
        assert_eq!(figures(&crew), Some([0; 3]));
        // Back over the figures to the city, and there it stops at the identifier.
        crew.work(&[Act::LargeFms(-9)]);
        assert!(crew.window().unwrap().search.is_whole());
        assert_eq!(crew.stands().1, Cursor::Waypoint);
        assert_eq!(figures(&crew), Some([0; 3]));
        crew.work(&[Act::Enter, Act::Enter]);
        assert_eq!(crew.active().direct().unwrap().course_deg, Some(10.0));

        crew.work(&[Act::DirectTo, TO_COURSE, Act::SmallFms(1)]);
        crew.work(&[Act::LargeFms(-9)]);
        assert!(figures(&crew).is_some());
        crew.letters(&[11]);
        assert_eq!(figures(&crew), None);
    }
}

/// The windows of the corner take each other's place, and an unusual attitude closes them and keeps them closed.
#[test]
fn on_the_flight_display_there_is_one_window_at_a_time() {
    let mut crew = Crew::along_the_corner(Display::Flight);
    let shown = |crew: &Crew| *crew.flight.deck.flight_display().unwrap().unit.shown();
    crew.work(&[Act::FlightPlan, Act::DirectTo]);
    assert!(shown(&crew).direct().is_some());
    crew.work(&[Act::FlightPlan]);
    assert!(shown(&crew).plan().is_some());
    crew.work(&[Act::DirectTo]);
    let slot = shown(&crew).softkeys.iter().position(|key| {
        let label = key.as_ref().map(|key| key.label);
        label == Some(crate::speed_references::KEY)
    });
    let slot = u8::try_from(slot.unwrap() + 1).unwrap();
    crew.work(&[Act::Softkey(slot)]);
    assert!(shown(&crew).references().is_some());
    crew.work(&[Act::DirectTo]);
    assert!(shown(&crew).direct().is_some());

    crew.flight.says.pitch_deg = Some(60.0);
    crew.work(&[]);
    assert!(shown(&crew).is_unusual && shown(&crew).window.is_none());
    crew.work(&[Act::DirectTo]);
    assert!(shown(&crew).window.is_none());
    crew.flight.says.pitch_deg = Some(0.0);
    crew.work(&[]);
    assert!(shown(&crew).window.is_none());
}

/// The window is over whichever page is open. The menu of the page goes, and so does the window with another page.
#[test]
fn on_the_other_display_it_is_over_the_page() {
    let mut crew = Crew::along_the_corner(Display::MultiFunction);
    crew.work(&[Act::FlightPlan, Act::Menu, Act::DirectTo]);
    let page = crew.page();
    assert!(page.menu.is_none() && page.plan.is_some() && page.direct().is_some());
    // Its knob does not turn the pages meanwhile.
    crew.work(&[Act::LargeFms(1), Act::SmallFms(-1)]);
    assert_eq!((crew.page().page, crew.page().window), (page.page, None));
    crew.work(&[Act::FlightPlan]);
    assert!(crew.page().direct().is_none() && crew.page().page != page.page);
    // The key that takes back leads to the map, held for long enough.
    crew.work(&[Act::FlightPlan, Act::DirectTo, Act::Menu]);
    crew.work(&[Act::Clear]);
    assert!(crew.page().direct().is_some());
    for _ in 0..200 {
        crew.work(&[]);
    }
    assert!(crew.page().direct().is_none());
    assert_eq!(crew.page().page, "Navigation Map");
}
