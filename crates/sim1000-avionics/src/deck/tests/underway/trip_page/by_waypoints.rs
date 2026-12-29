// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The way between two waypoints that the crew chooses.

use super::*;

impl Planner {
    /// Enters these letters in the field at the cursor.
    fn name(&mut self, name: &str) {
        self.work(&[Act::SmallFms(1)]);
        for (place, want) in name.bytes().enumerate() {
            if place > 0 {
                self.work(&[Act::LargeFms(1)]);
            }
            for _ in 0..40 {
                let Entry::Name(entry) = self.page().cursor.unwrap().entry else {
                    panic!("{:?}", self.page().cursor);
                };
                assert_eq!(entry.place, place);
                if entry.letters[place] == want {
                    break;
                }
                self.work(&[Act::SmallFms(1)]);
            }
        }
    }
}

/// [2: TRP-011] [2: TRP-017] [2: TRP-037]
#[test]
fn two_names_make_a_way() {
    let mut planner = Planner::new(&[]);
    planner.work(&[BY_WAYPOINTS]);
    assert_eq!(planner.field(), Some(Field::From));
    assert_eq!(planner.ends(), [String::new(), String::new()]);
    planner.name("KAAO");
    // The letters say nothing before they are confirmed.
    assert_eq!(planner.ends()[0], "");
    planner.work(&[Act::Enter]);
    assert_eq!(
        (planner.field(), planner.ends()[0].as_str()),
        (Some(Field::To), "KAAO")
    );
    assert_eq!(planner.trip().distance, None);
    planner.name("KAAAA");
    planner.work(&[Act::Enter]);
    assert_eq!(planner.ends(), ["KAAO", "KAAAA"]);
    let trip = planner.trip();
    near(trip.distance, 60.0, 0.5);
    assert_eq!(trip.track, Some(350));
    assert_eq!(minutes(trip.arrival), Some(12 * 60 + 30));
    // Behind the second there is no field in this mode.
    assert_eq!(planner.field(), Some(Field::To));
}

/// [2: TRP-037]
#[test]
fn of_several_with_one_name_the_crew_chooses() {
    let mut planner = Planner::new(&[]);
    planner.flight.says.nose_deg = Some(350.0);
    planner.flight.says.east_deg = Some(10.0);
    planner.work(&[BY_WAYPOINTS]);
    planner.name("IA");
    planner.work(&[Act::Enter]);
    let page = planner.page();
    let all = page.duplicates.unwrap();
    assert_eq!(all.lines.iter().flatten().count(), 3);
    let way = page.way.either();
    near(way.distance_nm, 120.0, 0.5);
    near(way.bearing.map(|bearing| bearing.0), 350.0, 0.5);
    planner.work(&[Act::SmallFms(1)]);
    near(planner.page().way.either().distance_nm, 300.0, 1.0);
    // The key that takes back closes the window alone.
    planner.work(&[Act::Clear, Act::ClearReleased]);
    assert_eq!(planner.page().duplicates, None);
    assert!(matches!(
        planner.page().cursor.unwrap().entry,
        Entry::Name(_)
    ));
    planner.work(&[Act::Enter]);
    planner.work(&[Act::LargeFms(1), Act::Enter]);
    assert_eq!(
        (planner.page().duplicates, planner.field()),
        (None, Some(Field::To))
    );
    assert!(planner.choose("Set WPT to Present Position"));
    near(planner.trip().distance, 300.0, 1.0);
}

/// The way follows the aircraft.
///
/// [2: TRP-038] [2: TRP-043]
#[test]
fn the_present_position_can_be_an_end() {
    let mut planner = Planner::new(&[]);
    assert!(!planner.choose("Set WPT to Present Position"));
    planner.work(&[BY_WAYPOINTS]);
    assert!(planner.choose("Set WPT to Present Position"));
    assert_eq!(
        (planner.field(), planner.ends()[0].as_str()),
        (Some(Field::To), "P.POS")
    );
    planner.name("KAAO");
    planner.work(&[Act::Enter]);
    near(planner.trip().distance, 60.0, 0.5);
    planner.flight.at = Some(LatLon::new(0.5, 0.0));
    planner.work(&[]);
    near(planner.trip().distance, 30.0, 0.5);
}

/// It is a choice of the crew as a waypoint is, which the next leg does not take away.
///
/// [2: TRP-043]
#[test]
fn the_present_position_stays_when_the_next_leg_begins() {
    let mut planner = Planner::new(&[&two_points]);
    planner.flight.activate(2);
    planner.work(&[BY_WAYPOINTS]);
    assert_eq!(planner.ends(), ["ONE", "TWO"]);
    assert!(planner.choose("Set WPT to Present Position"));
    planner.work(&[BY_PLAN]);
    planner.flight.activate(3);
    planner.work(&[BY_WAYPOINTS]);
    assert_eq!(planner.ends(), ["P.POS", "TWO"]);
}

