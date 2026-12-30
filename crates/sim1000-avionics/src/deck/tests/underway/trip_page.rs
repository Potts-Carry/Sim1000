// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page that works out a trip, worked by hand.

use avionics_base::navdata::NavDb;
use avionics_base::readings::PressureUnit;

use super::*;
use crate::flight_plan::Variation;
use crate::multi_function_display::MultiFunctionDisplay;
use crate::multi_function_unit::HELD;
use crate::setup::{North, TimeFormat, TimeSetting};
use crate::stored_plans::tests::through;
use crate::totalizer::Entry as Fuel;
use crate::trip_page::{End, Entry, Field, FuelStats, Legs, Mode, TripPage, TripStats};
use crate::waypoint::tests::{Few, few, point};

mod by_hand;
mod by_waypoints;

const AUTOMATIC: Act = Act::Softkey(5);
const MANUAL: Act = Act::Softkey(6);
const BY_PLAN: Act = Act::Softkey(8);
const BY_WAYPOINTS: Act = Act::Softkey(9);

/// What the units say that nobody else asks for in these tests: knots of airspeed, and feet by the satellites.
#[derive(Clone, Copy)]
struct Beside {
    airspeed_kt: Option<f64>,
    satellites_ft: Option<f64>,
}

/// A crew with the page open.
struct Planner {
    flight: Flight,
    beside: Beside,
    database: Few,
}

impl Planner {
    /// On the equator at noon in universal time, with 53 gallons of which it takes ten an hour.
    fn new(changes: &[Change<'_>]) -> Self {
        let mut flight = Flight::new(changes);
        flight.says = Says {
            altitude_ft: Some(5_000.0),
            fuel_flow: Some(10.0),
            utc_s: Some(12.0 * 3_600.0),
            ..FLIES
        };
        flight.deck.set_variation(Variation(|_| Some(10.0)));
        flight.deck.counted.fuel.enter(Fuel::Set(53.0));
        let mut planner = Self {
            flight,
            beside: Beside {
                airspeed_kt: Some(110.0),
                satellites_ft: Some(5_300.0),
            },
            database: few(),
        };
        planner.open();
        planner
    }

    /// The first page of the third group. The speed over the ground is a mean over some time.
    fn open(&mut self) {
        self.work(&[Act::LargeFms(3), Act::SmallFms(-1)]);
        assert_eq!(self.display().title, "Trip Planning");
    }

    fn work(&mut self, acts: &[Act]) {
        let on = Display::MultiFunction;
        let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
        let flight = &mut self.flight;
        flight.now = flight.now.after(STEP);
        let (now, deck, last) = (flight.now, &mut flight.deck, flight.events.last());
        let (beside, database): (_, &dyn NavDb) = (self.beside, &self.database);
        let lent = Lent {
            stored: Some(&mut *flight.stored),
            ..Lent::default()
        };
        flight.says.hand(flight.at, now, |readings| {
            let its = readings.air[0].read_at(now);
            let air = AirData {
                airspeed: is(beside.airspeed_kt, 0.0, 400.0),
                ..its
            };
            let its = readings.position[0].read_at(now);
            let position = Position {
                height_above_sea: is(beside.satellites_ft, -1_000.0, 60_000.0),
                ..its
            };
            let readings = Readings {
                air: &[Message::measured(now, UnitKind::AirData, 1, air)],
                position: &[Message::measured(
                    now,
                    UnitKind::SatelliteReceiver,
                    1,
                    position,
                )],
                ..*readings
            };
            let handed = HandedOver::new(last, &readings);
            deck.step_with(now, handed, &hands, database, lent).unwrap();
        });
    }

    fn display(&self) -> &MultiFunctionDisplay {
        self.flight.right()
    }

    fn page(&self) -> TripPage {
        self.display().trip.unwrap()
    }

    fn field(&self) -> Option<Field> {
        self.page().cursor.map(|cursor| cursor.field)
    }

    fn trip(&self) -> TripStats {
        self.page().trip
    }

    fn fuel(&self) -> FuelStats {
        self.page().fuel
    }

    /// The two ends by their names.
    fn ends(&self) -> [String; 2] {
        self.page().ends.map(|end| match end {
            End::Unknown => String::new(),
            End::Here => "P.POS".to_owned(),
            End::Waypoint(ident) => ident.as_str().to_owned(),
        })
    }

    /// The softkeys with the green bar.
    fn lit(&self) -> Vec<&'static str> {
        let keys = self.display().softkeys.iter().flatten();
        let lit = keys.filter(|key| key.bar == Some(true));
        lit.map(|key| key.label).collect()
    }

