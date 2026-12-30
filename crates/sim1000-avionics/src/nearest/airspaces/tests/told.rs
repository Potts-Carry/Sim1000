// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How high the airspaces are, what the database does not tell, and what is news.

use super::*;

const fn limit(published: PublishedLimit, above_sea_ft: Option<f64>) -> Limit {
    Limit {
        published,
        above_sea_ft,
    }
}

/// The aircraft in one with these limits, at this altitude and with that above standard pressure.
fn is_told([floor, ceiling]: [Limit; 2], [above_sea, pressure]: [Option<f64>; 2]) -> bool {
    is_told_above(
        Err(NavDbError::Missing),
        [floor, ceiling],
        [above_sea, pressure],
    )
}

/// The same above ground of this height.
fn is_told_above(
    ground_ft: Result<Option<f64>, NavDbError>,
    [floor, ceiling]: [Limit; 2],
    [above_sea, pressure]: [Option<f64>; 2],
) -> bool {
    let mut its = space("ITS", [-1.0, 1.0]);
    (its.floor, its.ceiling) = (floor, ceiling);
    let mut crew = Crew::among([its]);
    crew.sky.ground_ft = ground_ft;
    crew.heights = Heights {
        above_sea,
        pressure,
    };
    !crew.at(0.0).is_empty()
}

/// [2: ASP-010] [2: ASP-010 limit]
#[test]
fn the_buffer_makes_an_airspace_higher_and_lower() {
    let mut its = space("ITS", [5.0, 9.0]);
    (its.floor, its.ceiling) = (Limit::above_sea(2_000.0), Limit::above_sea(4_000.0));
    let mut crew = Crew::among([its]);
    for (buffer_ft, lowest, highest) in [(200, 1_800.0, 4_200.0), (500, 1_500.0, 4_500.0)] {
        crew.alerts.buffer_ft = buffer_ft;
        for (feet, is) in [
            (lowest - 1.0, false),
            (lowest, true),
            (3_000.0, true),
            (highest, true),
            (highest + 1.0, false),
        ] {
            crew.heights.above_sea = Some(feet);
            crew.at(0.0);
            assert_eq!(crew.airspaces.all().count() == 1, is, "{buffer_ft}: {feet}");
        }
    }
}

/// [2: ASP-026]
#[test]
fn a_flight_level_counts_by_standard_pressure() {
    let level = |level| limit(PublishedLimit::FlightLevel(level), None);
    let limits = [level(60), level(100)];
    // The altimeter of this day shows a thousand feet more.
    assert!(is_told(limits, [Some(10_900.0), Some(9_900.0)]));
    assert!(!is_told(limits, [Some(6_700.0), Some(5_700.0)]));
    assert!(!is_told(limits, [Some(9_200.0), Some(10_201.0)]));
}

/// The ground that counts is that beneath the aircraft. Where nobody knows that, the height for which the database
/// has worked it out does.
///
/// [2: ASP-026]
#[test]
fn a_limit_above_the_ground_counts_from_the_ground_beneath_the_aircraft() {
    let floor = limit(PublishedLimit::AboveGround(1_200.0), Some(1_900.0));
    let limits = [floor, ENDLESS];
    let at = |feet| [Some(feet), None];
    assert!(is_told_above(Ok(Some(3_000.0)), limits, at(4_001.0)));
    assert!(!is_told_above(Ok(Some(3_000.0)), limits, at(3_999.0)));
    for unknown in [Ok(None), Err(NavDbError::Missing)] {
        assert!(is_told_above(unknown, limits, at(1_701.0)));
        assert!(!is_told_above(unknown, limits, at(1_699.0)));
    }
}

/// [2: ASP-026]
#[test]
fn what_nobody_can_tell_keeps_no_airspace_back() {
    let low = Limit::above_sea(1_000.0);
    let level = limit(PublishedLimit::FlightLevel(20), Some(2_000.0));
    let untold = limit(PublishedLimit::Untold, None);
    let above_ground = limit(PublishedLimit::AboveGround(500.0), None);
    assert!(!is_told([SURFACE, low], [Some(9_000.0), None]));
    assert!(is_told([SURFACE, low], [None, Some(9_000.0)]));
    assert!(is_told([SURFACE, level], [Some(9_000.0), None]));
    assert!(is_told([SURFACE, untold], [Some(9_000.0), Some(9_000.0)]));
    assert!(is_told([above_ground, ENDLESS], [Some(0.0), Some(0.0)]));
}

/// [2: ASP-029]
#[test]
fn there_is_room_for_so_many_and_the_crew_hears_of_more() {
    let many = |count: usize| (0..count).map(|_| space("ONE", [-1.0, 1.0]));
    let mut crew = Crew::among(many(MOST));
    assert_eq!(crew.at(0.0).len(), MOST);
    assert!(!crew.airspaces.may_lack());
    let mut crew = Crew::among(many(MOST + 1));
    assert_eq!(crew.at(0.0).len(), MOST);
    assert!(crew.airspaces.may_lack());
}

