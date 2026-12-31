// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::boxed::Box;
use std::string::String;
use std::vec::Vec;
use std::{format, vec};

use avionics_base::navdata::{NavDb, NavDbError, NavPoint};
use avionics_plan::{Here, Numbers, Plan, PlanCommand};

use super::*;
use crate::flight_plan::{FlightPlan, LEGS};
use crate::minimum_altitude::{Minimum, MinimumOf};
use crate::nearest::tests::{Mood, around, field};
use crate::setup::{NearAirports, North, Storage};
use crate::user_points::{Comment, Reference, UserPoint, UserPoints};

/// A crew without a plan, on the equator, to the north of which there are airports every two miles.
struct Crew {
    points: Box<UserPoints>,
    plan: Box<FlightPlan>,
    recent: Recent,
    database: crate::nearest::tests::Around,
    here: Here,
}

fn name(name: &str) -> Ident {
    Ident::new(name).unwrap()
}

impl Crew {
    fn new(airports: usize) -> Self {
        let fields = (1..=airports).map(|number| {
            let far = 2.0 * number as f64;
            field(&format!("K{number:02}"), far, 5_000.0)
        });
        Self {
            points: Box::default(),
            plan: Box::default(),
            recent: Recent::default(),
            database: around(fields.collect(), Vec::new()),
            here: Here {
                at: Some(LatLon::new(0.0, 0.0)),
            },
        }
    }

    /// With so many waypoints of its own.
    fn with_own(count: usize) -> Self {
        let mut crew = Self::new(0);
        for number in 0..count {
            let at = LatLon::new(number as f64, 0.0);
            assert!(crew.points.make(name(&format!("OWN{number:02}")), at));
        }
        crew
    }