    /// Chooses this in the menu. False: it is not offered.
    fn choose(&mut self, label: &str) -> bool {
        self.work(&[Act::Menu]);
        for _ in 0..10 {
            if self.display().menu.unwrap().chosen() == Some(label) {
                self.work(&[Act::Enter]);
                return true;
            }
            self.work(&[Act::SmallFms(1)]);
        }
        self.work(&[Act::Clear, Act::ClearReleased]);
        false
    }
}

fn near(value: Option<f64>, want: f64, within: f64) {
    let value = value.unwrap();
    assert!((value - want).abs() < within, "{value} is not {want}");
}

fn minutes(time: Option<Duration>) -> Option<u64> {
    time.map(|time| time.as_secs() / 60)
}

/// [2: TRP-001] [2: TRP-003] [2: TRP-004] [2: TRP-005] [2: TRP-006]
#[test]
fn by_itself_the_page_goes_by_the_sensors() {
    let mut planner = Planner::new(&[&two_points]);
    planner.flight.activate(1);
    planner.work(&[]);
    let page = planner.page();
    assert_eq!((page.mode, page.is_by_waypoints), (Mode::Automatic, false));
    let inputs = page.inputs;
    // It is always just departing.
    let noon = inputs.departure.unwrap().as_secs_f64() / 3_600.0;
    assert!((noon - 12.0).abs() < 0.01, "{noon}");
    assert_eq!(
        (page.departure, page.told_in.0),
        (inputs.departure, TimeFormat::Utc)
    );
    near(inputs.ground_speed, 120.0, 1e-6);
    near(inputs.fuel_flow, 10.0, 1e-3);
    near(inputs.fuel, 53.0, 0.01);
    near(inputs.airspeed, 110.0, 1e-6);
    near(inputs.altitude, 5_000.0, 1.0);
    assert_eq!(
        inputs.setting,
        Some(AltimeterSetting::InchesOfMercury { hundredths: 2_992 })
    );
    // The flight warms the air, of which the sensors tell how warm it is without that.
    near(inputs.temperature, 15.0 + 1.9, 0.2);
    near(planner.trip().distance, 240.0, 0.5);
    assert_eq!(minutes(planner.trip().enroute), Some(120));
    near(planner.fuel().required, 20.0, 0.1);
    let air = page.other;
    near(air.airspeed, 121.0, 1.5);
    near(air.density_altitude, 6_200.0, 100.0);
}

/// [2: TRP-005 failure] [2: TRP-006 failure]
#[test]
fn without_the_air_data_the_receiver_stands_in() {
    let mut planner = Planner::new(&[]);
    planner.beside.airspeed_kt = None;
    planner.flight.says.altitude_ft = None;
    planner.work(&[]);
    let inputs = planner.page().inputs;
    near(inputs.airspeed, 120.0, 1e-6);
    near(inputs.altitude, 5_300.0, 1e-6);
    planner.beside.satellites_ft = None;
    planner.flight.says.ground_kt = None;
    planner.work(&[]);
    let page = planner.page();
    assert_eq!((page.inputs.airspeed, page.inputs.altitude), (None, None));
    assert_eq!(page.other.density_altitude, None);
}

