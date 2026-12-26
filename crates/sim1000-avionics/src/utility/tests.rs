// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Airframe, Message, Range, Reading, Track, Utc};
use avionics_base::step::Clock;
use avionics_base::time::STEP;

use super::*;

/// What the units say, and the clock.
struct Tried {
    utility: Utility,
    clock: Clock,
    now: Time,
    has_power: bool,
    speed: Option<f64>,
    on_ground: bool,
    utc: Option<f64>,
}

impl Tried {
    fn new() -> Self {
        Self {
            utility: Utility::default(),
            clock: Clock::new(),
            now: Time::START,
            has_power: true,
            speed: Some(0.0),
            on_ground: true,
            utc: None,
        }
    }

    /// Goes on by so many steps of a second.
    fn after(&mut self, seconds: u32) {
        for _ in 0..seconds {
            self.now = self.now.after(Duration::from_secs(1));
            let from = UnitKind::SatelliteReceiver;
            let speed = self.speed.map(|knots| {
                let track = Track {
                    ground_speed: Reading::measured(knots, Range::new(-500.0, 500.0).unwrap()),
                    ..Track::default()
                };
                Message::measured(self.now, from, 1, track)
            });
            let utc = self
                .utc
                .map(|unix| Message::measured(self.now, from, 1, Utc::of(unix)));
            let airframe = Airframe {
                on_ground: Reading::told(self.on_ground),
                ..Airframe::default()
            };
            let readings = Readings {
                track: speed.as_slice(),
                utc: utc.as_slice(),
                airframe: Some(Message::measured(
                    self.now,
                    UnitKind::EngineInterface,
                    1,
                    airframe,
                )),
                ..Readings::NONE
            };
            let tick = self.clock.tick(self.now).unwrap();
            self.utility.step(&tick, &readings, self.has_power);
        }
    }

    fn page(&self) -> UtilityPage {
        self.utility.page(None)
    }

    /// With both counts from the lift-off on.
    fn in_air(&self) -> UtilityPage {
        let mut utility = self.utility.clone();
        utility.begins = [Begins::InAir; 2];
        utility.page(None)
    }
}

fn near(is: f64, wanted: f64) {
    assert!((is - wanted).abs() < 1e-6, "{is} is not {wanted}");
}

/// [2: SYS-362] [2: SYS-437 invalid]
#[test]
fn the_way_the_average_and_the_highest_speed_are_counted() {
    let mut tried = Tried::new();
    tried.speed = None;
    tried.after(10);
    assert_eq!(tried.page().average, None);
    tried.speed = Some(120.0);
    tried.after(30);
    tried.speed = Some(60.0);
    tried.after(30);
    tried.speed = None;
    tried.after(30);
    let page = tried.page();
    near(page.odometer, 1.5);
    near(page.trip, 1.5);
    near(page.average.unwrap(), 90.0);
    near(page.maximum, 120.0);
    // A speed below none is no speed: it takes nothing away, and its time does not count.
    tried.speed = Some(-60.0);
    tried.after(30);
    let of = |page: UtilityPage| (page.odometer, page.trip, page.average, page.maximum);
    assert_eq!(of(tried.page()), of(page));
}

/// [2: SYS-363, SYS-364, SYS-365]
#[test]
fn each_figure_of_the_trip_is_set_back_alone() {
    let mut tried = Tried::new();
    tried.speed = Some(120.0);
    tried.after(31);
    for (label, left) in [
        ("Reset Trip ODOM/AVG GS", [true, false, false, true]),
        ("Reset Odometer", [false, true, true, true]),
        ("Reset Maximum Speed", [true, true, true, false]),
    ] {
        let mut utility = tried.utility.clone();
        utility.reset(Reset::of(label).unwrap(), tried.now);
        let page = utility.page(None);
        let average = page.average.unwrap_or_default();
        let there = [page.odometer, page.trip, average, page.maximum].map(|value| value > 0.0);
        assert_eq!(there, left, "{label}");
    }
    // The time of the old way does not count for the new average.
    tried.utility.reset(Reset::Trip, tried.now);
    tried.speed = Some(60.0);
    tried.after(10);
    near(tried.page().average.unwrap(), 60.0);
}

