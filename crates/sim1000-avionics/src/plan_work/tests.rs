// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

mod displays;
mod failing;
mod found;
mod menu;

use std::boxed::Box;
use std::string::String;
use std::vec::Vec;

use avionics_base::earth::LatLon;
use avionics_base::navdata::{EmptyNavDb, NavDb, PointKind};
use avionics_base::readings::Degrees;
use avionics_plan::{Here, PlanCommand, PlanLeg};

use super::*;
use crate::dead_reckoning::Placed;
use crate::flight_plan::LEGS;
use crate::flight_plan::tests::two_points;
use crate::minimum_altitude::{Minimum, MinimumOf};
use crate::navigation_status::Ahead;
use crate::plan_list::PlanList;
use crate::setup::{NearAirports, North, Storage};
use crate::submenu::Recent;
use crate::user_points::UserPoints;

/// The deck without its displays, and what one of them does.
struct Tried {
    work: PlanWork,
    points: Box<UserPoints>,
    plan: Box<FlightPlan>,
    recent: Recent,
    database: Box<dyn NavDb>,
    here: Here,
}

fn name(name: &str) -> Ident {
    Ident::new(name).unwrap()
}

/// Neither the place of the aircraft nor the variation is known.
const NOWHERE: (Here, Option<Degrees>) = (Here { at: None }, None);

impl Tried {
    /// From AAAA over ONE and TWO to BBBB, with the cursor on, and two waypoints of the crew.
    fn new() -> Self {
        let mut tried = Self::empty();
        tried.plan.change(&two_points).unwrap();
        tried
    }

    fn empty() -> Self {
        let mut points = Box::<UserPoints>::default();
        assert!(points.make(name("BARN"), LatLon::new(1.5, 0.1)));
        assert!(points.make(name("B"), LatLon::new(1.6, 0.1)));
        let mut work = PlanWork::default();
        work.open();
        Self {
            work,
            points,
            plan: Box::default(),
            recent: Recent::default(),
            database: Box::new(EmptyNavDb),
            here: Here {
                at: Some(LatLon::new(0.5, 0.0)),
            },
        }
    }