/// [2: TRP-032] [2: TRP-033]
#[test]
fn the_softkeys_and_the_menu_choose_the_same() {
    for by_menu in [false, true] {
        let mut planner = Planner::new(&[]);
        let shown = |planner: &Planner| {
            let page = planner.page();
            (page.mode, page.is_by_waypoints)
        };
        assert_eq!(planner.lit(), ["Auto", "FPL"]);
        for (key, option, label, want) in [
            (MANUAL, "Manual Mode", "Manual", (Mode::Manual, false)),
            (BY_WAYPOINTS, "Waypoints Mode", "WPTs", (Mode::Manual, true)),
            (AUTOMATIC, "Auto Mode", "Auto", (Mode::Automatic, true)),
            (BY_PLAN, "Flight Plan Mode", "FPL", (Mode::Automatic, false)),
        ] {
            if by_menu {
                assert!(planner.choose(option));
                assert_eq!(planner.display().menu, None);
            } else {
                planner.work(&[key]);
            }
            assert_eq!(shown(&planner), want);
            assert!(planner.lit().contains(&label), "{label}");
            assert_eq!(planner.lit().len(), 2);
        }
    }
}

/// A push takes the window of the page groups away, and the key that takes back leads to the map when it is held.
///
/// [2: SYS-040]
#[test]
fn the_page_leaves_the_knob_and_the_key_what_they_do_everywhere() {
    let mut planner = Planner::new(&[]);
    assert!(planner.display().window.is_some());
    planner.work(&[Act::PushFms]);
    assert!(planner.display().window.is_none());
    assert!(planner.page().cursor.is_some());
    planner.work(&[Act::Clear]);
    let steps = HELD.as_millis() / STEP.as_millis();
    for _ in 1..steps {
        planner.work(&[]);
    }
    assert_eq!(planner.display().title, "Trip Planning");
    planner.work(&[]);
    assert!(planner.display().trip.is_none());
    assert_eq!(planner.display().group, Group::Map);
}

/// Twenty miles to the north on the way to ONE.
///
/// [2: TRP-009] [2: TRP-010] [2: TRP-013] [2: TRP-019] [2: TRP-036]
#[test]
fn the_active_plan_is_told_from_where_the_aircraft_is() {
    let mut planner = Planner::new(&[&two_points]);
    planner.flight.activate(1);
    planner.flight.at = Some(LatLon::new(1.0 / 3.0, 0.0));
    planner.work(&[Act::PushFms, Act::LargeFms(1)]);
    assert_eq!(
        (planner.field(), planner.page().legs),
        (Some(Field::Legs), Legs::All)
    );
    assert_eq!(planner.ends(), ["P.POS", "BBBB"]);
    near(planner.trip().distance, 220.0, 0.5);
    assert_eq!(planner.trip().track, None);
    assert_eq!(minutes(planner.trip().arrival), Some(12 * 60 + 110));
    for (number, to, nm, arrives) in [
        (1, "ONE", 40.0, 20),
        (2, "TWO", 100.0, 50),
        (3, "BBBB", 220.0, 110),
    ] {
        planner.work(&[Act::SmallFms(1)]);
        assert_eq!(planner.page().legs, Legs::Leg(number));
        assert_eq!(planner.ends(), ["P.POS", to]);
        let trip = planner.trip();
        near(trip.distance, nm, 0.5);
        assert_eq!(trip.track, Some(350));
        assert_eq!(minutes(trip.arrival), Some(12 * 60 + arrives));
    }
    // There is no fourth one, and behind the first is the whole plan.
    planner.work(&[Act::SmallFms(1)]);
    assert_eq!(planner.page().legs, Legs::Leg(3));
    planner.work(&[Act::SmallFms(-3)]);
    assert_eq!(planner.page().legs, Legs::All);
}

