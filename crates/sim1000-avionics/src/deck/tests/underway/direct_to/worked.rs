// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the hands do in the window, and what the window leaves alone.

use avionics_base::earth::wrap_180;

use super::*;
use crate::setup::North;
use crate::softkeys::levels::Row;
use crate::user_page::Question;

/// A crew that has these waypoints of its own.
fn with_own(on: Display, own: &[(&str, f64)]) -> Crew {
    let mut points = UserPoints::default();
    for (name, north) in own {
        assert!(points.make(Ident::new(name).unwrap(), LatLon::new(*north, 0.0)));
    }
    let mut crew = Crew::along_the_corner(on);
    crew.flight.deck.take_user_points(&points);
    crew
}

/// Whatever has been entered.
///
/// [2: FPL-222]
#[test]
fn closed_with_its_key_it_has_changed_nothing() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        crew.work(&[]);
        let plan = |crew: &Crew| std::format!("{:?}", crew.flight.deck.navigation());
        let before = plan(&crew);
        crew.work(&[Act::DirectTo]);
        crew.letters(&[11]);
        crew.work(&[Act::Enter, Act::LargeFms(-1), Act::SmallFms(1)]);
        assert!(crew.window().unwrap().course.is_some());
        crew.work(&[Act::DirectTo]);
        assert_eq!((crew.window(), plan(&crew)), (None, before));
        // The next one begins as the first did.
        crew.work(&[Act::DirectTo]);
        assert_eq!(crew.stands(), whole("ONE", Cursor::Waypoint));
        assert_eq!(crew.window().unwrap().course, None);
    }
}

/// It is flown on and on until a leg of the plan is activated, or until the crew cancels it.
///
/// [2: FPL-022]
#[test]
fn a_leg_of_the_plan_takes_the_place_of_the_direct_course() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        let far = [Act::DirectTo, Act::SmallFms(1), Act::SmallFms(11)];
        let confirmed = [Act::Enter, Act::Enter];
        crew.work(&far);
        crew.work(&confirmed);
        for _ in 0..500 {
            crew.work(&[]);
        }
        assert_eq!(crew.goes(), (true, "KAAA"));
        crew.flight.activate(2);
        crew.work(&[]);
        assert_eq!(crew.goes(), (false, "TWO"));
        crew.work(&far);
        crew.work(&confirmed);
        assert_eq!(crew.goes(), (true, "KAAA"));
        crew.work(&[Act::DirectTo, Act::Menu, Act::Enter]);
        assert!(!crew.goes().0);
    }
}

/// What the page asks about its waypoint would come back below the window, where the same key says yes to it.
#[test]
fn nothing_that_the_page_asks_outlives_the_window() {
    let on = Display::MultiFunction;
    let page = |crew: &Crew| crew.page().user.unwrap();
    let mut crew = with_own(on, &[("ALM", 0.3), ("BAN", 0.4)]);
    crew.work(&[Act::LargeFms(2), Act::SmallFms(5)]);
    crew.work(&[Act::PushFms, Act::LargeFms(3), Act::Clear]);
    let ban = Ident::new("BAN").unwrap();
    assert_eq!(page(&crew).question, Some((Question::Delete(ban), true)));
    crew.work(&[Act::DirectTo]);
    assert_eq!(page(&crew).question, None);
    crew.work(&[Act::Enter, Act::Enter]);
    assert_eq!((crew.window(), crew.goes()), (None, (true, "BAN")));
    crew.work(&[Act::Enter]);
    assert_eq!(page(&crew).all, 2);
    // An entry that was begun is gone, and the cursor stays where it was.
    crew.work(&[Act::SmallFms(1)]);
    let entry = |crew: &Crew| page(crew).cursor.unwrap().entry;
    assert!(entry(&crew).is_some());
    crew.work(&[Act::DirectTo, Act::DirectTo]);
    assert_eq!(entry(&crew), None);
}

