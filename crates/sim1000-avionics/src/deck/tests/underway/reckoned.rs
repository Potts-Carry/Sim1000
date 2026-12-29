// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The place of the aircraft without satellites: when it is reckoned, and where that is.

mod ends;
mod goes_on;
mod messages;
mod windows;

use core::time::Duration;

use avionics_base::cause::FaultKind;
use avionics_base::readings::{Failure, Report};
use avionics_base::step::EventNumber;

use super::*;
use crate::dead_reckoning::Placed;
use crate::flight_plan::Phase;
use crate::integrity::Integrity;
use crate::navigation_source::Course;
use crate::navigation_status::Ahead;

/// What the satellite receiver says.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Receiver {
    /// Where the aircraft is and how it moves.
    Tells,
    /// That it has nothing to tell.
    Empty,
    /// That it has failed.
    Broken,
    /// Nothing since this instant.
    Silent(Time),
}

/// Magnetic north turns to the east on the way to the north. The receiver says something else, so that whoever
/// takes the one for the other is found out.
fn east_deg(at: LatLon) -> f64 {
    8.0 + 2.0 * at.lat_deg
}

/// How far magnetic north lies to the east by the receiver.
const TOLD_EAST_DEG: f64 = 10.0;
/// How fast an aircraft flies at a fifth of the speed of sound in air of 15 degrees.
const TRUE_KT: f64 = 0.2 * 661.47;

/// An aircraft between ONE and TWO, far from both airports.
struct Trip {
    deck: Box<Deck>,
    now: Time,
    at: LatLon,
    says: Says,
    receiver: Receiver,
    /// The unit for the attitude says of itself that it has broken.
    is_broken: bool,
    database: &'static dyn NavDb,
    /// The last thing that has happened to the time.
    last: EventNumber,
}

impl Clone for Trip {
    fn clone(&self) -> Self {
        Self {
            deck: copy_of(&self.deck),
            ..*self
        }
    }
}

const START: LatLon = LatLon::new(1.2, 0.0);
const ONE_STEP: Duration = STEP;
const SECOND: Duration = Duration::from_secs(1);

impl Trip {
    /// On the leg to TWO, to the north in calm air.
    fn new() -> Self {
        let mut trip = Self::along(&[&two_points], 2, START);
        trip.go(ONE_STEP);
        assert_eq!(
            trip.course().map(|course| course.phase),
            Placed::Measured(Some(Phase::Enroute))
        );
        trip
    }