/// [2: TRP-012] [2: TRP-028]
#[test]
fn of_a_leg_that_is_flown_there_is_nothing_to_tell() {
    let mut planner = Planner::new(&[&two_points]);
    planner.flight.activate(2);
    planner.flight.at = Some(LatLon::new(1.5, 0.0));
    planner.work(&[Act::PushFms, Act::LargeFms(1), Act::SmallFms(1)]);
    assert_eq!(planner.page().legs, Legs::Leg(1));
    let (trip, fuel) = (planner.trip(), planner.fuel());
    assert_eq!(
        (trip.distance, trip.enroute, trip.arrival, trip.track),
        (None, None, None, None)
    );
    assert_eq!(
        (fuel.required, fuel.remaining, fuel.remaining_endurance),
        (None, None, None)
    );
    // What goes by no leg stays.
    assert!(fuel.efficiency.is_some() && fuel.endurance.is_some());
    planner.work(&[Act::SmallFms(1)]);
    near(planner.trip().distance, 30.0, 0.5);
}

/// The time at the end of a leg in the middle counts the legs before it.
///
/// [2: TRP-007] [2: TRP-008] [2: TRP-018] [2: TRP-042]
#[test]
fn a_stored_plan_is_told_from_its_beginning() {
    let mut planner = Planner::new(&[&two_points]);
    let stored = &mut planner.flight.stored;
    stored.keep(&through(&["AA", "BB", "CC"])).unwrap();
    planner.work(&[Act::PushFms]);
    assert_eq!(
        (planner.field(), planner.page().plan),
        (Some(Field::Plan), 0)
    );
    planner.work(&[Act::SmallFms(1)]);
    assert_eq!((planner.page().plan, planner.page().legs), (1, Legs::All));
    assert_eq!(planner.ends(), ["AA", "CC"]);
    near(planner.trip().distance, 120.0, 0.5);
    assert_eq!(minutes(planner.trip().arrival), Some(13 * 60));
    planner.work(&[Act::LargeFms(1), Act::SmallFms(1), Act::SmallFms(1)]);
    assert_eq!(planner.ends(), ["BB", "CC"]);
    near(planner.trip().distance, 60.0, 0.5);
    assert_eq!(minutes(planner.trip().enroute), Some(30));
    assert_eq!(minutes(planner.trip().arrival), Some(13 * 60));
    assert_eq!(planner.trip().track, Some(350));
    // The crew can count from true north.
    planner.flight.deck.counted.setup.units.north = North::True;
    planner.work(&[]);
    assert_eq!(planner.trip().track, Some(360));
    planner.work(&[Act::SmallFms(1)]);
    assert_eq!(planner.page().legs, Legs::Leg(2));
    // One that is deleted has nothing to tell.
    planner.flight.stored.delete(0).unwrap();
    planner.work(&[]);
    assert_eq!(
        (planner.page().plan, planner.ends()),
        (1, [String::new(), String::new()])
    );
    planner.work(&[Act::LargeFms(-1), Act::SmallFms(-1)]);
    assert_eq!((planner.page().plan, planner.page().legs), (0, Legs::All));
}

/// [2: TRP-016] [2: TRP-021]
#[test]
fn the_times_are_told_in_the_form_that_the_crew_has_set() {
    let mut planner = Planner::new(&[&two_points]);
    planner.flight.activate(1);
    planner.flight.deck.counted.setup.time = TimeSetting {
        format: TimeFormat::LocalTwentyFour,
        offset_min: -300,
    };
    planner.work(&[]);
    let page = planner.page();
    assert_eq!(page.told_in.0, TimeFormat::LocalTwentyFour);
    assert_eq!(minutes(page.departure), Some(7 * 60));
    assert_eq!(minutes(page.trip.arrival), Some(9 * 60));
    // Where the plan ends the sun rises about six in universal time.
    let [rises, sets] = page.trip.sun.map(|time| minutes(time).unwrap());
    assert!(rises.abs_diff(60) < 30, "{rises}");
    assert!(sets.abs_diff(13 * 60) < 30, "{sets}");
}

