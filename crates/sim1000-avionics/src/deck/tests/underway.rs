// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
mod activate_past_end;
mod altitude_without_pfd;
mod approaches;
mod arrival;
mod at_once;
mod compass;
mod compensated;
mod data_bar;
mod descent;
mod direct_to;
mod entered;
mod facility;
mod heard;
mod held;
mod integrity;
mod let_go;
mod nearest_airports;
mod phases;
mod plan_views;
mod procedure_loading;
mod procedures;
mod qfe;
mod reckoned;
mod reversion;
mod scale;
mod selections;
mod setup_page;
mod status_box;
mod stored_plans;
mod trip_page;
mod turned_round;
mod turns;
mod waypoint_pages;

use core::num::NonZeroU8;
use std::borrow::ToOwned;
use std::string::String;

use avionics_base::calendar::Date;
use avionics_base::earth::wrap_360;
use avionics_base::legs::{Code, Fix, Given, Leg, Moving, Pace};
use avionics_base::navdata::{FixRole, NavPoint, PointKind, ProcedureKind, ProcedureLeg};
use avionics_base::readings::{
    AirData, Airframe, Attitude, Engine, Position, Quantity, Track, Utc, Variation as FieldThere,
};
use avionics_plan::{Here, Numbers, Plan, PlanCommand, PlanEnd, PlanRefusal, Waits};

use super::*;
use crate::flight_plan::reckoned::Whereabouts;
use crate::flight_plan::tests::{Change, airport, fix, made, two_points};
use crate::flight_plan::underway::moving;
use crate::flight_plan::{LEGS, Turns};
use crate::plan_list::{Line, Stands};
use crate::stored_plans::StoredPlans;
use crate::stored_plans::tests::memory;

/// How far the aircraft gets from one step to the next, nautical miles.
const STEP_NM: f64 = 0.02;

fn is<T: Quantity>(value: Option<f64>, from: f64, to: f64) -> Reading<T> {
    value.map_or(Reading::no_data(), |value| {
        Reading::measured(value, Range::new(from, to).unwrap())
    })
}

/// What the units of the aircraft say.
#[derive(Clone, Copy)]
struct Says {
    /// Knots over the ground.
    ground_kt: Option<f64>,
    track_deg: Option<f64>,
    /// From magnetic north.
    nose_deg: Option<f64>,
    east_deg: Option<f64>,
    mach: Option<f64>,
    altitude_ft: Option<f64>,
    /// Nose up, with the wings level.
    pitch_deg: Option<f64>,
    /// Gallons an hour.
    fuel_flow: Option<f64>,
    /// Seconds since midnight, of a day in 2021.
    utc_s: Option<f64>,
    /// None: nothing on board tells it.
    on_ground: Option<bool>,
}

const DAY: Date = Date {
    year: 2021,
    month: 6,
    day: 30,
};

const FLIES: Says = Says {
    ground_kt: Some(120.0),
    track_deg: Some(0.0),
    nose_deg: None,
    east_deg: None,
    mach: None,
    altitude_ft: None,
    pitch_deg: None,
    fuel_flow: None,
    utc_s: None,
    on_ground: None,
};