    fn try_with<T>(&mut self, act: impl FnOnce(&Around<'_>) -> T) -> T {
        act(&Around {
            points: &mut self.points,
            plan: &mut self.plan,
            recent: &mut self.recent,
            active: None,
            database: &self.database,
            here: self.here,
            north: North::Magnetic,
            minimum: &mut Minimum::default(),
            minimum_of: &mut MinimumOf::default(),
            storage: &mut Storage::default(),
            airports: NearAirports::default().criteria(),
            by_satellites: true,
        })
    }

    /// Opens this list.
    fn open(&mut self, list: List) -> Lists {
        let place = List::ALL.iter().position(|one| *one == list).unwrap();
        self.try_with(|around| {
            let mut lists = Lists::open(around);
            lists.small(place as i8, around);
            lists
        })
    }
}

/// The identifiers in sight.
fn seen(lists: &Lists) -> Vec<String> {
    let idents = lists.shown.lines.iter().flatten();
    idents.map(|ident| String::from(ident.as_str())).collect()
}

/// How many are above, how many there are, and which is highlighted.
fn stands(lists: &Lists) -> (usize, usize, Option<usize>) {
    (lists.shown.above, lists.shown.all, lists.shown.selected)
}

/// The small ring goes from list to list and stops at both ends, with the cursor on the name of the list.
///
/// [2: FPL-225]
#[test]
fn the_small_ring_goes_through_the_lists() {
    let mut crew = Crew::new(5);
    let mut lists = crew.open(List::Plan);
    let mut turn = |clicks| {
        crew.try_with(|around| lists.small(clicks, around));
        assert_eq!((lists.shown.selected, lists.chosen()), (None, None));
        lists.shown.list.name()
    };
    let names = [0, 1, 1, 1, 1, -1, -1, -127, 127].map(&mut turn);
    assert_eq!(
        names,
        [
            "Flight Plan",
            "Nearest",
            "Recent",
            "User",
            "User",
            "Recent",
            "Nearest",
            "Flight Plan",
            "User",
        ]
    );
}

/// Four are in sight, and the list moves with the cursor and not without need. It stops at the last, and goes
/// back from the first to the name of the list.
///
/// [2: FPL-225]
#[test]
fn the_large_ring_goes_through_the_waypoints() {
    let mut crew = Crew::with_own(6);
    let mut lists = crew.open(List::User);
    assert_eq!(seen(&lists), ["OWN00", "OWN01", "OWN02", "OWN03"]);
    for (clicks, above, selected) in [
        (0, 0, None),
        (1, 0, Some(0)),
        (3, 0, Some(3)),
        (1, 1, Some(4)),
        (-1, 1, Some(3)),
        (127, 2, Some(5)),
        (-3, 2, Some(2)),
        (-1, 1, Some(1)),
        (-2, 0, None),
        (-1, 0, None),
    ] {
        crew.try_with(|around| lists.large(clicks, around));
        assert_eq!(stands(&lists), (above, 6, selected), "{clicks}");
        let chosen = lists.chosen().map(|chosen| chosen.at.lat_deg);
        assert_eq!(chosen, selected.map(|place| place as f64));
    }
}

/// An empty list keeps the cursor on its name, and there is nothing to take.
#[test]
fn an_empty_list_has_nothing_to_choose() {
    for list in List::ALL {
        let mut crew = Crew::new(0);
        let mut lists = crew.open(list);
        crew.try_with(|around| {
            lists.large(2, around);
            assert_eq!(stands(&lists), (0, 0, None));
            assert_eq!(lists.confirm(around), Taken::Nothing);
        });
        let nobody = (list == List::Nearest).then_some(Nobody::NoneNear);
        assert_eq!((lists.shown.nobody, lists.shown.may_lack), (nobody, false));
    }
}

/// There are 25 at most, and they keep their order while the aircraft flies on.
///
/// [2: FPL-226]
#[test]
fn the_nearest_are_those_from_where_the_lists_were_opened() {
    let mut crew = Crew::new(40);
    let mut lists = crew.open(List::Nearest);
    assert_eq!(seen(&lists), ["K01", "K02", "K03", "K04"]);
    assert_eq!(stands(&lists), (0, 25, None));
    crew.here.at = Some(LatLon::new(1.0, 0.0));
    crew.try_with(|around| lists.large(127, around));
    // Two miles from one to the next.
    assert_eq!(seen(&lists), ["K22", "K23", "K24", "K25"]);
    crew.try_with(|around| lists.large(-23, around));
    assert_eq!(seen(&lists), ["K02", "K03", "K04", "K05"]);
    let taken = crew.try_with(|around| lists.confirm(around));
    let Taken::It(listed) = taken else {
        panic!("{taken:?}")
    };
    assert_eq!((listed.waypoint.ident, listed.leg), (name("K02"), None));
}

/// Nobody takes an empty list for the truth when it is none.
///
/// [2: WPT-108]
#[test]
fn why_there_is_no_nearest_one_is_told() {
    for (mood, airports, nobody, may_lack) in [
        (Mood::Tells, 0, Some(Nobody::NoneNear), false),
        (Mood::Tells, 2, None, false),
        (Mood::IsPartial, 0, Some(Nobody::NoneListed), false),
        (Mood::IsPartial, 2, None, false),
        (Mood::LeavesOut, 1, Some(Nobody::Unreadable), false),
        (Mood::LeavesOut, 2, None, true),
        (
            Mood::Fails(NavDbError::Unreadable),
            2,
            Some(Nobody::Unreadable),
            false,
        ),
        (
            Mood::Fails(NavDbError::Missing),
            2,
            Some(Nobody::Unreadable),
            false,
        ),
    ] {
        let mut crew = Crew::new(airports);
        crew.database.mood.set(mood);
        let lists = crew.open(List::Nearest);
        assert_eq!(
            (lists.shown.nobody, lists.shown.may_lack),
            (nobody, may_lack)
        );
        assert_eq!(lists.shown.all == 0, nobody.is_some());
    }
    let mut crew = Crew::new(2);
    crew.here.at = None;
    assert_eq!(
        crew.open(List::Nearest).shown.nobody,
        Some(Nobody::NoPosition)
    );
}

/// The place is that of the first list, also when the crew comes to the nearest from another one later.
///
/// [2: FPL-226 normal]
#[test]
fn the_nearest_do_not_change_on_the_way_through_the_other_lists() {
    let mut crew = Crew::new(40);
    let mut lists = crew.open(List::Recent);
    crew.here.at = Some(LatLon::new(1.0, 0.0));
    crew.try_with(|around| lists.small(-1, around));
    assert_eq!(seen(&lists), ["K01", "K02", "K03", "K04"]);
}

/// What the database has given before it fails need not be the nearest.
///
/// [2: WPT-108 failure]
#[test]
fn a_list_that_breaks_off_is_not_shown() {
    let mut crew = Crew::new(3);
    crew.database.mood.set(Mood::BreaksOff);
    let mut lists = crew.open(List::Nearest);
    crew.try_with(|around| lists.large(2, around));
    assert_eq!((seen(&lists), stands(&lists)), (vec![], (0, 0, None)));
    assert_eq!(lists.shown.nobody, Some(Nobody::Unreadable));
    assert_eq!(lists.chosen(), None);

    // It breaks off after the crew has highlighted the first one, which it still gives.
    crew.database.mood.set(Mood::Tells);
    let mut lists = crew.open(List::Nearest);
    crew.try_with(|around| lists.large(1, around));
    assert!(lists.chosen().is_some());
    crew.database.mood.set(Mood::BreaksOff);
    let Taken::Changed(now) = crew.try_with(|around| lists.confirm(around)) else {
        panic!("it was taken")
    };
    assert_eq!(
        (seen(&now), now.shown.nobody),
        (vec![], Some(Nobody::Unreadable))
    );
}

/// The database fails before the crew confirms, or the other display deletes the waypoint. The list is shown as it
/// is then with the cursor on its name, and nothing is taken, however often the crew confirms.
///
/// [2: FPL-226]
#[test]
fn what_is_no_longer_there_is_not_taken() {
    let mut crew = Crew::new(2);
    let mut lists = crew.open(List::Nearest);
    crew.try_with(|around| lists.large(1, around));
    crew.database.mood.set(Mood::Fails(NavDbError::Unreadable));
    let Taken::Changed(now) = crew.try_with(|around| lists.confirm(around)) else {
        panic!("it was taken")
    };
    assert_eq!(
        (stands(&now), now.shown.nobody),
        ((0, 0, None), Some(Nobody::Unreadable))
    );

    let mut crew = Crew::with_own(3);
    let mut lists = crew.open(List::User);
    crew.try_with(|around| lists.large(3, around));
    crew.points.delete(name("OWN02"));
    let Taken::Changed(now) = crew.try_with(|around| lists.confirm(around)) else {
        panic!("it was taken")
    };
    assert_eq!(
        (seen(&now), stands(&now)),
        (vec!["OWN00".into(), "OWN01".into()], (0, 2, None))
    );
    let taken = crew.try_with(|around| now.confirm(around));
    assert_eq!(taken, Taken::Nothing);
}

/// The other display deletes or makes one before it. The highlight belongs to the waypoint and not to its line.
///
/// [2: FPL-226]
#[test]
fn the_highlight_stays_with_its_waypoint() {
    let highlighted = |lists: &Lists| lists.chosen().unwrap().ident;
    for clicks in [0, 1, -1] {
        let mut crew = Crew::with_own(5);
        let mut lists = crew.open(List::User);
        crew.try_with(|around| lists.large(3, around));
        assert_eq!(highlighted(&lists), name("OWN02"));
        crew.points.delete(name("OWN00"));
        if clicks == 0 {
            let taken = crew.try_with(|around| lists.confirm(around));
            let Taken::It(listed) = taken else {
                panic!("{taken:?}")
            };
            assert_eq!(listed.waypoint.ident, name("OWN02"));
        } else {
            crew.try_with(|around| lists.large(clicks, around));
            let next = if clicks > 0 { "OWN03" } else { "OWN01" };
            assert_eq!(highlighted(&lists), name(next));
        }
    }
}

/// Two waypoints have one name. Each of them is highlighted in its turn, and taken.
///
/// [2: FPL-226 normal]
#[test]
fn of_two_with_one_name_it_is_the_highlighted_one() {
    let mut crew = Crew::new(0);
    let there = [("SAME", 1.0), ("SAME", 2.0), ("LAST", 3.0)];
    for (ident, north_deg) in there.into_iter().rev() {
        crew.recent.remember(fix(ident, north_deg));
    }
    let mut lists = crew.open(List::Recent);
    for (ident, north_deg) in there {
        crew.try_with(|around| lists.large(1, around));
        let taken = crew.try_with(|around| lists.confirm(around));
        let Taken::It(Listed { waypoint, .. }) = taken else {
            panic!("{taken:?}")
        };
        assert_eq!(waypoint, fix(ident, north_deg));
    }
}

fn fix(ident: &str, north_deg: f64) -> Waypoint {
    let point = NavPoint::new(name(ident), PointKind::Fix, LatLon::new(north_deg, 0.0));
    Waypoint::of_the_database(&point, &around(Vec::new(), Vec::new()) as &dyn NavDb)
}

/// The last one is the first, each stands there once, and the oldest falls out.
///
/// [2: FPL-224]
#[test]
fn the_last_waypoints_that_were_taken_are_listed() {
    let mut crew = Crew::new(0);
    for number in 0..25 {
        crew.recent.remember(fix(&format!("F{number:02}"), 1.0));
    }
    crew.recent.remember(fix("F20", 1.0));
    // Another one of the same name is another one.
    crew.recent.remember(fix("F21", 2.0));
    let mut lists = crew.open(List::Recent);
    assert_eq!(seen(&lists), ["F21", "F20", "F24", "F23"]);
    crew.try_with(|around| lists.large(127, around));
    assert_eq!(
        seen(&lists),
        ["F09", "F08", "F07", "F06"].map(String::from)[..].to_vec()
    );
    assert_eq!(stands(&lists), (16, 20, Some(19)));
}

/// Those farther than 200 miles are not listed.
///
/// [2: FPL-226]
#[test]
fn an_airport_out_of_reach_is_not_listed() {
    let mut crew = Crew::new(2);
    let far = [("KNEAR", 199.0), ("KFAR", 201.0)];
    let far = far.map(|(ident, far)| field(ident, far, 5_000.0));
    crew.database = around(far.to_vec(), Vec::new());
    assert_eq!(seen(&crew.open(List::Nearest)), ["KNEAR"]);
}

/// One of the crew stands there as it is now, and no longer than it is there.
///
/// [2: FPL-224]
#[test]
fn a_waypoint_of_the_crew_is_listed_as_it_is_now() {
    let mut crew = Crew::with_own(2);
    for own in crew.points.all() {
        crew.recent.remember(Waypoint::of_the_crew(own));
    }
    assert_eq!(seen(&crew.open(List::Recent)), ["OWN01", "OWN00"]);
    crew.points.delete(name("OWN00"));
    crew.points.delete(name("OWN01"));
    assert!(crew.points.add(UserPoint {
        ident: name("OWN01"),
        at: LatLon::new(5.0, 5.0),
        reference: Reference::Place,
        comment: Comment::new("moved").unwrap(),
        is_temporary: false,
    }));
    let mut lists = crew.open(List::Recent);
    crew.try_with(|around| lists.large(1, around));
    let chosen = lists.chosen().unwrap();
    assert_eq!(
        (stands(&lists).1, chosen.at.lat_deg, &*chosen.name),
        (1, 5.0, "moved")
    );
    // Taken again it does not stand there twice.
    let chosen = *chosen;
    crew.recent.remember(chosen);
    assert_eq!(seen(&crew.open(List::Recent)), ["OWN01"]);
}

/// A waypoint of the crew in the plan has the comment that the crew has given it since, and the leg to it is told.
///
/// [2: FPL-227 normal]
#[test]
fn the_list_of_the_plan_tells_the_leg_and_the_comment() {
    let mut crew = Crew::new(0);
    let at = LatLon::new(0.5, 0.0);
    let set = |crew: &mut Crew, at, comment| {
        crew.points.delete(name("POND"));
        assert!(crew.points.add(UserPoint {
            ident: name("POND"),
            at,
            reference: Reference::Place,
            comment: Comment::new(comment).unwrap(),
            is_temporary: false,
        }));
    };
    set(&mut crew, at, "Pond");
    let pond = Waypoint::of_the_crew(crew.points.get(name("POND")).unwrap());
    let far = fix("FAR", 1.0);
    let both = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.add(far.point(), numbers)?;
        plan.add(pond.point(), numbers)
    };
    crew.plan.change(&both).unwrap();
    let legs = |crew: &Crew| -> Vec<_> {
        let legs = crew.plan.navigation().plan().legs().iter();
        legs.map(|leg| leg.id()).collect()
    };
    let last = legs(&crew)[1];
    crew.plan
        .command_at(&PlanCommand::Activate(last), crew.here);
    let take = |crew: &mut Crew| {
        let mut lists = crew.open(List::Plan);
        assert_eq!(seen(&lists), ["FAR", "POND"]);
        crew.try_with(|around| {
            lists.large(2, around);
            let Taken::It(listed) = lists.confirm(around) else {
                panic!("it was not taken")
            };
            (listed.leg, String::from(&*listed.waypoint.name))
        })
    };
    set(&mut crew, at, "Our pond");
    assert_eq!(take(&mut crew), (Some(last), "Our pond".into()));
    // Another place under the same name is another waypoint, whose comment does not belong to that of the plan.
    set(&mut crew, LatLon::new(5.0, 0.0), "Moved");
    assert_eq!(take(&mut crew), (Some(last), "Pond".into()));
}