/// [2: ASP-029]
#[test]
fn without_an_airspace_the_crew_is_told_why() {
    let nobody = |change: fn(&mut Crew)| {
        let mut crew = Crew::among([space("FAR", [50.0, 60.0])]);
        change(&mut crew);
        crew.asks(None);
        assert_eq!(crew.listed(), Vec::<String>::new());
        crew.airspaces.nobody()
    };
    assert_eq!(nobody(|_| ()), Nobody::NoneNear);
    assert_eq!(
        nobody(|crew| crew.sky.is_covered = false),
        Nobody::NoneListed
    );
    assert_eq!(nobody(|crew| crew.sky.left_out = 1), Nobody::Unreadable);
    assert_eq!(nobody(|crew| crew.ground.at = None), Nobody::NoPosition);
    let mut crew = Crew::among([]);
    crew.asks(Some(&EmptyNavDb));
    assert_eq!(crew.airspaces.nobody(), Nobody::NoneListed);
    assert!(!crew.airspaces.may_lack());
}

/// What was given before the database failed need not be all, nor the nearest.
///
/// [2: ASP-029]
#[test]
fn a_search_that_fails_leaves_no_list() {
    let mut crew = Crew::among([space("HERE", [-1.0, 1.0])]);
    crew.sky.ends = Err(NavDbError::Unreadable);
    assert_eq!(crew.at(0.0), Vec::<String>::new());
    assert_eq!(crew.airspaces.nobody(), Nobody::Unreadable);
    crew.sky.ends = Ok(());
    assert_eq!(crew.at(0.0), ["HERE Inside"]);
    // Where only what is ahead cannot be told, what is known stays, and something may be missing.
    crew.sky.all.push(space("AHEAD", [5.0, 6.0]));
    crew.sky.is_blind = true;
    assert_eq!(crew.at(0.0), ["HERE Inside"]);
    assert!(crew.airspaces.may_lack());
}

/// [2: ASP-029]
#[test]
fn the_database_is_asked_once_in_a_second_and_when_the_crew_has_changed_something() {
    let mut crew = Crew::among([space("HERE", [-1.0, 1.0])]);
    let follow = |crew: &mut Crew, later: Duration| {
        crew.now = crew.now.after(later);
        let by = (&crew.sky as &dyn NavDb, crew.now);
        let ground = Placed::Measured(crew.ground);
        crew.airspaces.follow(ground, crew.heights, crew.alerts, by);
        crew.sky.asked.get()
    };
    let step = Duration::from_millis(20);
    assert_eq!(follow(&mut crew, step), 1);
    for _ in 0..49 {
        assert_eq!(follow(&mut crew, step), 1);
    }
    assert_eq!(follow(&mut crew, step), 2);
    crew.alerts.buffer_ft = 300;
    assert_eq!(follow(&mut crew, step), 3);
    // Without a place it is not asked, and with one at once.
    let at = crew.ground.at.take();
    assert_eq!(follow(&mut crew, step), 3);
    assert_eq!(crew.listed(), Vec::<String>::new());
    crew.ground.at = at;
    assert_eq!(follow(&mut crew, step), 4);
    assert_eq!(crew.listed(), ["HERE Inside"]);
}

/// A message is for each of the four places, and comes anew for another airspace.
///
/// [2: ASP-030]
#[test]
fn another_airspace_in_the_same_place_is_news() {
    use Proximity::{Ahead, AheadNear, Inside};
    let mut crew = Crew::among([space("ONE", [0.0, 9.0]), space("TWO", [5.0, 9.0])]);
    crew.at(1.0);
    assert_eq!(
        crew.news(),
        [vec_of(&[Inside, Ahead]), vec_of(&[Inside, Ahead])]
    );
    crew.at(1.1);
    assert_eq!(crew.news(), [vec_of(&[Inside, Ahead]), Vec::new()]);
    crew.at(3.5);
    assert_eq!(
        crew.news(),
        [vec_of(&[Inside, AheadNear]), vec_of(&[AheadNear])]
    );
    crew.at(5.5);
    assert_eq!(crew.news(), [vec_of(&[Inside]), vec_of(&[Inside])]);
    // What it was not to hear of becomes news with the switch.
    crew.alerts.switch(AirspaceKind::ClassD, false);
    crew.at(5.6);
    assert_eq!(crew.news(), [Vec::new(), Vec::new()]);
    crew.alerts.switch(AirspaceKind::ClassD, true);
    crew.at(5.7);
    assert_eq!(crew.news(), [vec_of(&[Inside]), vec_of(&[Inside])]);
    // It is news for a step alone.
    let ground = Placed::Measured(crew.ground);
    let by = (&crew.sky as &dyn NavDb, crew.now);
    crew.airspaces.follow(ground, crew.heights, crew.alerts, by);
    assert_eq!(crew.news(), [vec_of(&[Inside]), Vec::new()]);
}

fn vec_of(all: &[Proximity]) -> Vec<Proximity> {
    all.into()
}