/// [2: SYS-358, SYS-360, SYS-438, SYS-439]
#[test]
fn the_flight_and_the_departure_count_from_the_power_or_from_the_lift_off() {
    let mut tried = Tried::new();
    tried.after(11);
    assert_eq!(tried.page().flight.1, Duration::from_secs(10));
    assert_eq!(tried.page().departure.1, None, "nobody knows the time");
    // Ten seconds after midnight, eleven after the power came.
    tried.utc = Some(10.0);
    tried.after(1);
    near(tried.page().departure.1.unwrap(), DAY_S - 1.0);
    assert_eq!(tried.in_air().departure.1, None);
    tried.speed = Some(80.0);
    tried.on_ground = false;
    tried.utc = Some(100.0);
    tried.after(1);
    tried.utc = Some(200.0);
    tried.after(5);
    near(tried.in_air().departure.1.unwrap(), 100.0);
    let flown = tried.in_air().flight.1;
    assert!(flown >= Duration::from_secs(5) && flown <= Duration::from_secs(6));
    // Both displays dark, and light again.
    tried.has_power = false;
    tried.after(1);
    tried.has_power = true;
    tried.after(1);
    assert_eq!(tried.page().flight.1, Duration::ZERO);
    near(tried.page().departure.1.unwrap(), 200.0);
    assert!(tried.page().odometer > 0.0);
}

/// [2: SYS-360 limit]
#[test]
fn a_departure_days_before_the_time_is_known_is_still_a_time_of_day() {
    let mut tried = Tried::new();
    tried.after(1);
    // Two days and ten seconds later the time comes, for the first time.
    tried.now = tried.now.after(Duration::from_secs(172_809));
    tried.utc = Some(100.0);
    tried.after(1);
    near(tried.page().departure.1.unwrap(), 90.0);
}

/// [2: SYS-336 normal] [2: SYS-336 invalid] [2: PFD-261]
#[test]
fn the_time_of_day_is_that_of_the_first_receiver_and_goes_on_between_its_messages() {
    let then = Time::START.after(Duration::from_secs(50));
    let of =
        |number, unix| Message::measured(then, UnitKind::SatelliteReceiver, number, Utc::of(unix));
    let at = |unix, later: u64| {
        let now = then.after(Duration::from_millis(later));
        time_of_day(&[of(2, 5.0), of(1, unix)], now)
    };
    // The second day of 1970, at 19:47:54.
    let day = 86_400.0 + 71_274.0;
    assert_eq!(at(day, 0), Some(Duration::from_secs(71_274)));
    assert_eq!(at(day, 900), Some(Duration::from_millis(71_274_900)));
    // Midnight comes between two messages.
    assert_eq!(at(86_399.5, 750), Some(Duration::from_millis(250)));
    // The clock of a simulator is a little ahead of the last step. Further ahead it has failed.
    let ahead = |by: Duration| {
        let told = Message::measured(then.after(by), UnitKind::SatelliteReceiver, 1, Utc::of(day));
        time_of_day(&[told], then)
    };
    assert_eq!(ahead(STEP), Some(Duration::from_secs(71_274)));
    assert_eq!(ahead(STEP * 2), None);
    // One that has fallen silent, one that has no time, and none.
    assert_eq!(at(day, 5_000), None);
    assert_eq!(at(f64::NAN, 0), None);
    assert_eq!(time_of_day(&[of(2, 5.0)], then), None);
}

/// [2: SYS-336 normal]
#[test]
fn the_time_of_day_is_kept_with_the_rest() {
    let mut tried = Tried::new();
    tried.after(1);
    assert_eq!(tried.utility.time_of_day(), None);
    tried.utc = Some(1_000.0);
    tried.after(1);
    let time = tried.utility.time_of_day();
    assert_eq!(time, Some(Duration::from_secs(1_000)));
}

/// [2: SYS-359, SYS-361, SYS-366]
#[test]
fn the_flight_and_the_departure_are_set_back() {
    for (label, flight, departure) in [
        ("Reset Flight Timer", true, false),
        ("Reset Departure Time", false, true),
        ("Reset All", true, true),
    ] {
        let mut tried = Tried::new();
        tried.utc = Some(1_000.0);
        tried.after(20);
        tried.utc = Some(2_000.0);
        tried.after(1);
        tried.utility.reset(Reset::of(label).unwrap(), tried.now);
        tried.after(1);
        let page = tried.page();
        assert_eq!(page.flight.1 == Duration::from_secs(1), flight, "{label}");
        near(
            page.departure.1.unwrap(),
            if departure { 1_999.0 } else { 1_000.0 },
        );
        // Set back, the other one has a time as well; without, there was no lift-off.
        let in_air = tried.in_air().departure.1;
        assert_eq!(in_air, departure.then_some(1_999.0), "{label}");
    }
}
