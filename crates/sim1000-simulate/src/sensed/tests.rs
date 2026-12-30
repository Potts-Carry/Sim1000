// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::laws::static_pressure;
use avionics_base::readings::{
    AltimeterSetting, Bearing, Feet, Message, Reading, State, Transponder,
};
use avionics_simulate::Sensed;
use glam::{DQuat, DVec3};
use sim_avionics_bay::{AirData, Attitude, SatelliteFix};
use sim_core::analog::auxiliary::EngineSources;
use sim_core::{AirframeArticulation, SimInstant, SourceValidity, StampedReading};
use sim_geo::UtcTime;
use sim_gnss::Bounds;
use sim1000_avionics::data_bar::{Datum, Item, Says};
use sim1000_avionics::engine_strip::Pointer;
use sim1000_avionics::flight_display::FlightDisplay;

use super::*;

/// Level flight to magnetic north, as the sensors of the simulator measure it.
pub(crate) const LIES: Attitude = Attitude {
    body_to_level: DQuat::IDENTITY,
    rates_body_rad_s: DVec3::ZERO,
    specific_force_m_s2: Some(DVec3::new(0.0, 0.0, -9.806_65)),
};

/// The air at sea level, and 250 knots.
pub(crate) const AIR: AirData = AirData {
    static_pa: Some(101_325.0),
    impact_pa: Some(10_498.2),
    temperature_k: Some(288.15),
};

/// Steps `set` at `millis` with two units that measure then, if they give anything.
pub(crate) fn fly(set: &mut Set, millis: u64, lies: Option<Attitude>, air: Option<AirData>) {
    let ticks = u128::from(TICKS_PER_SECOND) / 1_000 * u128::from(millis);
    let now = SimInstant::from_ticks_u128(ticks);
    let lies = lies.map(|value| StampedReading::new(value, now, SourceValidity::Valid));
    let air = air.map(|value| StampedReading::new(value, now, SourceValidity::Valid));
    step_with(set, now, lies, air, None, &AirframeArticulation::default());
}

/// Steps `set` at `millis` in an aircraft whose engine turns at `rpm`, and whose other units are silent.
pub(crate) fn run_engine(set: &mut dyn InstalledAvionics, millis: u64, rpm: f64) {
    let now = at(millis);
    step_with(set, now, None, None, None, &with_engine(rpm));
}

fn at(millis: u64) -> SimInstant {
    SimInstant::from_ticks_u128(u128::from(TICKS_PER_SECOND) / 1_000 * u128::from(millis))
}

fn with_engine(rpm: f64) -> AirframeArticulation {
    let mut airframe = AirframeArticulation::default();
    airframe.gauges.fuel_tanks_lbs = [Some(120.0), Some(90.0), None, None, None];
    airframe.gauges.engine_count = 1;
    for engine in &mut airframe.gauges.engines {
        engine.sources = EngineSources {
            rpm: true,
            flow: true,
            egt: true,
            temperature: true,
            pressure: true,
        };
        engine.rpm = rpm;
        engine.fuel_flow_gph = 9.0;
        engine.egt_deg_f = 1_400.0;
        engine.oil_temp_deg_f = 185.0;
        engine.oil_pressure_psi = 71.0;
    }
    airframe
}

/// What the transponder of `set` says at `millis`, in the air. The set does not hear of it.
pub(crate) fn transponder(set: &Set, millis: u64) -> Transponder {
    let sensed = senses(set, millis, Geodetic::from_degrees(60.0, -30.0, 1_000.0));
    let [one] = sensed.readings().transponders else {
        panic!("one is fitted");
    };
    one.read_at(Message::at(one))
}

/// What the units of `set` say at `millis` in the air over `place`. The set does not hear of it.
pub(crate) fn senses(set: &Set, millis: u64, place: Geodetic) -> Sensed {
    let ticks = u128::from(TICKS_PER_SECOND) / 1_000 * u128::from(millis);
    let mut set = set.clone();
    read_with(
        (SimInstant::from_ticks_u128(ticks), place),
        (None, None, None),
        &AirframeArticulation::default(),
        |readings| set.sensors_mut().sense(readings).clone(),
    )
}

/// What the flight display shows.
pub(crate) fn shown(set: &Set) -> FlightDisplay {
    *set.deck().flight_display().unwrap().unit.shown()
}

fn near(value: Option<f64>, wanted: f64, by: f64) {
    let value = value.unwrap();
    assert!((value - wanted).abs() < by, "{value} is not {wanted}");
}

