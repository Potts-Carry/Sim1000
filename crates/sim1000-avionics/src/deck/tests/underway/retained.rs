// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The active plan of before comes back with the power, where the flight that it was made for has not begun yet.

use core::time::Duration;

use avionics_base::navdata::AltitudeLimit;
use avionics_base::readings::{Display as Told, Volts};
use avionics_plan::{CrewAltitude, PlanLeg, StoredPlan};

use super::*;
use crate::stored_plans::PlanComment;
use crate::stored_plans::tests::plan;
use crate::user_points::{Comment, Reference, UserPoint};
use crate::waypoint::Waypoint;

const TWELVE_HOURS: Duration = Duration::from_secs(12 * 3_600);

const ORIGIN: LatLon = LatLon::new(0.0, 0.0);

/// The airplane stands at the airport where the plan of the crew begins, and the crew has just made that.
fn parked() -> Flight {
    let mut flight = Flight::new(&[&two_points]);
    flight.says.on_ground = Some(true);
    flight.says.ground_kt = Some(0.0);
    flight.at = Some(ORIGIN);
    flight.step();
    flight.write_about_it("HOME");
    flight.step();
    flight
}

impl Flight {
    /// The crew changes the active plan.
    fn write_about_it(&mut self, comment: &str) {
        let plan = &mut self.deck.counted.plan;
        assert!(plan.rename(PlanComment::new(comment).unwrap()));
    }

    /// Goes on for so many steps with these supplies, from the left.
    fn powered(&mut self, supply: [f64; 2], steps: usize) {
        for _ in 0..steps {
            self.now = self.now.after(STEP);
            let (now, deck, last) = (self.now, &mut self.deck, self.events.last());
            let display = |volts, number| {
                let supply = Reading::<Volts>::measured(volts, Range::new(0.0, 40.0).unwrap());
                let told = Told {
                    supply,
                    ..Told::default()
                };
                Message::measured(now, UnitKind::Display, number, told)
            };
            let [left, right] = supply;
            let displays = [display(left, 1), display(right, 2)];
            let lent = Lent {
                stored: Some(&mut *self.stored),
                ..Lent::default()
            };
            self.says.hand(self.at, now, |readings| {
                let readings = Readings {
                    displays: &displays,
                    ..*readings
                };
                let handed = HandedOver::new(last, &readings);
                deck.step_with(now, handed, &[], &EmptyNavDb, lent).unwrap();
            });
        }
    }

    /// Begins with another deck, as a program does that is started again, and what the memory has of the plan.
    fn started_again(&mut self) {
        *self.deck = Deck::default();
        self.step();
    }

    /// The points of the active plan with what the crew has written about it.
    fn told_of_it(&self) -> (Vec<String>, String) {
        let plan = &self.deck.counted.plan;
        let legs = plan.navigation().plan().legs().iter();
        let points = legs.filter_map(|leg| Some(leg.point()?.ident.as_str().to_owned()));
        (points.collect(), plan.comment().as_str().to_owned())
    }

    fn kept_since(&self) -> Option<Duration> {
        self.stored.active().map(|(_, age)| age)
    }
}

fn whole() -> (Vec<String>, String) {
    let points = ["AAAA", "ONE", "TWO", "BBBB"].map(ToOwned::to_owned);
    (points.to_vec(), "HOME".to_owned())
}