/// On the page of the plan too, and the window of the pages closes.
#[test]
fn the_other_windows_of_the_display_close() {
    let mut crew = Crew::along_the_corner(Display::MultiFunction);
    crew.work(&[Act::LargeFms(1)]);
    assert!(crew.page().window.is_some());
    crew.work(&[Act::DirectTo]);
    assert!(crew.page().window.is_none() && crew.window().is_some());
    crew.work(&[Act::DirectTo, Act::FlightPlan]);
    crew.work(&[Act::PushFms, Act::Clear]);
    let asks = |crew: &Crew| crew.page().plan.unwrap().window.is_some();
    assert!(asks(&crew));
    crew.work(&[Act::DirectTo]);
    assert!(!asks(&crew));
    crew.work(&[Act::DirectTo, Act::Enter]);
    assert_eq!(crew.flight.deck.navigation().plan().legs().len(), 4);
}

/// The key for the alerts has another window in the same place.
#[test]
fn the_window_of_the_alerts_takes_its_place() {
    let mut crew = Crew::along_the_corner(Display::Flight);
    crew.work(&[Act::DirectTo]);
    let keys = |crew: &Crew| -> Row {
        let unit = crew.flight.deck.flight_display().unwrap().unit;
        unit.shown().softkeys
    };
    let slot = keys(&crew)
        .iter()
        .position(|key| key.as_ref().is_some_and(|key| key.label == "Alerts"));
    let slot = u8::try_from(slot.unwrap() + 1).unwrap();
    crew.work(&[Act::Softkey(slot)]);
    assert_eq!(crew.window(), None);
}

/// Far away the great circle meets the meridians at other angles than here, and magnetic north lies elsewhere too.
/// What is shown is what is flown: the figures that the crew takes over as they are lead along the same line.
///
/// [2: FPL-223 limit] [2: FPL-028]
#[test]
fn the_course_counts_at_the_waypoint() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        crew.flight.deck.set_variation(Variation(|at| {
            Some(if at.lat_deg < 1.0 { -4.0 } else { EAST_DEG })
        }));
        crew.flight.at = Some(LatLon::new(30.0, -20.0));
        crew.work(&[Act::DirectTo, Act::Enter]);
        let window = crew.window().unwrap();
        let bearing = window.way.either().bearing.unwrap().0;
        let straight = window.straight.unwrap();
        assert!(
            (bearing - f64::from(straight)).abs() > 5.0,
            "{bearing} {straight}"
        );
        // One click there and one back: the figures are those that were shown.
        crew.work(&[Act::LargeFms(-1), Act::SmallFms(1), Act::SmallFms(-1)]);
        assert_eq!(
            crew.window().unwrap().course.unwrap().degrees(),
            Some(straight)
        );
        crew.work(&[Act::Enter, Act::Enter]);
        assert_eq!(crew.goes(), (true, "ONE"));
        let from = crew.flight.at.unwrap();
        let there = crew.active().leg().ends_at().unwrap().at;
        let course_deg = crew.active().direct().unwrap().course_deg.unwrap();
        let off = wrap_360(there.course_deg(from) - course_deg) - 180.0;
        assert!(off.abs() < 0.51, "{off}");
        // The line begins at the aircraft, where the compass has it on the bearing.
        let shown = crew.flight.deck.flight_display().unwrap().unit;
        let here = f64::from(shown.shown().course.either().degrees.unwrap());
        assert!((here - bearing).abs() < 1.1, "{here} {bearing}");
    }
}

/// ONE lies due north, and the north of the compass ten degrees to the east.
///
/// [2: SYS-448]
#[test]
fn the_bearing_and_the_course_go_by_the_north_that_is_set() {
    for on in BOTH {
        for (north, wanted) in [(North::Magnetic, 350.0), (North::True, 0.0)] {
            let mut crew = Crew::along_the_corner(on);
            let mut setup = *crew.flight.deck.setup();
            setup.units.north = north;
            crew.flight.deck.take_setup(setup);
            crew.work(&[Act::DirectTo, Act::Enter]);
            let window = crew.window().unwrap();
            let bearing = window.way.measured().unwrap().bearing.unwrap().0;
            for shown in [bearing, f64::from(window.straight.unwrap())] {
                assert!(wrap_180(shown - wanted).abs() < 0.01, "{on:?} {shown}");
            }
        }
    }
}