#[test]
fn what_the_sensors_measure_is_on_the_flight_display() {
    let mut set = Set::switched_on(Rc::default());
    let lies = Attitude {
        body_to_level: DQuat::from_axis_angle(DVec3::Z, 90_f64.to_radians())
            * DQuat::from_axis_angle(DVec3::Y, 10_f64.to_radians())
            * DQuat::from_axis_angle(DVec3::X, 30_f64.to_radians()),
        ..LIES
    };
    fly(&mut set, 20, Some(lies), Some(AIR));
    let seen = shown(&set);
    near(seen.attitude.pitch.valid().map(|it| it.0), 10.0, 0.01);
    near(seen.attitude.bank.valid().map(|it| it.0), 30.0, 0.01);
    near(seen.heading.valid().map(|it| it.0), 90.0, 0.01);
    near(seen.airspeed.valid().map(|it| it.0), 250.0, 0.1);
    near(seen.altitude.valid().map(|it| it.0), 0.0, 1.0);
    // The receiver has found nothing, and nothing is made up for it.
    let track: Reading<Bearing> = seen.over_ground.track.measured().unwrap();
    assert_eq!(track.state(), State::NoData);
    assert!(set.deck().multi_function_display().is_some());
}

/// Steps `set` at `millis` with a receiver that finds the aircraft at this place, on its way to true north
/// at 100 knots.
pub(crate) fn fly_over(set: &mut Set, millis: u64, [lat_deg, lon_deg]: [f64; 2]) {
    let ticks = u128::from(TICKS_PER_SECOND) / 1_000 * u128::from(millis);
    let now = SimInstant::from_ticks_u128(ticks);
    let fix = SatelliteFix {
        at: now,
        utc: UtcTime::from_unix_seconds(0.0),
        position: Geodetic::from_degrees(lat_deg, lon_deg, 500.0),
        velocity_ned_m_s: DVec3::new(51.444, 0.0, 0.0),
        accuracy: Bounds {
            horizontal_m: 3.0,
            vertical_m: 5.0,
        },
        protection: None,
        corrected: false,
        height_held: false,
    };
    step_with(
        set,
        now,
        None,
        None,
        Some(fix),
        &AirframeArticulation::default(),
    );
}

/// The track of a place that is measured.
fn track(set: &Set) -> Reading<Bearing> {
    shown(set).over_ground.track.measured().unwrap()
}

#[test]
fn the_track_is_shown_from_magnetic_north() {
    // Magnetic north lies 12 degrees to the west of true north in Delaware, and 13 to the east in Alaska.
    for (place, wanted) in [([39.1, -75.5], 12.0), ([61.2, -150.0], 346.0)] {
        let mut set = Set::switched_on(Rc::default());
        fly_over(&mut set, 20, place);
        near(track(&set).valid().map(|it| it.0), wanted, 1.5);
        let right = set.deck().multi_function_display().unwrap();
        let mut data = right.unit.shown().data.into_iter();
        let its = data.find_map(|datum| match datum.measured()? {
            Datum {
                item: Item::Track,
                says: Says::Direction(track),
            } => track,
            _ => None,
        });
        near(its.map(f64::from), wanted, 1.5);
    }
}

#[test]
fn a_receiver_that_finds_nothing_any_more_has_no_track_for_long() {
    let mut set = Set::switched_on(Rc::default());
    fly_over(&mut set, 20, [39.1, -75.5]);
    assert_eq!(track(&set).state(), State::Valid);
    fly(&mut set, 10_000, Some(LIES), Some(AIR));
    assert_ne!(track(&set).state(), State::Valid);
}

#[test]
fn a_steady_climb_is_shown_as_one() {
    let mut set = Set::switched_on(Rc::default());
    for step in 1..=1_500_u32 {
        // 1,200 feet a minute.
        let altitude = Feet(5_000.0 + 0.4 * f64::from(step));
        let air = AirData {
            static_pa: static_pressure(altitude),
            ..AIR
        };
        fly(&mut set, u64::from(step) * 20, Some(LIES), Some(air));
    }
    near(
        shown(&set).vertical_speed.valid().map(|it| it.0),
        1_200.0,
        5.0,
    );
    near(shown(&set).altitude.valid().map(|it| it.0), 5_600.0, 5.0);
}

#[test]
fn a_unit_that_falls_silent_is_not_shown_for_long() {
    let mut set = Set::switched_on(Rc::default());
    fly(&mut set, 20, Some(LIES), Some(AIR));
    fly(&mut set, 40, None, None);
    let seen = shown(&set);
    let valid = [seen.attitude.pitch.state(), seen.airspeed.state()];
    assert_eq!(valid, [State::Valid; 2]);
    fly(&mut set, 5_000, None, None);
    let seen = shown(&set);
    assert_ne!(seen.attitude.pitch.state(), State::Valid);
    assert_ne!(seen.airspeed.state(), State::Valid);
}