/// It is there until both displays are dark, and again as soon as one is lit. Its first leg is flown, and that it comes
/// back is no change of it.
///
/// [2: FPL-204 normal] [2: FPL-202]
#[test]
fn the_active_plan_comes_back_with_the_power() {
    let mut flight = parked();
    for [dark, lit] in [
        [[0.0, 0.0], [28.0, 28.0]],
        [[0.0, 0.0], [0.0, 28.0]],
        [[0.0, 0.0], [28.0, 0.0]],
    ] {
        flight.powered(dark, 10);
        assert_eq!(flight.told_of_it(), (Vec::new(), String::new()));
        flight.powered(lit, 1);
        assert_eq!(flight.told_of_it(), whole(), "{lit:?}");
        assert_eq!(flight.goal(), "ONE");
    }
    // One step was taken since the change, and thirty-three since.
    assert_eq!(flight.kept_since(), Some(STEP.saturating_mul(33)));
    // It is the plan of the crew as before, and kept again with what the crew makes of it.
    flight.write_about_it("AWAY");
    flight.powered([28.0; 2], 1);
    flight.powered([0.0; 2], 1);
    flight.powered([28.0; 2], 1);
    assert_eq!(flight.told_of_it().1, "AWAY");
}

/// Five miles, and on the ground. Once it is dropped it does not come back at the airport either.
///
/// [2: FPL-205 limit]
#[test]
fn it_does_not_come_back_elsewhere() {
    let cases = [
        (4.99, true, true),
        (5.01, true, false),
        (0.0, false, false),
        (300.0, true, false),
    ];
    for (nm, on_ground, comes_back) in cases {
        let mut flight = parked();
        flight.powered([0.0; 2], 1);
        flight.at = Some(ORIGIN.moved(90.0, nm));
        flight.says.on_ground = Some(on_ground);
        flight.powered([28.0; 2], 1);
        let is_there = flight.told_of_it() == whole();
        assert_eq!(is_there, comes_back, "{nm} {on_ground}");
        assert_eq!(flight.kept_since().is_some(), comes_back);
        flight.at = Some(ORIGIN);
        flight.says.on_ground = Some(true);
        flight.powered([28.0; 2], 60);
        assert_eq!(flight.told_of_it() == whole(), comes_back);
    }
}

/// Twelve hours after the last change, whoever has counted them.
///
/// [2: FPL-205 limit]
#[test]
fn it_does_not_come_back_after_twelve_hours() {
    let second = Duration::from_secs(1);
    for (age, comes_back) in [
        (Duration::ZERO, true),
        (TWELVE_HOURS, true),
        (TWELVE_HOURS.saturating_add(second), false),
        (Duration::MAX, false),
    ] {
        let mut flight = parked();
        let kept = flight.stored.active().unwrap().0.clone();
        flight.stored = memory();
        flight.stored.put_back_active(&kept, age).unwrap();
        flight.started_again();
        assert_eq!(flight.told_of_it() == whole(), comes_back, "{age:?}");
    }
}

/// Nobody has to say at once where the airplane is, or that it stands. The crew can begin with another plan until then,
/// and that is kept.
///
/// [2: FPL-250]
#[test]
fn it_waits_until_the_place_is_known() {
    for (at, on_ground) in [(None, Some(true)), (Some(ORIGIN), None)] {
        let mut flight = parked();
        (flight.at, flight.says.on_ground) = (at, on_ground);
        flight.started_again();
        flight.powered([28.0; 2], 60);
        assert_eq!(flight.told_of_it().0, [""; 0]);
        assert!(flight.kept_since().is_some());
        (flight.at, flight.says.on_ground) = (Some(ORIGIN), Some(true));
        flight.step();
        assert_eq!(flight.told_of_it(), whole());

        (flight.at, flight.says.on_ground) = (at, on_ground);
        flight.started_again();
        flight.write_about_it("OTHER");
        flight.step();
        (flight.at, flight.says.on_ground) = (Some(ORIGIN), Some(true));
        flight.powered([28.0; 2], 60);
        assert_eq!(flight.told_of_it(), (Vec::new(), "OTHER".to_owned()));
        assert_eq!(flight.kept_since(), None);
    }
}