/// [2: TRP-011] [2: TRP-035] [2: TRP-043]
#[test]
fn the_way_begins_as_the_active_leg() {
    let mut planner = Planner::new(&[&two_points]);
    planner.flight.activate(2);
    planner.work(&[
        Act::PushFms,
        Act::LargeFms(1),
        Act::SmallFms(1),
        BY_WAYPOINTS,
    ]);
    assert_eq!(planner.ends(), ["ONE", "TWO"]);
    // The plan stays as it was chosen, and no hand reaches it.
    assert_eq!(
        (planner.page().plan, planner.page().legs),
        (0, Legs::Leg(1))
    );
    planner.work(&[Act::LargeFms(-5)]);
    assert_eq!(planner.field(), Some(Field::From));
    // Ends that nobody has chosen are those of the leg that is flown when the crew comes back.
    planner.work(&[BY_PLAN]);
    planner.flight.activate(3);
    planner.work(&[BY_WAYPOINTS]);
    assert_eq!(planner.ends(), ["TWO", "BBBB"]);
    planner.flight.activate(2);
    planner.work(&[BY_WAYPOINTS]);
    // What the crew has chosen is not lost when the next leg begins.
    planner.name("KAAO");
    planner.work(&[Act::Enter]);
    planner.flight.activate(3);
    planner.work(&[BY_PLAN]);
    assert_eq!(planner.field(), None);
    planner.work(&[BY_WAYPOINTS]);
    assert_eq!(planner.ends(), ["KAAO", "TWO"]);
}

/// [2: TRP-011] [2: TRP-043]
#[test]
fn a_leg_that_begins_at_no_waypoint_begins_here() {
    let mut planner = Planner::new(&[&two_points]);
    let here = Here {
        at: planner.flight.at,
    };
    let plan = &mut planner.flight.deck.counted.plan;
    let leg = plan.navigation().plan().legs()[2].id();
    let direct = avionics_plan::Direct::default();
    plan.command_at(&PlanCommand::DirectTo { leg, direct }, here);
    planner.work(&[BY_WAYPOINTS]);
    assert_eq!(planner.ends(), ["P.POS", "TWO"]);
}

/// [2: TRP-037 invalid]
#[test]
fn a_name_that_nobody_has_stays_to_be_corrected() {
    let mut planner = Planner::new(&[]);
    planner
        .database
        .0
        .push((point("ZZ", PointKind::Vor, 1.0), ""));
    planner.work(&[BY_WAYPOINTS]);
    planner.name("X");
    planner.work(&[Act::Enter]);
    assert_eq!(
        (planner.field(), planner.ends()[0].as_str()),
        (Some(Field::From), "")
    );
    assert!(matches!(
        planner.page().cursor.unwrap().entry,
        Entry::Name(_)
    ));
}

/// A new edition of the database has it elsewhere when the crew confirms it.
///
/// [2: TRP-037 invalid]
#[test]
fn one_that_the_crew_has_not_seen_is_shown_first() {
    let mut planner = Planner::new(&[]);
    planner.work(&[BY_WAYPOINTS]);
    planner.name("KAAO");
    planner.database.0[0].0.at = LatLon::new(7.0, 0.0);
    planner.work(&[Act::Enter]);
    assert_eq!(
        (planner.field(), planner.ends()[0].as_str()),
        (Some(Field::From), "")
    );
    planner.work(&[Act::Enter]);
    assert_eq!(planner.field(), Some(Field::To));
    assert!(planner.choose("Set WPT to Present Position"));
    near(planner.trip().distance, 420.0, 1.0);
}

/// [2: TRP-037]
#[test]
fn the_softkey_takes_away_what_stands_over_the_page() {
    let mut planner = Planner::new(&[]);
    assert!(planner.display().window.is_some());
    planner.work(&[BY_WAYPOINTS]);
    assert_eq!(planner.display().window, None);
    planner.name("IA");
    planner.work(&[Act::Enter]);
    assert!(planner.page().duplicates.is_some());
    planner.work(&[BY_WAYPOINTS]);
    assert_eq!(planner.page().duplicates, None);
    planner.work(&[Act::Menu]);
    assert!(planner.display().menu.is_some());
    planner.work(&[MANUAL]);
    assert_eq!(planner.display().menu, None);
}