#[test]
fn the_keys_for_the_altimeter_turn_its_setting_with_the_next_step() {
    let mut set = Set::switched_on(Rc::default());
    fly(&mut set, 20, Some(LIES), Some(AIR));
    let setting = |hundredths| AltimeterSetting::InchesOfMercury { hundredths };
    assert_eq!(shown(&set).altimeter, setting(2_992));
    for key in [PanelKey::BaroUp, PanelKey::BaroUp, PanelKey::BaroLocal] {
        set.press(key);
    }
    assert_eq!(shown(&set).altimeter, setting(2_992), "not before a step");
    fly(&mut set, 40, Some(LIES), Some(AIR));
    assert_eq!(shown(&set).altimeter, setting(2_994));
    set.press(PanelKey::BaroDown);
    fly(&mut set, 60, Some(LIES), Some(AIR));
    assert_eq!(shown(&set).altimeter, setting(2_993));
    fly(&mut set, 80, Some(LIES), Some(AIR));
    assert_eq!(shown(&set).altimeter, setting(2_993), "each key once");
}

#[test]
fn the_keys_for_the_heading_turn_and_push_its_knob_with_the_next_step() {
    let mut set = Set::switched_on(Rc::default());
    fly(&mut set, 20, Some(LIES), Some(AIR));
    assert_eq!(shown(&set).selected_heading, Some(360));
    let mut after = |millis, keys: &[PanelKey]| {
        for key in keys {
            set.press(*key);
        }
        fly(&mut set, millis, Some(LIES), Some(AIR));
        shown(&set).selected_heading
    };
    let [left, right, sync] = [
        PanelKey::HeadingLeft,
        PanelKey::HeadingRight,
        PanelKey::HeadingSync,
    ];
    assert_eq!(after(40, &[left, left, left]), Some(357));
    assert_eq!(after(60, &[right]), Some(358));
    assert_eq!(
        after(80, &[PanelKey::Autopilot]),
        Some(358),
        "each key once"
    );
    // The aircraft flies to the north.
    assert_eq!(after(100, &[sync]), Some(360));
}

#[test]
fn the_engine_and_the_tanks_are_on_the_strip() {
    let mut set = Set::switched_on(Rc::default());
    run_engine(&mut set, 20, 2_300.0);
    let strip = set.deck().multi_function_display().unwrap();
    let strip = strip.unit.shown().engine;
    let at = |pointer: Pointer, wanted| near(pointer.at.map(f64::from), wanted, 0.01);
    at(strip.speed, 2_300.0);
    at(strip.fuel_flow, 9.0);
    at(strip.oil_pressure, 71.0);
    at(strip.oil_temperature, 185.0);
    let [left, right] = strip.fuel;
    at(left, 20.0);
    at(right, 15.0);
    let exhaust = strip.exhaust.unwrap();
    assert_eq!(exhaust.cylinder, NonZeroU8::MIN);
    near(Some(f64::from(exhaust.fahrenheit)), 1_400.0, 0.01);
    // Of these the simulator tells nothing, and nothing is made up.
    assert_eq!((strip.volts, strip.amperes), ([None; 2], [None; 2]));
}

#[test]
fn a_set_steps_every_twenty_milliseconds() {
    let mut set = Set::switched_on(Rc::default());
    assert_eq!(set.period(), TickSpan::from_ticks(TICKS_PER_SECOND / 50));
    assert!(!set.take_autopilot(), "before its first step");
    assert_eq!(set.units().standby, 0, "how the aircraft really moves");
}

#[test]
fn both_com_radios_report_initial_frequencies_and_accept_tuning() {
    let mut set = Set::switched_on(Rc::default());
    fly(&mut set, 20, Some(LIES), Some(AIR));
    let freqs = |set: &Set| {
        let coms = shown(set).com_radios;
        [coms.first.frequencies, coms.second.frequencies]
            .map(|it| it.and_then(|pair| Some((pair.active?, pair.standby?))))
    };
    assert_eq!(freqs(&set), [Some((118_000, 118_000)); 2]);
    for (number, khz) in [(1, 121_500.0), (2, 123_450.0)] {
        tune(
            set.sensors_mut(),
            &Tune {
                radio: Unit {
                    kind: UnitKind::Com,
                    number,
                },
                active: Some(Kilohertz(khz)),
                standby: Some(Kilohertz(119_700.0)),
            },
        );
    }
    fly(&mut set, 40, Some(LIES), Some(AIR));
    assert_eq!(
        freqs(&set),
        [Some((121_500, 119_700)), Some((123_450, 119_700))]
    );
}