/// The crew has deleted it.
///
/// [2: FPL-204 normal]
#[test]
fn a_plan_that_was_deleted_stays_away() {
    let mut flight = parked();
    let plan = &mut flight.deck.counted.plan;
    assert!(
        plan.carry_out(&PlanCommand::Clear, Here::default())
            .unwrap()
    );
    flight.step();
    let changes = flight.stored.active_changes();
    flight.powered([0.0; 2], 1);
    flight.powered([28.0; 2], 1);
    assert_eq!(flight.told_of_it().0, [""; 0]);
    // The memory is as it was: whoever writes it to a file has nothing to do.
    assert_eq!(flight.stored.active_changes(), changes);
}

/// The altitudes that the crew has given come back too, which a stored plan does not have, and the plans that are
/// stored are not touched.
///
/// [2: FPL-250]
#[test]
fn it_comes_back_with_the_altitudes_of_the_crew() {
    let mut flight = parked();
    flight.stored.keep(&plan(&[&corner])).unwrap();
    let changes = flight.stored.changes();
    let one = flight.deck.navigation().plan().legs()[1].id();
    let altitude = CrewAltitude::Own(AltitudeLimit::AtOrAbove(3_000.0));
    let plan = &mut flight.deck.counted.plan;
    let set = PlanCommand::SetAltitude { leg: one, altitude };
    assert!(plan.carry_out(&set, Here::default()).unwrap());
    flight.step();
    flight.started_again();
    assert_eq!(flight.told_of_it(), whole());
    let leg = &flight.deck.navigation().plan().legs()[1];
    assert_eq!(leg.crew_altitude(), altitude);
    assert_eq!(
        (flight.stored.changes(), flight.stored.used()),
        (changes, 1)
    );
}

/// What is no plan is refused, and what was there stays.
///
/// [2: FPL-250 invalid]
#[test]
fn what_is_no_plan_is_not_put_back() {
    let mut flight = parked();
    let kept = flight.stored.active().unwrap().0.clone();
    let mut unsound = kept.clone();
    if let Some(origin) = &mut unsound.origin {
        origin.airport.at = LatLon::new(91.0, 0.0);
    }
    let changes = flight.stored.active_changes();
    assert!(
        flight
            .stored
            .put_back_active(&unsound, Duration::ZERO)
            .is_err()
    );
    assert_eq!(flight.stored.active().unwrap().0, &kept);
    assert_eq!(flight.stored.active_changes(), changes);
    // Without a plan there is nothing that comes back.
    let nothing = StoredPlan::new();
    flight
        .stored
        .put_back_active(&nothing, Duration::ZERO)
        .unwrap();
    flight.started_again();
    assert_eq!(flight.told_of_it().0, [""; 0]);
}

/// A waypoint of the crew that has been deleted meanwhile is nowhere, so that nobody can be led there. One that has been
/// moved is where it is now.
///
/// [2: FPL-250] [2: FPL-248]
#[test]
fn it_follows_the_waypoints_of_the_crew() {
    let own = UserPoint {
        ident: Ident::new("OWN").unwrap(),
        at: LatLon::new(1.5, 0.5),
        reference: Reference::Place,
        comment: Comment::default(),
        is_temporary: false,
    };
    let moved = LatLon::new(1.6, 0.4);
    for now_at in [Some(own.at), Some(moved), None] {
        let mut flight = parked();
        assert!(flight.deck.counted.points.add(own));
        let there = *flight.deck.counted.points.get(own.ident).unwrap();
        let point = Waypoint::of_the_crew(&there).point();
        let insert = PlanCommand::Insert {
            point,
            before: None,
        };
        let plan = &mut flight.deck.counted.plan;
        assert!(plan.carry_out(&insert, Here::default()).unwrap());
        flight.step();
        *flight.deck = Deck::default();
        if let Some(at) = now_at {
            assert!(flight.deck.counted.points.add(UserPoint { at, ..own }));
        }
        flight.step();
        let mut legs = flight.deck.navigation().plan().legs().iter();
        let is_it = |leg: &&PlanLeg| leg.point().is_some_and(|point| point.ident == own.ident);
        assert_eq!(legs.find(is_it).and_then(PlanLeg::known_end), now_at);
        assert_eq!(flight.kept_since().is_some(), now_at.is_some());
    }
}