    fn with(&mut self, act: impl FnOnce(&mut PlanWork, &mut Around<'_>)) {
        let mut around = Around {
            points: &mut self.points,
            plan: &mut self.plan,
            recent: &mut self.recent,
            active: None,
            database: &*self.database,
            here: self.here,
            north: North::Magnetic,
            minimum: &mut Minimum::default(),
            minimum_of: &mut MinimumOf::default(),
            storage: &mut Storage::default(),
            airports: NearAirports::default().criteria(),
        };
        act(&mut self.work, &mut around);
    }

    fn large(&mut self, clicks: i8) {
        self.with(|work, around| work.large(clicks, around));
    }

    fn small(&mut self, clicks: i8) {
        self.with(|work, around| work.small(clicks, around));
    }

    fn enter(&mut self) {
        let at = self.here.at;
        self.with(|work, around| work.enter(around, at));
    }

    fn clear(&mut self) -> bool {
        self.work.clear(self.plan.navigation())
    }

    /// Enters a name of one letter, which is so many clicks from the blank.
    fn letter(&mut self, clicks: i8) {
        self.small(1);
        self.small(clicks);
        self.enter();
    }

    /// Where the cursor stands, by name.
    fn at(&self) -> String {
        match self.work.spot(self.plan.navigation()) {
            None => String::from("nowhere"),
            Some(Spot::Room) => String::from("room"),
            Some(Spot::Comment) => String::from("name"),
            Some(Spot::Procedure(kind)) => std::format!("{kind:?}"),
            Some(Spot::Leg(id)) => {
                let mut legs = self.plan.navigation().plan().legs().iter();
                let leg = legs.find(|leg| leg.id() == id).unwrap();
                String::from(leg.ends_at().unwrap().ident.as_str())
            }
        }
    }

    fn names(&self) -> Vec<String> {
        let legs = self.plan.navigation().plan().legs().iter();
        let ident = legs.map(|leg| leg.ends_at().unwrap().ident);
        ident.map(|ident| String::from(ident.as_str())).collect()
    }

    fn window(&self) -> Option<PlanWindow> {
        self.work.window(Placed::Measured(NOWHERE), false)
    }

    fn asks(&self) -> Option<(PlanQuestion, bool)> {
        match self.window()? {
            PlanWindow::Question { what, is_yes } => Some((what, is_yes)),
            _ => None,
        }
    }
}

/// It goes over the points and the line for another one, past the headings, to the name above them, and not beyond
/// either end.
///
/// [2: FPL-042]
#[test]
fn the_large_ring_leads_the_cursor_over_the_points() {
    let mut tried = Tried::new();
    let mut seen = Vec::new();
    for clicks in [0, 1, 1, 1, 1, 1, -3, -127, 127] {
        tried.large(clicks);
        seen.push(tried.at());
    }
    let expected = [
        "AAAA", "ONE", "TWO", "room", "BBBB", "BBBB", "ONE", "name", "BBBB",
    ];
    assert_eq!(seen, expected);
    tried.work.leave();
    tried.large(1);
    assert_eq!(tried.at(), "nowhere");
    tried.small(3);
    assert_eq!(tried.window(), None);

    // Where the plan has nothing yet, only a point of the crew can be entered.
    let mut empty = Tried::empty();
    for (clicks, at) in [(0, "room"), (1, "room"), (-1, "name"), (1, "room")] {
        empty.large(clicks);
        assert_eq!(empty.at(), at);
    }
}

/// It begins on the active leg.
///
/// [2: FPL-042]
#[test]
fn the_cursor_begins_on_the_active_leg() {
    let mut tried = Tried::new();
    let two = tried.plan.navigation().plan().legs()[2].id();
    tried.plan.command(&PlanCommand::Activate(two));
    assert_eq!(tried.at(), "TWO");
    tried.large(-1);
    assert_eq!(tried.at(), "ONE");
    // Off and on again, it is back there.
    tried.work.push();
    assert_eq!(tried.at(), "nowhere");
    tried.work.push();
    assert_eq!(tried.at(), "TWO");
}

/// The list shows its line, and moves no further than that needs.
///
/// [2: FPL-043]
#[test]
fn the_line_of_the_cursor_is_always_shown() {
    let mut tried = Tried::new();
    let shown = |tried: &Tried| {
        let spot = tried.work.spot(tried.plan.navigation());
        let list = PlanList::<4>::of(
            &tried.plan,
            North::Magnetic,
            Placed::Measured(tried.here),
            spot,
            true,
        );
        let cursor = list.cursor.unwrap();
        assert!(cursor.is_dark);
        (list.above, cursor.line)
    };
    // The eight lines: a heading, AAAA, a heading, ONE, TWO, the room, a heading, BBBB.
    let mut seen = Vec::new();
    for clicks in [0, 1, 1, 1, 1] {
        tried.large(clicks);
        seen.push(shown(&tried));
    }
    assert_eq!(seen, [(0, 1), (0, 3), (1, 4), (2, 5), (4, 7)]);
    let one = tried.plan.navigation().plan().legs()[3].id();
    tried.plan.command(&PlanCommand::Activate(one));
    tried.large(-127);
    tried.large(1);
    assert_eq!(shown(&tried), (1, 1));
}

/// The next leg becomes active while the crew enters a name with the cursor at ONE. The point is put there all the
/// same. The cursor follows the active leg again when the entry is given up.
///
/// [2: FPL-088]
#[test]
fn a_leg_that_becomes_active_does_not_move_an_entry() {
    let mut tried = Tried::new();
    let ids: Vec<_> = tried
        .plan
        .navigation()
        .plan()
        .legs()
        .iter()
        .map(PlanLeg::id)
        .collect();
    tried.plan.command(&PlanCommand::Activate(ids[1]));
    assert_eq!(tried.at(), "ONE");
    tried.small(3);
    tried.plan.command(&PlanCommand::Activate(ids[2]));
    assert_eq!(tried.at(), "ONE");
    assert!(tried.clear());
    assert_eq!(tried.at(), "TWO");
    tried.plan.command(&PlanCommand::Activate(ids[1]));
    tried.small(3);
    tried.plan.command(&PlanCommand::Activate(ids[2]));
    tried.enter();
    assert_eq!(tried.at(), "ONE");
    assert_eq!(tried.names(), ["AAAA", "B", "ONE", "TWO", "BBBB"]);
}

/// The first click opens an empty entry. The new point comes above the cursor, which stays where it is, so
/// that the next one follows.
///
/// [2: FPL-088] [2: FPL-085]
#[test]
fn a_waypoint_of_the_crew_comes_before_the_one_at_the_cursor() {
    let mut tried = Tried::new();
    tried.large(2);
    tried.small(1);
    let Some(PlanWindow::Entry { search, found, .. }) = tried.window() else {
        panic!("{:?}", tried.window());
    };
    assert_eq!((search, found), (Search::of(Entry::of(None)), None));
    // The A behind the B brings the rest of BARN.
    for clicks in [2, 1] {
        tried.small(clicks);
        tried.large(1);
    }
    let Some(PlanWindow::Entry { found, .. }) = tried.window() else {
        panic!("{:?}", tried.window());
    };
    assert_eq!(found.unwrap().waypoint.ident, name("BARN"));
    tried.enter();
    assert_eq!(tried.window(), None);
    assert_eq!(tried.names(), ["AAAA", "ONE", "BARN", "TWO", "BBBB"]);
    assert_eq!(tried.at(), "TWO");
    // Three clicks at once open it and turn twice, to a B.
    tried.small(3);
    tried.enter();
    assert_eq!(tried.names(), ["AAAA", "ONE", "BARN", "B", "TWO", "BBBB"]);

    // Below the points of the crew.
    tried.large(1);
    assert_eq!(tried.at(), "room");
    tried.letter(2);
    let names = tried.names();
    assert_eq!(names, ["AAAA", "ONE", "BARN", "B", "TWO", "B", "BBBB"]);

    // Into an empty plan they come in their order too.
    let mut empty = Tried::empty();
    assert!(empty.points.make(name("C"), LatLon::new(1.7, 0.1)));
    for clicks in [2, 3] {
        empty.letter(clicks);
        assert_eq!(empty.at(), "room");
    }
    assert_eq!(empty.names(), ["B", "C"]);
}

/// [2: WPT-094 normal] [2: WPT-095]
#[test]
fn a_name_that_nobody_knows_becomes_a_waypoint_where_the_aircraft_is() {
    let mut tried = Tried::new();
    tried.large(1);
    let question = |is_yes| Some((PlanQuestion::Make(name("C")), is_yes));
    tried.letter(3);
    assert_eq!(tried.asks(), question(true));
    // No, by the knob, and by the key that takes back.
    tried.large(1);
    assert_eq!(tried.asks(), question(false));
    tried.enter();
    assert_eq!(tried.window(), None);
    tried.letter(3);
    assert!(tried.clear());
    assert_eq!((tried.window(), tried.names().len()), (None, 4));
    assert!(tried.points.get(name("C")).is_none());

    // The ring leads back to yes.
    tried.letter(3);
    tried.large(1);
    tried.large(0);
    assert_eq!(tried.asks(), question(false));
    tried.small(-1);
    assert_eq!(tried.asks(), question(true));
    tried.enter();
    assert_eq!(tried.names(), ["AAAA", "C", "ONE", "TWO", "BBBB"]);
    let made = tried.points.get(name("C")).unwrap().at;
    assert_eq!(Some(made), tried.here.at);
    let point = tried.plan.navigation().plan().legs()[1].point().unwrap();
    assert_eq!((point.at, point.kind), (made, PointKind::User));
}

/// [2: WPT-094 failure]
#[test]
fn without_a_place_for_it_none_is_made() {
    let mut tried = Tried::new();
    tried.here = Here::default();
    tried.letter(3);
    tried.enter();
    assert_eq!((tried.window(), tried.names().len()), (None, 4));
    assert!(tried.points.get(name("C")).is_none());
}

/// B lies a degree north of the aircraft, and magnetic north ten degrees west of true north.
#[test]
fn the_way_to_the_waypoint_is_told_as_far_as_it_is_known() {
    let mut tried = Tried::new();
    tried.small(3);
    let way = |tried: &Tried, at, east| {
        let ground = Placed::Measured((Here { at }, east));
        match tried.work.window(ground, false) {
            Some(PlanWindow::Entry { way, .. }) => way.measured().unwrap(),
            other => panic!("{other:?}"),
        }
    };
    let (south, west) = (Some(LatLon::new(0.6, 0.1)), Some(Degrees(-10.0)));
    let told = way(&tried, south, west);
    assert!((told.distance_nm.unwrap() - 60.0).abs() < 0.1);
    assert!((told.bearing.unwrap().0 - 10.0).abs() < 0.01);
    assert_eq!(way(&tried, south, None).bearing, None);
    assert_eq!(way(&tried, None, west), Ahead::default());
    // Without a letter there is no waypoint to which it could lead.
    let mut empty = Tried::new();
    empty.small(1);
    assert_eq!(way(&empty, south, west), Ahead::default());
}

/// An entry without a letter does nothing, and the key that takes back closes one.
#[test]
fn an_entry_can_be_left() {
    let mut tried = Tried::new();
    tried.large(1);
    tried.small(1);
    tried.enter();
    assert_eq!((tried.window(), tried.names().len()), (None, 4));
    tried.small(3);
    assert!(tried.window().is_some());
    assert!(tried.clear());
    assert_eq!((tried.window(), tried.at()), (None, String::from("ONE")));
    // Nor does the key that confirms, or no click.
    tried.enter();
    tried.small(0);
    assert_eq!((tried.window(), tried.names().len()), (None, 4));
}

/// [2: FPL-098]
#[test]
fn a_point_goes_out_when_the_crew_confirms_it() {
    let mut tried = Tried::new();
    tried.large(1);
    let question = |is_yes| Some((PlanQuestion::Remove(name("ONE")), is_yes));
    assert!(tried.clear());
    assert_eq!(tried.asks(), question(true));
    assert!(tried.clear());
    assert_eq!(tried.asks(), None);
    assert!(tried.clear());
    tried.large(1);
    assert_eq!(tried.asks(), question(false));
    tried.enter();
    assert_eq!((tried.asks(), tried.names().len()), (None, 4));
    assert!(tried.clear());
    tried.enter();
    assert_eq!(tried.names(), ["AAAA", "TWO", "BBBB"]);
    // The cursor is where the next one stands now, and after the last one on the line below.
    assert_eq!(tried.at(), "TWO");
    tried.clear();
    tried.enter();
    assert_eq!((tried.names().len(), tried.at()), (2, String::from("room")));
    // There is nothing to take out here.
    assert!(!tried.clear());
    assert_eq!(tried.window(), None);
}

/// [2: FPL-097]
#[test]
fn without_the_point_that_is_flown_to_it_is_still_flown_to() {
    let mut tried = Tried::new();
    let one = tried.plan.navigation().plan().legs()[1].id();
    tried
        .plan
        .command_at(&PlanCommand::Activate(one), tried.here);
    tried.clear();
    tried.enter();
    assert_eq!(tried.names(), ["AAAA", "TWO", "BBBB"]);
    let active = tried.plan.navigation().active().unwrap();
    assert!(active.direct().is_some());
    assert_eq!(active.leg().ends_at().unwrap().ident, name("ONE"));
}

/// [2: FPL-096] [2: FPL-087]
#[test]
fn what_the_plan_does_not_allow_is_said() {
    let mut tried = Tried::new();
    let told = |fault| Some(PlanWindow::Fault(fault));
    // Nothing leads to where the plan begins, so nothing can come before it.
    tried.letter(2);
    assert_eq!(tried.window(), told(PlanFault::Invalid));
    // Nothing else happens until it is closed.
    tried.large(1);
    tried.small(1);
    assert_eq!(tried.window(), told(PlanFault::Invalid));
    tried.enter();
    assert_eq!((tried.window(), tried.at()), (None, String::from("AAAA")));

    tried.large(1);
    while tried.names().len() < LEGS {
        // One after the other, since none can follow itself.
        let clicks = if tried.names().len().is_multiple_of(2) {
            2
        } else {
            3
        };
        if tried.points.get(name("C")).is_none() {
            assert!(tried.points.make(name("C"), LatLon::new(1.7, 0.1)));
        }
        tried.letter(clicks);
        assert_eq!(tried.window(), None);
    }
    for clicks in [2, 3] {
        tried.letter(clicks);
        if tried.window() == told(PlanFault::Full) {
            break;
        }
        // It would have stood beside itself.
        assert_eq!(tried.window(), told(PlanFault::Invalid));
        assert!(tried.clear());
    }
    assert_eq!(tried.window(), told(PlanFault::Full));
    assert_eq!(tried.names().len(), LEGS);
    assert!(tried.clear());
    assert_eq!(tried.window(), None);
}

/// Another display may take out the point at the cursor, or that about which this one asks.
///
/// [2: FPL-098 failure]
#[test]
fn a_point_that_has_gone_is_said_to_be_none() {
    let mut tried = Tried::new();
    tried.large(1);
    tried.clear();
    let one = tried.plan.navigation().plan().legs()[1].id();
    tried.plan.command(&PlanCommand::Remove(one));
    tried.enter();
    let fault = Some(PlanWindow::Fault(PlanFault::Invalid));
    assert_eq!(tried.window(), fault);
    tried.enter();
    assert_eq!(tried.at(), "AAAA");
}