/// Without the receiver the place and the speed over the ground are reckoned, and so is what goes by them.
///
/// [2: MAP-228] [2: TRP-005 failure] [2: TRP-044]
#[test]
fn what_goes_by_a_reckoned_place_says_so() {
    let mut planner = Planner::new(&[&two_points]);
    planner.flight.stored.keep(&through(&["AA", "BB"])).unwrap();
    planner.flight.says.nose_deg = Some(350.0);
    planner.flight.says.east_deg = Some(10.0);
    planner.flight.says.mach = Some(0.2);
    planner.flight.at = Some(LatLon::new(1.5, 0.0));
    planner.flight.activate(2);
    planner.work(&[]);
    let page = planner.page();
    assert!(!page.is_speed_reckoned && !page.is_way_reckoned);
    planner.beside.airspeed_kt = None;
    planner.flight.at = None;
    planner.flight.says.ground_kt = None;
    planner.flight.says.track_deg = None;
    for _ in 0..200 {
        planner.work(&[]);
    }
    let page = planner.page();
    assert!(page.is_speed_reckoned && page.is_way_reckoned);
    // A speed that comes from the last airspeed is none for the airspeed.
    assert!(page.inputs.ground_speed.is_some());
    assert_eq!((page.inputs.airspeed, page.other.airspeed), (None, None));
    // What the crew has entered does not go by the place, unless the way begins or ends there.
    planner.work(&[MANUAL]);
    let page = planner.page();
    assert!(!page.is_speed_reckoned && page.is_way_reckoned);
    planner.work(&[Act::PushFms, Act::SmallFms(1)]);
    assert_eq!(planner.ends(), ["AA", "BB"]);
    assert!(!planner.page().is_way_reckoned);
    planner.work(&[BY_WAYPOINTS, Act::LargeFms(1)]);
    assert!(planner.choose("Set WPT to Present Position"));
    assert_eq!(planner.page().ends[1], End::Here);
    assert!(planner.page().is_way_reckoned);
}

/// [2: TRP-041]
#[test]
fn the_setting_is_told_in_the_unit_of_the_crew_and_counts_as_it_is_set() {
    let mut planner = Planner::new(&[]);
    let before = planner.page();
    assert_eq!(before.setting, before.inputs.setting);
    planner.flight.deck.counted.instruments.pressure = PressureUnit::Hectopascals;
    planner.work(&[]);
    let page = planner.page();
    assert_eq!(
        page.setting,
        Some(AltimeterSetting::Hectopascals { whole: 1_013 })
    );
    assert_eq!(page.inputs.setting, before.inputs.setting);
    assert_eq!(page.told_in.1, PressureUnit::Hectopascals);
}

/// [2: TRP-013] [2: SYS-339]
#[test]
fn a_track_is_from_the_north_that_the_crew_counts_from() {
    let mut planner = Planner::new(&[&two_points]);
    planner.flight.activate(1);
    planner.work(&[Act::PushFms, Act::LargeFms(1), Act::SmallFms(1)]);
    for by_waypoints in [false, true] {
        if by_waypoints {
            planner.work(&[BY_WAYPOINTS]);
        }
        for (north, track) in [(North::Magnetic, 350), (North::True, 360)] {
            planner.flight.deck.counted.setup.units.north = north;
            planner.work(&[]);
            assert_eq!(
                planner.trip().track,
                Some(track),
                "{by_waypoints} {north:?}"
            );
        }
    }
}

/// How many legs the plan has that is chosen in the same moment is not known yet.
///
/// [2: TRP-042]
#[test]
fn a_leg_is_not_counted_by_the_plan_before() {
    let mut planner = Planner::new(&[&two_points]);
    for points in [&["AA", "BB", "CC"][..], &["AA", "BB"]] {
        planner.flight.stored.keep(&through(points)).unwrap();
    }
    planner.work(&[Act::PushFms]);
    for (plan, legs) in [(1, 2), (2, 1)] {
        planner.work(&[Act::SmallFms(1), Act::LargeFms(1), Act::SmallFms(3)]);
        let page = planner.page();
        assert_eq!((page.plan, page.legs), (plan, Legs::All));
        planner.work(&[Act::SmallFms(3)]);
        assert_eq!(planner.page().legs, Legs::Leg(legs));
        planner.work(&[Act::LargeFms(-1)]);
    }
}