impl Says {
    /// Hands `work` the readings of these units on an aircraft that is `at` this place.
    fn hand<T>(&self, at: Option<LatLon>, now: Time, work: impl FnOnce(&Readings<'_>) -> T) -> T {
        const RECEIVER: UnitKind = UnitKind::SatelliteReceiver;
        let position = Position {
            latitude: is(at.map(|at| at.lat_deg), -90.0, 90.0),
            longitude: is(at.map(|at| at.lon_deg), -180.0, 180.0),
            ..Position::default()
        };
        let track = Track {
            true_track: is(self.track_deg, 0.0, 360.0),
            ground_speed: is(self.ground_kt, 0.0, 900.0),
        };
        let heading = Heading {
            magnetic: is(self.nose_deg, 0.0, 360.0),
            ..Heading::default()
        };
        let attitude = Attitude {
            pitch: is(self.pitch_deg, -90.0, 90.0),
            bank: is(self.pitch_deg.map(|_| 0.0), -180.0, 180.0),
            ..Attitude::default()
        };
        let air = AirData {
            mach: is(self.mach, 0.0, 1.0),
            pressure_altitude: is(self.altitude_ft, -1_000.0, 50_000.0),
            outside_temperature: is(Some(15.0), -80.0, 80.0),
            ..AirData::default()
        };
        let field = FieldThere {
            east: is(self.east_deg, -180.0, 180.0),
        };
        let engine = self.fuel_flow.map(|gallons| {
            let engine = Engine {
                fuel_flow: is(Some(gallons * 6.0), 0.0, 1_000.0),
                ..Engine::of(NonZeroU8::MIN)
            };
            Message::measured(now, UnitKind::EngineInterface, 1, engine)
        });
        let airframe = self.on_ground.map(|on_ground| {
            let airframe = Airframe {
                on_ground: Reading::told(on_ground),
                ..Airframe::default()
            };
            Message::measured(now, UnitKind::Airframe, 1, airframe)
        });
        let utc = self.utc_s.zip(DAY.begins_s());
        let utc = utc.map(|(time, day)| Message::measured(now, RECEIVER, 1, Utc::of(day + time)));
        work(&Readings {
            engines: engine.as_slice(),
            airframe,
            utc: utc.as_slice(),
            position: &[Message::measured(now, RECEIVER, 1, position)],
            track: &[Message::measured(now, RECEIVER, 1, track)],
            heading: &[Message::measured(now, UnitKind::Attitude, 1, heading)],
            attitude: &[Message::measured(now, UnitKind::Attitude, 1, attitude)],
            air: &[Message::measured(now, UnitKind::AirData, 1, air)],
            variation: Some(Message::measured(now, RECEIVER, 1, field)),
            ..Readings::NONE
        })
    }
}

/// A deck that is flown along its plan.
struct Flight {
    deck: Box<Deck>,
    now: Time,
    at: Option<LatLon>,
    says: Says,
    /// What has happened to the time.
    events: Events,
    /// What the host keeps beside the deck.
    stored: Box<StoredPlans>,
}

impl Flight {
    /// Over the equator with this plan.
    fn new(changes: &[Change<'_>]) -> Self {
        let mut deck = Box::<Deck>::default();
        for change in changes {
            deck.counted.plan.change(change).unwrap();
        }
        Self {
            deck,
            now: Time::START,
            at: Some(LatLon::new(0.0, 0.0)),
            says: FLIES,
            events: Events::new(),
            stored: memory(),
        }
    }

    fn activate(&mut self, place: usize) {
        let plan = &mut self.deck.counted.plan;
        let id = plan.navigation().plan().legs()[place].id();
        plan.command_at(&PlanCommand::Activate(id), Here { at: self.at });
    }

    fn step(&mut self) {
        self.work(&[]);
    }

    /// Takes a step in which this is done on the flight display.
    fn work(&mut self, acts: &[Act]) {
        self.work_on(Display::Flight, acts);
    }

    /// Takes a step in which this is done on `on`.
    fn work_on(&mut self, on: Display, acts: &[Act]) {
        let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
        self.give(&hands);
    }

    /// Takes a step in which this is done, whichever display it is on.
    fn give(&mut self, hands: &[Hand]) {
        self.now = self.now.after(STEP);
        let (now, deck, last) = (self.now, &mut self.deck, self.events.last());
        let stored = Some(&mut *self.stored);
        self.says.hand(self.at, now, |readings| {
            let handed = HandedOver::new(last, readings);
            deck.step_with(now, handed, hands, &EmptyNavDb, stored)
                .unwrap();
        });
    }

    fn goal(&self) -> &str {
        let active = self.deck.navigation().active().unwrap();
        active
            .leg()
            .point()
            .map_or("", |point| point.ident.as_str())
    }

    /// Flies `nm` along what the plan leads along. The points that became active meanwhile, and how far
    /// was flown until then.
    fn fly(&mut self, nm: f64) -> Vec<(String, f64)> {
        let mut passed = Vec::new();
        let mut flown_nm = 0.0;
        while flown_nm < nm {
            let before = self.goal().to_owned();
            self.step();
            if self.goal() != before {
                passed.push((self.goal().to_owned(), flown_nm));
            }
            let at = self.at.unwrap();
            let guidance = self.deck.navigation().guidance(at).unwrap();
            let back_deg = guidance
                .across_nm
                .map_or(0.0, |nm| (nm * 90.0).clamp(-45.0, 45.0));
            let track_deg = wrap_360(guidance.course_deg - back_deg);
            self.says.track_deg = Some(track_deg);
            self.at = Some(at.moved(track_deg, STEP_NM));
            flown_nm += STEP_NM;
        }
        passed
    }

    /// Flies along the first leg until the course that is shown is no longer that to the north. How far.
    fn fly_to_the_turn(&mut self) -> f64 {
        for step in 0..1_000 {
            self.fly(STEP_NM / 2.0);
            let guidance = self.deck.navigation().guidance(self.at.unwrap()).unwrap();
            if (guidance.shown_deg - 90.0).abs() < 1.0 {
                return f64::from(step) * STEP_NM;
            }
        }
        panic!("no turn");
    }
}

fn names(passed: &[(String, f64)]) -> Vec<&str> {
    passed.iter().map(|(name, _)| name.as_str()).collect()
}

/// North to ONE, six miles, and from there east over TWO to BBBB, six miles each.
fn corner(plan: &mut Plan<LEGS>, numbers: &mut Numbers) -> Result<(), PlanRefusal> {
    let there =
        |ident, kind, east| NavPoint::new(Ident::new(ident).unwrap(), kind, LatLon::new(0.1, east));
    plan.set_origin(airport("AAAA", 0.0), numbers)?;
    let end = there("BBBB", PointKind::Airport, 0.2);
    plan.set_destination(Some(PlanEnd::at(end)), numbers)?;
    plan.add(there("ONE", PointKind::Fix, 0.0), numbers)?;
    plan.add(there("TWO", PointKind::Fix, 0.1), numbers)
}

/// The window with the plan shows the next leg as the active one. No hand has changed the plan.
///
/// [2: FPL-122 normal]
#[test]
fn the_next_leg_follows_by_itself() {
    let mut flight = Flight::new(&[&corner]);
    flight.activate(1);
    let changes = flight.deck.counted.plan.changes();
    let shown = |flight: &Flight| {
        let unit = flight.deck.flight_display().unwrap().unit;
        let lines = unit.shown().plan().unwrap().lines;
        let mut points = lines.into_iter().flatten().filter_map(|line| match line {
            Line::Point(point) if point.stands == Stands::Active => point.name.ident(),
            _ => None,
        });
        points.next().unwrap()
    };
    flight.work(&[Act::FlightPlan]);
    assert_eq!(shown(&flight).as_str(), "ONE");
    let passed = flight.fly(17.0);
    assert_eq!(names(&passed), ["TWO", "BBBB"]);
    assert_eq!(shown(&flight).as_str(), "BBBB");
    assert_eq!(flight.deck.counted.plan.changes(), changes);
    // Behind the last point there is no leg: the last one stays.
    assert!(flight.fly(3.0).is_empty());
    assert_eq!(flight.goal(), "BBBB");
}

/// A circle flown at 120 knots with 15 degrees of bank has 0.78 nautical miles, and a right angle begins as
/// far before its point. The leg is over on the line that halves the turn.
///
/// [2: ADD-295]
#[test]
fn a_turn_begins_before_its_point_for_fifteen_degrees_of_bank() {
    let turn = |planned: Option<Turns>, ground_kt: f64| {
        let mut flight = Flight::new(&[&corner]);
        if let Some(turns) = planned {
            flight.deck.set_turns(turns);
        }
        flight.says.ground_kt = Some(ground_kt);
        flight.activate(1);
        6.0 - flight.fly_to_the_turn()
    };
    let near = |nm: f64, want: f64| assert!((nm - want).abs() < 0.05, "{nm} is not {want}");
    near(turn(None, 120.0), 0.78);
    near(turn(None, 90.0), 0.48);
    // An aircraft that may not bank so far needs more room.
    let ten = Turns {
        limit_deg: 10.0,
        ..Turns::USUAL
    };
    near(turn(Some(ten), 120.0), 1.19);
}

/// On a leg of 0.6 nautical miles a turn of 0.78 has no room. With 30 degrees its radius is 0.36.
///
/// [2: ADD-295 limit]
#[test]
fn a_turn_without_room_is_planned_for_thirty_degrees() {
    let mut flight = Flight::new(&[&two_corners]);
    flight.activate(1);
    let nm = 6.0 - flight.fly_to_the_turn();
    assert!((0.31..0.42).contains(&nm), "{nm}");
}

/// North to ONE, 0.6 miles to the east to TWO, and north again.
fn two_corners(plan: &mut Plan<LEGS>, numbers: &mut Numbers) -> Result<(), PlanRefusal> {
    plan.set_origin(airport("AAAA", 0.0), numbers)?;
    plan.add(fix("ONE", 0.1), numbers)?;
    let there = |ident, north, east| {
        NavPoint::new(
            Ident::new(ident).unwrap(),
            PointKind::Fix,
            LatLon::new(north, east),
        )
    };
    plan.add(there("TWO", 0.1, 0.01), numbers)?;
    plan.add(there("END", 0.3, 0.01), numbers)
}

/// Flies a departure to DEPA, six miles to the north, from there along a leg of this kind to the north, which
/// may end at 3,000 feet, and at last to DEPB.
fn departs(code: Code) -> Flight {
    let there = fix("DEPA", 0.1);
    let given = Given {
        fix: Some(Fix {
            ident: there.ident,
            at: there.at,
        }),
        course_deg: Some(0.0),
        altitude_ft: Some(3_000.0),
        ..Given::default()
    };
    let coded = ProcedureLeg {
        leg: Leg::coded(code, &given).unwrap(),
        point: Some(there),
    };
    let to = |ident, north| ProcedureLeg::to(fix(ident, north), FixRole::Enroute);
    let legs = [to("DEPA", 0.1), coded, to("DEPB", 0.8)];
    let departure = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        plan.load(made(ProcedureKind::Departure, "AAAA"), &legs, numbers)
    };
    let mut flight = Flight::new(&[&two_points, &departure]);
    flight.activate(1);
    flight
}

/// The altitude is what the altimeter shows, not what the satellites say.
#[test]
fn a_leg_that_ends_at_an_altitude_is_over_there() {
    let mut flight = departs(Code::Fa);
    flight.says.altitude_ft = Some(2_990.0);
    flight.fly(20.0);
    let navigation = flight.deck.navigation();
    assert_eq!(
        (navigation.active_place(), navigation.waits()),
        (Some(2), Some(Waits::ForAltitude))
    );
    flight.says.altitude_ft = Some(3_010.0);
    flight.fly(0.1);
    assert_eq!(flight.goal(), "DEPB");
}

/// A leg that the crew ends stays, however far it is flown, until the crew activates the next one.
///
/// [2: FPL-122 limit]
#[test]
fn a_leg_that_ends_by_hand_waits_for_the_crew() {
    let mut flight = departs(Code::Fm);
    let _passed = flight.fly(30.0);
    let navigation = flight.deck.navigation();
    assert_eq!(navigation.active_place(), Some(2));
    assert_eq!(navigation.waits(), Some(Waits::ForCrew));
    flight.activate(3);
    flight.step();
    let navigation = flight.deck.navigation();
    assert_eq!(
        (navigation.active_place(), navigation.waits()),
        (Some(3), None)
    );
}

/// [2: FPL-122 invalid]
#[test]
fn without_a_place_no_leg_is_over() {
    let mut flight = Flight::new(&[&corner]);
    flight.activate(1);
    flight.fly(2.0);
    // Behind the first point, but nobody says so.
    flight.at = None;
    flight.step();
    assert_eq!(flight.goal(), "ONE");
    flight.at = Some(LatLon::new(0.1, 0.05));
    flight.says.track_deg = None;
    flight.step();
    assert_eq!(flight.goal(), "ONE");
    flight.says.track_deg = Some(90.0);
    flight.step();
    assert_eq!(flight.goal(), "TWO");
}

/// The nose is told from magnetic north, and the legs lie from true north.
#[test]
fn the_wind_and_the_nose_are_told_from_true_north() {
    let at = Some(LatLon::new(0.0, 0.0));
    let moves = |says: Says| -> Moving {
        says.hand(at, Time::START, |readings| {
            let ground = Whereabouts::measured(Time::START, readings);
            moving(Time::START, readings, None, &Turns::USUAL, &ground).unwrap()
        })
    };
    let calm = moves(FLIES);
    assert_eq!((calm.heading_deg, calm.pace.airspeed_kt), (None, 120.0));
    assert_eq!(calm.pace.wind.kt, 0.0);
    // To the east at 100 knots, with the nose there too: the rest is wind from ahead.
    let windy = Says {
        ground_kt: Some(100.0),
        track_deg: Some(90.0),
        nose_deg: Some(80.0),
        east_deg: Some(10.0),
        mach: Some(0.2),
        ..FLIES
    };
    let told = moves(windy);
    assert!((told.heading_deg.unwrap() - 90.0).abs() < 1e-9);
    let Pace {
        airspeed_kt, wind, ..
    } = told.pace;
    assert!((airspeed_kt - 132.0).abs() < 1.0, "{airspeed_kt}");
    assert!((wind.kt - (airspeed_kt - 100.0)).abs() < 1e-6);
    assert!((wind.from_deg - 90.0).abs() < 1e-6);
    // One that stands has no track, and its nose says where it will go.
    let stands = Says {
        ground_kt: Some(0.0),
        track_deg: None,
        ..windy
    };
    assert!((moves(stands).track_deg - 90.0).abs() < 1e-9);
}