/// [2: FPL-223]
#[test]
fn north_is_a_course_with_either_figures() {
    for (figures, on) in [
        ([0; 3], Display::Flight),
        ([3, 6, 0], Display::MultiFunction),
    ] {
        let mut crew = Crew::along_the_corner(on);
        crew.work(&[Act::DirectTo, Act::LargeFms(3)]);
        // 350 is shown.
        let [first, second, _] = figures.map(|figure| i8::try_from(figure).unwrap());
        crew.work(&[Act::SmallFms(4), Act::SmallFms(first - 3), Act::LargeFms(1)]);
        crew.work(&[Act::SmallFms(second - 5)]);
        assert_eq!(crew.window().unwrap().course.unwrap().figures, figures);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.stands().1, Cursor::Activate);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.active().direct().unwrap().course_deg, Some(EAST_DEG));
    }
}

/// The course stays with the waypoint for which it was entered, and goes with another one.
#[test]
fn a_course_stays_with_its_waypoint() {
    for (clicks, stays) in [(0, true), (1, false)] {
        for on in BOTH {
            let mut crew = Crew::along_the_corner(on);
            crew.work(&[Act::DirectTo]);
            crew.letters(&[9]);
            // Past the letters, the facility and the city to the course.
            for _ in 0..9 {
                if crew.stands().1 != Cursor::Course {
                    crew.work(&[Act::LargeFms(1)]);
                }
            }
            crew.work(&[Act::SmallFms(1), Act::LargeFms(3), Act::Enter]);
            crew.work(&[Act::LargeFms(clicks), Act::Enter]);
            assert_eq!(crew.stands(), whole("IA", Cursor::Activate));
            let course = crew.window().unwrap().course;
            assert_eq!(course.is_some(), stays, "{course:?}");
        }
    }
}

/// The other display deletes the one that is highlighted. The list is shown as it is now, and the crew chooses
/// again.
#[test]
fn a_duplicate_that_is_gone_is_not_taken() {
    for on in BOTH {
        let mut crew = with_own(on, &[("IA", 0.5)]);
        crew.work(&[Act::DirectTo]);
        crew.letters(&[9]);
        crew.work(&[Act::Enter]);
        let north = |crew: &Crew| match crew.window().unwrap().over {
            Some(Over::Duplicates(all)) => (all.all, all.chosen().unwrap().at.lat_deg),
            over => panic!("{over:?}"),
        };
        assert_eq!(north(&crew), (4, 0.5));
        crew.flight.deck.take_user_points(&UserPoints::default());
        crew.work(&[Act::Enter]);
        assert_eq!(north(&crew), (3, 2.0));
        crew.work(&[Act::Enter, Act::Enter]);
        assert_eq!(crew.active().leg().ends_at().unwrap().at.lat_deg, 2.0);
    }
}

/// Below a menu or a notice nothing moves, and the key that takes back closes that alone.
#[test]
fn what_stands_over_the_window_has_the_knobs() {
    for on in BOTH {
        for has_menu in [true, false] {
            let mut crew = Crew::along_the_corner(on);
            crew.flight.at = None;
            crew.work(&[Act::DirectTo, Act::Enter]);
            let below = crew.window();
            crew.work(&[if has_menu { Act::Menu } else { Act::Enter }]);
            let window = crew.window().unwrap();
            assert_eq!(
                (window.menu.is_some(), window.over.is_some()),
                (has_menu, !has_menu)
            );
            crew.work(&[Act::LargeFms(-2), Act::SmallFms(3)]);
            crew.work(&[Act::Clear]);
            assert_eq!(crew.window(), below);
        }
    }
}

/// Only while something is being entered.
#[test]
fn the_cursor_flashes_in_an_entry() {
    for on in BOTH {
        let mut crew = Crew::along_the_corner(on);
        let darks = |crew: &mut Crew| {
            let mut seen = [false; 2];
            for _ in 0..200 {
                crew.work(&[]);
                seen[usize::from(crew.window().unwrap().is_dark)] = true;
            }
            seen
        };
        crew.work(&[Act::DirectTo]);
        assert_eq!(darks(&mut crew), [true, false]);
        crew.letters(&[11]);
        assert_eq!(darks(&mut crew), [true, true]);
        crew.work(&[Act::Enter]);
        assert_eq!(darks(&mut crew), [true, false]);
        crew.work(&[Act::LargeFms(-1), Act::SmallFms(1)]);
        assert_eq!(darks(&mut crew), [true, true]);
    }
}