/// A flight plan typed through the bezel has no departure loaded, so the first airport waypoint stands in as its
/// origin. One starting at a non-airport waypoint does not come back.
///
/// [2: FPL-204 normal] [2: FPL-250]
#[test]
fn a_typed_plan_comes_back_without_a_departure_origin() {
    let mut flight = Flight::new(&[]);
    flight.says.on_ground = Some(true);
    flight.says.ground_kt = Some(0.0);
    flight.at = Some(ORIGIN);
    flight.step();
    let a = NavPoint::new(Ident::new("AAAA").unwrap(), PointKind::Airport, ORIGIN);
    let b = NavPoint::new(
        Ident::new("BBBB").unwrap(),
        PointKind::Airport,
        ORIGIN.moved(90.0, 10.0),
    );
    let plan = &mut flight.deck.counted.plan;
    assert!(
        plan.carry_out(
            &PlanCommand::Insert {
                point: a,
                before: None
            },
            Here::default()
        )
        .unwrap()
    );
    assert!(
        plan.carry_out(
            &PlanCommand::Insert {
                point: b,
                before: None
            },
            Here::default()
        )
        .unwrap()
    );
    flight.step();
    assert!(
        flight.stored.active().unwrap().0.origin.is_none(),
        "typed plan has no departure origin"
    );
    assert!(
        flight.stored.active_origin().is_some(),
        "typed plan should fall back to first airport"
    );
    flight.powered([0.0; 2], 1);
    flight.powered([28.0; 2], 1);
    let (points, _) = flight.told_of_it();
    assert_eq!(points, ["AAAA", "BBBB"]);
    assert_eq!(flight.goal(), "BBBB");
}

/// A typed plan whose first point is not an airport has no airport origin and does not come back.
///
/// [2: FPL-250 invalid]
#[test]
fn a_typed_plan_starting_at_a_waypoint_does_not_come_back() {
    let mut flight = Flight::new(&[]);
    flight.says.on_ground = Some(true);
    flight.says.ground_kt = Some(0.0);
    flight.at = Some(ORIGIN);
    flight.step();
    let wpt = NavPoint::new(Ident::new("ONE").unwrap(), PointKind::Fix, ORIGIN);
    let b = NavPoint::new(
        Ident::new("BBBB").unwrap(),
        PointKind::Airport,
        ORIGIN.moved(90.0, 10.0),
    );
    let plan = &mut flight.deck.counted.plan;
    assert!(
        plan.carry_out(
            &PlanCommand::Insert {
                point: wpt,
                before: None
            },
            Here::default()
        )
        .unwrap()
    );
    assert!(
        plan.carry_out(
            &PlanCommand::Insert {
                point: b,
                before: None
            },
            Here::default()
        )
        .unwrap()
    );
    flight.step();
    flight.powered([0.0; 2], 1);
    flight.powered([28.0; 2], 1);
    assert!(flight.told_of_it().0.is_empty());
    assert_eq!(flight.kept_since(), None);
}

/// A rewound flight writes its own active plan back over the later plan left in shared memory.
///
/// [2: FPL-250]
#[test]
fn a_rewound_flight_puts_its_own_plan_back() {
    let mut flight = parked();
    let mut snapshot = Box::<Deck>::default();
    snapshot.copy_from(&flight.deck);
    flight.write_about_it("SECOND");
    flight.step();
    assert_eq!(flight.stored.active().unwrap().0.name.as_str(), "SECOND");
    let event = flight.events.happen(
        flight.now,
        avionics_base::step::Of::Deck,
        avionics_base::step::Happening::Rewind,
    );
    snapshot.hear(&event).unwrap();
    flight.deck = snapshot;
    flight.step();
    assert_eq!(flight.stored.active().unwrap().0.name.as_str(), "HOME");
}