    /// `at` this place on the leg to the point at `place` of this plan. No step was taken yet.
    fn along(changes: &[Change<'_>], place: usize, at: LatLon) -> Self {
        let mut flight = Flight::new(changes);
        flight.at = Some(at);
        flight.activate(place);
        flight
            .deck
            .set_variation(Variation(|at| Some(east_deg(at))));
        let says = Says {
            ground_kt: Some(TRUE_KT),
            track_deg: Some(0.0),
            nose_deg: Some(360.0 - TOLD_EAST_DEG),
            east_deg: Some(TOLD_EAST_DEG),
            mach: Some(0.2),
            altitude_ft: Some(5_000.0),
            ..FLIES
        };
        Self {
            deck: flight.deck,
            now: flight.now,
            at,
            says,
            receiver: Receiver::Tells,
            is_broken: false,
            database: &EmptyNavDb,
            last: EventNumber::default(),
        }
    }

    /// Takes one step of this length.
    fn go(&mut self, by: Duration) {
        self.work(by, Display::Flight, &[]);
    }

    /// Goes on for so long, in steps of five seconds and in those of one that are left.
    fn go_for(&mut self, seconds: u32) {
        for _ in 0..seconds / 5 {
            self.go(Duration::from_secs(5));
        }
        for _ in 0..seconds % 5 {
            self.go(SECOND);
        }
    }

    fn work(&mut self, by: Duration, on: Display, acts: &[Act]) {
        self.now = self.now.after(by);
        let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
        let (now, last, deck) = (self.now, self.last, &mut self.deck);
        let from = match self.receiver {
            Receiver::Silent(since) => since,
            _ => now,
        };
        self.says.hand(Some(self.at), from, |told| {
            self.says.hand(None, now, |own| {
                let mut readings = Readings {
                    heading: own.heading,
                    air: own.air,
                    ..*told
                };
                let broken = Report {
                    fault: Reading::told(FaultKind::Hardware),
                };
                let broken = [Message::measured(now, UnitKind::Attitude, 1, broken)];
                if self.is_broken {
                    readings.faults = &broken;
                }
                const RECEIVER: UnitKind = UnitKind::SatelliteReceiver;
                let nothing = [Message::measured(now, RECEIVER, 1, Position::default())];
                let failed = Position {
                    latitude: Reading::failed(Failure::Told),
                    longitude: Reading::failed(Failure::Told),
                    ..Position::default()
                };
                let failed = [Message::measured(now, RECEIVER, 1, failed)];
                if matches!(self.receiver, Receiver::Empty | Receiver::Broken) {
                    let is_empty = self.receiver == Receiver::Empty;
                    readings.position = if is_empty { &nothing } else { &failed };
                    readings.track = &[];
                    readings.variation = None;
                }
                let handed = HandedOver::new(last, &readings);
                deck.step(now, handed, &hands, self.database).unwrap();
            });
        });
    }

    /// Goes on without the receiver until the place is no longer measured.
    fn lose(&mut self, receiver: Receiver) {
        self.receiver = receiver;
        self.go(ONE_STEP);
        while self
            .ahead()
            .measured()
            .is_some_and(|ahead| ahead.distance_nm.is_some())
        {
            self.go(ONE_STEP);
        }
    }

    /// Tells the deck what has happened to the time.
    fn hear(&mut self, at: Time, what: Happening) {
        let mut events = Events::new();
        let event = events.happen(at, Of::Deck, what);
        self.deck.hear(&event).unwrap();
        self.last = events.last();
    }

    fn ahead(&self) -> Placed<Ahead> {
        let unit = self.deck.flight_display().unwrap().unit;
        unit.shown().navigation.ahead
    }

    fn course(&self) -> Placed<Course> {
        self.deck.flight_display().unwrap().unit.shown().course
    }

    fn integrity(&self) -> Integrity {
        let unit = self.deck.flight_display().unwrap().unit;
        unit.shown().navigation.integrity
    }

    fn goal(&self) -> LatLon {
        let active = self.deck.navigation().active().unwrap();
        active.leg().ends_at().unwrap().at
    }

    /// Whether the way that is shown is a reckoned one from `at` to the end of the leg, to a hundredth of a mile.
    fn is_reckoned_at(&self, at: LatLon) {
        let Placed::Reckoned(ahead) = self.ahead() else {
            panic!("{:?}", self.ahead());
        };
        let (nm, bearing) = (ahead.distance_nm.unwrap(), ahead.bearing.unwrap().0);
        let there = at.moved(at.course_deg(self.goal()), at.distance_nm(self.goal()) - nm);
        assert!(there.distance_nm(at) < 0.01, "{at:?}: {nm}");
        let off = wrap_360(at.course_deg(self.goal()) - east_deg(at) - bearing + 180.0) - 180.0;
        assert!(off.abs() < 0.02, "{at:?}: {bearing}");
        assert!(self.deck.is_reckoning());
    }

    /// Whether nothing is known of the place.
    fn is_lost(&self) {
        assert_eq!(self.ahead(), Placed::Measured(Ahead::default()));
        assert_eq!(self.course().measured().unwrap().deviation, None);
        let shown = self.deck.flight_display().unwrap().unit.shown();
        assert_eq!(shown.over_ground.track.measured().unwrap().valid(), None);
        assert_eq!(shown.over_ground.speed.measured().unwrap().valid(), None);
        assert_eq!(self.integrity(), Integrity::Lost);
        assert!(!self.deck.is_reckoning());
    }
}

/// The parts to the north and to the east of a speed in this direction.
fn parts(deg: f64, speed: f64) -> [f64; 2] {
    [
        speed * deg.to_radians().cos(),
        speed * deg.to_radians().sin(),
    ]
}

/// Where an aircraft gets from `at` in so many seconds, by its nose from magnetic north, its airspeed and the
/// wind to the north and to the east. It is worked out in small steps on a flat piece of the earth, which has
/// 60.04 miles to a degree.
fn flown(at: LatLon, seconds: f64, [nose, airspeed]: [f64; 2], wind: [f64; 2]) -> LatLon {
    let steps = 10_000;
    let hours = seconds / 3_600.0 / f64::from(steps);
    let miles = 3_440.065 * core::f64::consts::PI / 180.0;
    let mut there = at;
    for _ in 0..steps {
        let air = parts(nose + east_deg(there), airspeed);
        there.lat_deg += (air[0] + wind[0]) * hours / miles;
        let around = miles * there.lat_deg.to_radians().cos();
        there.lon_deg += (air[1] + wind[1]) * hours / around;
    }
    there
}

/// After ten minutes on another heading and with another airspeed than those with which it was lost.
///
/// [2: MAP-221]
#[test]
fn the_place_goes_on_with_nose_airspeed_and_the_wind_known_last() {
    let since = |trip: &Trip| Receiver::Silent(trip.now);
    let ways: [&dyn Fn(&Trip) -> Receiver; 3] =
        [&since, &|_| Receiver::Empty, &|_| Receiver::Broken];
    for lost in ways {
        for (track, ground_kt) in [(0.0, TRUE_KT), (12.0, 118.0)] {
            let mut trip = Trip::new();
            trip.says.track_deg = Some(track);
            trip.says.ground_kt = Some(ground_kt);
            trip.go(ONE_STEP);
            let ([north, east], receiver) = (parts(track, ground_kt), lost(&trip));
            // The nose showed to true north.
            let wind = [north - TRUE_KT, east];
            let began = trip.now;
            trip.says.nose_deg = Some(75.0);
            trip.says.mach = Some(0.25);
            trip.lose(receiver);
            trip.go_for(600);
            let seconds = trip.now.since(began).unwrap().as_secs_f64();
            let own = flown(START, seconds, [75.0, TRUE_KT / 0.2 * 0.25], wind);
            trip.is_reckoned_at(own);
            // The wind makes more of a difference than what may be wrong.
            let calm = flown(START, seconds, [75.0, TRUE_KT / 0.2 * 0.25], [0.0; 2]);
            assert_eq!(calm.distance_nm(own) > 1.0, track > 0.0);
        }
    }
}

/// The length of the steps makes no difference but that of the way that turns with magnetic north.
#[test]
fn the_place_is_the_same_in_small_steps() {
    let after = |steps: u32| {
        let mut trip = Trip::new();
        trip.says.nose_deg = Some(75.0);
        let began = trip.now;
        trip.lose(Receiver::Empty);
        for _ in 0..steps {
            trip.go(Duration::from_secs(60) / steps);
        }
        let seconds = trip.now.since(began).unwrap().as_secs_f64();
        trip.is_reckoned_at(flown(START, seconds, [75.0, TRUE_KT], [0.0; 2]));
    };
    after(1);
    after(300);
}

/// It goes straight on with the track and the speed that it had last, and by its nose again once that is known.
/// Where there was no wind at any time the air is calm, and none is shown. All directions are from magnetic north where the aircraft
/// is reckoned to be.
///
/// [2: MAP-236]
#[test]
fn wind_heading_and_airspeed_have_something_in_their_place() {
    let lose: [&dyn Fn(&mut Says); 3] = [
        &|says| says.nose_deg = None,
        &|says| says.mach = None,
        // What is measured with a wind from behind that is the faster one.
        &|says| says.mach = Some(0.0),
    ];
    for lose in lose {
        let mut trip = Trip::new();
        trip.says.track_deg = Some(12.0);
        trip.says.ground_kt = Some(118.0);
        trip.go(ONE_STEP);
        let [north, east] = parts(12.0, 118.0);
        let wind = [north - TRUE_KT, east];
        let began = trip.now;
        trip.says.nose_deg = Some(75.0);
        trip.lose(Receiver::Empty);
        trip.go_for(120);
        let seconds = trip.now.since(began).unwrap().as_secs_f64();
        let turned = flown(START, seconds, [75.0, TRUE_KT], wind);
        trip.is_reckoned_at(turned);
        let before = trip.says;
        lose(&mut trip.says);
        trip.go_for(300);
        let [north, east] = parts(75.0 + east_deg(turned), TRUE_KT);
        let [north, east] = [north + wind[0], east + wind[1]];
        let nm = north.hypot(east) * 300.0 / 3_600.0;
        let straight = turned.moved(east.atan2(north).to_degrees(), nm);
        trip.is_reckoned_at(straight);
        trip.says = before;
        trip.says.nose_deg = Some(255.0);
        trip.go_for(300);
        trip.is_reckoned_at(flown(straight, 300.0, [255.0, TRUE_KT], wind));
    }
    let mut trip = Trip::along(&[&two_points], 2, START);
    trip.says.nose_deg = None;
    trip.says.ground_kt = Some(100.0);
    trip.go(ONE_STEP);
    let began = trip.now;
    trip.lose(Receiver::Empty);
    trip.go_for(120);
    let hours = trip.now.since(began).unwrap().as_secs_f64() / 3_600.0;
    let straight = START.moved(0.0, 100.0 * hours);
    trip.is_reckoned_at(straight);
    trip.says.nose_deg = Some(75.0);
    trip.go_for(300);
    trip.is_reckoned_at(flown(straight, 300.0, [75.0, TRUE_KT], [0.0; 2]));
    goes_on::press(&mut trip, &["PFD Opt", "Wind", "Option 3"]);
    let wind = |trip: &Trip| {
        let shown = trip.deck.flight_display().unwrap().unit.shown();
        shown.outside.wind.unwrap().wind
    };
    assert_eq!(wind(&trip), None);
    trip.receiver = Receiver::Tells;
    trip.go(ONE_STEP);
    trip.go(ONE_STEP);
    assert!(wind(&trip).unwrap().measured().is_some());
}

/// A unit that says of itself that it has broken points nowhere, whatever it still measures.
#[test]
fn the_nose_of_a_broken_unit_turns_nothing() {
    let mut works = Trip::new();
    works.lose(Receiver::Empty);
    let (mut silent, mut broken) = (works.clone(), works.clone());
    silent.says.nose_deg = None;
    broken.is_broken = true;
    for trip in [&mut works, &mut broken] {
        trip.says.nose_deg = Some(75.0);
    }
    // Nor does the crew take over such a heading.
    let selected = [&mut works, &mut silent, &mut broken].map(|trip| {
        trip.work(ONE_STEP, Display::Flight, &[Act::PushHeading]);
        trip.go_for(300);
        let unit = trip.deck.flight_display().unwrap().unit;
        unit.shown().selected_heading
    });
    assert_eq!(selected, [Some(75), Some(360), Some(360)]);
    assert_eq!(broken.ahead(), silent.ahead());
    assert_ne!(broken.ahead(), works.ahead());
}

/// Where nobody knows how far north is off, the nose says nothing, and neither has a direction a figure.
#[test]
fn without_a_magnetic_north_it_goes_straight_on() {
    let mut trip = Trip::new();
    trip.deck.set_variation(Variation(|_| None));
    trip.says.nose_deg = Some(75.0);
    trip.lose(Receiver::Empty);
    trip.go_for(300);
    let Placed::Reckoned(ahead) = trip.ahead() else {
        panic!("{:?}", trip.ahead());
    };
    let straight = START.moved(0.0, TRUE_KT * 300.0 / 3_600.0);
    let left = straight.distance_nm(trip.goal());
    assert!((ahead.distance_nm.unwrap() - left).abs() < 0.01);
    assert_eq!(ahead.bearing, None);
    let shown = trip.deck.flight_display().unwrap().unit.shown();
    let Placed::Reckoned(track) = shown.over_ground.track else {
        panic!("{:?}", shown.over_ground.track);
    };
    assert_eq!(track.valid(), None);
}
