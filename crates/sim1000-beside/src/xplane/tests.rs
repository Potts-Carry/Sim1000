// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::time::{Duration, Instant};

use avionics_base::readings::{Dme, Heard, Markers, Message, NavSignal, Told};
use avionics_xplane::{StandIn, XPlane};
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::radios::ComSign;
use sim1000_cockpit::Beside;

use super::*;

/// What the units say while the buses have so many volts.
fn seen(volts: [f64; 2]) -> Sensed {
    seen_with(volts, &[])
}

/// The same with these datarefs set in X-Plane.
fn seen_with(volts: [f64; 2], set: &[(String, f32)]) -> Sensed {
    let mut stand_in = StandIn::start().unwrap();
    for (path, value) in set {
        stand_in.set(path, *value);
    }
    stand_in.volts = volts;
    let mut xplane = XPlane::open(stand_in.address(), fitted().unwrap()).unwrap();
    let mut sensors = Sensors::new(fitted().unwrap());
    let (mut pacer, mut events) = (Pacer::new(0), Events::new());
    let mut seen = None;
    for _ in 0..200 {
        stand_in.take().unwrap();
        stand_in.fly(0.02);
        stand_in.send().unwrap();
        let heard = xplane.turn_blocking(Instant::now()).unwrap();
        heard.go_on(&mut pacer, &mut events);
        let record = heard.record.as_ref();
        seen = record.and_then(|record| sensors.sense(record, &pacer));
        if seen.is_some() {
            break;
        }
    }
    seen.unwrap()
}

/// What the flight display shows with these datarefs set in X-Plane.
fn shown_with(set: &[(String, f32)]) -> FlightDisplay {
    let mut stand_in = StandIn::start().unwrap();
    for (path, value) in set {
        stand_in.set(path, *value);
    }
    let mut xplane = XPlane::open(stand_in.address(), fitted().unwrap()).unwrap();
    let mut sensors = Sensors::new(fitted().unwrap());
    let mut beside = Beside::new();
    for _ in 0..200 {
        stand_in.take().unwrap();
        stand_in.fly(0.02);
        stand_in.send().unwrap();
        let heard = xplane.turn_blocking(Instant::now()).unwrap();
        beside.go_on(turn(&heard, &mut sensors)).unwrap();
        if let Some(left) = beside.left() {
            return *left.unit.shown();
        }
    }
    panic!("the display stays dark");
}

/// Whether the attitude, the air data, the track, the engine and each radio say something.
fn speaks(volts: [f64; 2]) -> ([bool; 4], Vec<bool>) {
    let seen = seen(volts);
    let readings = seen.readings();
    let radios = readings.radios.iter().map(|radio| {
        let radio = radio.read_at(Message::at(radio));
        radio.active.valid().is_some()
    });
    let units = [
        readings.attitude.is_empty(),
        readings.air.is_empty(),
        readings.track.is_empty(),
        readings.engines.is_empty(),
    ];
    (units.map(|is_silent| !is_silent), radios.collect())
}

/// The radios are the two to talk with and the two to navigate by.
#[test]
fn a_unit_speaks_while_a_bus_that_feeds_it_is_alive() {
    let all = ([true; 4], vec![true; 4]);
    assert_eq!(speaks([28.0, 28.0]), all);
    assert_eq!(speaks([10.0, 0.0]), all, "a weak battery is enough");
    let without_the_second = vec![true, false, true, false];
    assert_eq!(speaks([9.9, 28.0]), ([true; 4], without_the_second));
    assert_eq!(speaks([9.9, 9.9]), ([false; 4], vec![false; 4]));
}

#[test]
fn the_transponder_speaks_while_the_first_bus_is_alive() {
    for (volts, speaks) in [([10.0, 0.0], true), ([9.9, 28.0], false)] {
        let seen = seen(volts);
        let [transponder] = seen.readings().transponders else {
            panic!("one is fitted");
        };
        let says = transponder.read_at(Message::at(transponder));
        assert_eq!(says.code.known().is_some(), speaks, "{volts:?}");
    }
}

/// Both radios on ranges, the first with a unit for distances beside it, over a middle marker.
fn stations() -> Vec<(String, f32)> {
    let shown = |name: &str| format!("sim/cockpit2/radios/indicators/{name}");
    let mut set = vec![
        (shown("nav1_type"), 4.0),
        (shown("nav1_bearing_deg_mag"), 30.0),
        (shown("nav2_type"), 4.0),
        (shown("nav2_bearing_deg_mag"), 100.0),
        (shown("nav1_has_dme"), 1.0),
        (shown("nav1_dme_distance_nm"), 12.5),
        (shown("nav2_has_dme"), 1.0),
        (shown("nav2_dme_distance_nm"), 40.0),
        (shown("over_middle_marker"), 1.0),
    ];
    let letters = [
        ("nav1_nav_id", "ENO"),
        ("nav2_nav_id", "MXE"),
        ("nav1_dme_id", "ENO"),
        ("nav2_dme_id", "MXE"),
    ];
    for (name, text) in letters {
        for (place, letter) in text.bytes().enumerate() {
            set.push((shown(&format!("{name}[{place}]")), f32::from(letter)));
        }
    }
    set
}

fn say<T: Told>(messages: &[Message<T>]) -> Vec<T> {
    let say = |message: &Message<T>| message.read_at(Message::at(message));
    messages.iter().map(say).collect()
}

/// What the receivers hear of these stations while the buses have so many volts.
fn hear(volts: [f64; 2]) -> (Vec<NavSignal>, Vec<Dme>, Vec<Markers>) {
    let seen = seen_with(volts, &stations());
    let readings = seen.readings();
    (
        say(readings.signals),
        say(readings.dmes),
        say(readings.markers),
    )
}

/// The unit for distances is on the station of the first radio.
#[test]
fn the_receivers_tell_the_stations_with_their_letters() {
    let (signals, dmes, markers) = hear([28.0, 28.0]);
    let [first, second] = signals.as_slice() else {
        panic!("two are fitted");
    };
    for (signal, letters, radial) in [(first, "ENO", 210.0), (second, "MXE", 280.0)] {
        assert_eq!(signal.heard.known(), Some(Heard::Vor), "{letters}");
        assert_eq!(signal.letters.known().as_deref(), Some(letters));
        assert_eq!(signal.radial.valid().map(|radial| radial.0), Some(radial));
    }
    let [dme] = dmes.as_slice() else {
        panic!("one is fitted");
    };
    assert_eq!(dme.khz, first.khz);
    assert_eq!(dme.letters.known().as_deref(), Some("ENO"));
    assert_eq!(dme.distance.valid().map(|miles| miles.0), Some(12.5));
    let [markers] = markers.as_slice() else {
        panic!("one is fitted");
    };
    let heard = [markers.outer, markers.middle, markers.inner].map(|marker| marker.known());
    assert_eq!(heard, [Some(false), Some(true), Some(false)]);
}

/// The stand-in flies at 100 knots indicated, 3,000 feet up. There the standard air has 9 degrees and 0.915
/// of the density at sea level, and with 29 degrees it is thinner by 7 per cent.
#[test]
fn the_true_airspeed_goes_by_the_temperature_outside() {
    for (outside, knots) in [(9.06, 104.5), (29.06, 108.1)] {
        let path = "sim/cockpit2/temperature/outside_air_temp_degc";
        let shown = shown_with(&[(path.to_owned(), outside)]);
        let speed = shown.outside.true_airspeed.valid().unwrap().0;
        assert!((speed - knots).abs() < 0.2, "{outside}: {speed}");
    }
}

/// The stand-in begins at noon.
#[test]
fn the_time_of_day_comes_from_the_satellite_receiver() {
    let clock = |set: &[(String, f32)]| shown_with(set).clocks.time_of_day;
    let noon = Duration::from_hours(12);
    let since = clock(&[]).and_then(|time| time.checked_sub(noon));
    assert!(
        since.is_some_and(|since| since < Duration::from_mins(1)),
        "{since:?}"
    );
    let failed = "sim/operation/failures/rel_gps".to_owned();
    assert_eq!(clock(&[(failed, 6.0)]), None);
}

/// [2: CNS-077]
#[test]
fn the_letters_of_the_stations_come_to_the_display() {
    let radios = shown_with(&stations()).navigation_radios;
    let letters = [radios.first, radios.second].map(|radio| radio.station);
    assert_eq!(letters.each_ref().map(|letters| &**letters), ["ENO", "MXE"]);
}

/// Which radio is selected, which one transmits or receives and what is heard stands on X-Plane's audio panel.
#[test]
fn the_audio_panel_of_xplane_gives_the_radios_their_signs() {
    let signs = |set: &[(&str, f32)]| {
        let set: Vec<_> = (set.iter())
            .map(|(path, value)| (format!("sim/{path}"), *value))
            .collect();
        let shown = shown_with(&set);
        let coms = shown.com_radios;
        let navs = shown.navigation_radios;
        (
            coms.selected,
            [coms.first.sign, coms.second.sign],
            [navs.first.heard, navs.second.heard],
        )
    };
    let panel = "cockpit2/radios/actuators";
    let selection = format!("{panel}/audio_com_selection");
    let second_heard = format!("{panel}/audio_selection_nav2");
    assert_eq!(
        signs(&[
            (&selection, 6.0),
            ("atc/com1_tx", 1.0),
            ("atc/com2_rx", 1.0)
        ]),
        (
            [true, false],
            [Some(ComSign::Transmitting), Some(ComSign::Receiving)],
            [false; 2]
        )
    );
    assert_eq!(
        signs(&[(&selection, 7.0), (&second_heard, 1.0)]),
        ([false, true], [None; 2], [false, true])
    );
}

/// The first radio has the second bus too.
#[test]
fn the_receivers_hear_while_a_bus_that_feeds_them_is_alive() {
    for (volts, on) in [
        ([10.0, 0.0], [true; 4]),
        ([9.9, 28.0], [true, false, false, false]),
        ([9.9, 9.9], [false; 4]),
    ] {
        let (signals, dmes, markers) = hear(volts);
        let signals = signals.iter().map(|signal| signal.is_on);
        let dmes = dmes.iter().map(|dme| dme.is_on);
        let markers = markers.iter().map(|markers| markers.is_on);
        let is_on: Vec<_> = (signals.chain(dmes).chain(markers))
            .map(|is_on| is_on.known())
            .collect();
        assert_eq!(is_on, on.map(Some), "{volts:?}");
    }
}

/// A simulator that is silent has not been stopped by anybody.
#[test]
fn a_pause_and_a_replay_are_wanted_and_a_silence_is_not() {
    for (simulation, is_paused) in [
        (Simulation::Paused, true),
        (Simulation::Replays, true),
        (Simulation::Silent, false),
    ] {
        assert_eq!(Aircraft::is_paused(simulation), is_paused, "{simulation:?}");
    }
}

#[test]
fn turn_forwards_is_new_flight_from_xplane() {
    let mut stand_in = StandIn::start().unwrap();
    stand_in.clock_s = 10.0;
    let mut xplane = XPlane::open(stand_in.address(), fitted().unwrap()).unwrap();
    let mut sensors = Sensors::new(fitted().unwrap());
    let (mut pacer, mut events) = (Pacer::new(0), Events::new());
    let mut seen_flags = Vec::new();
    let mut got_record = false;
    for _ in 0..200 {
        stand_in.take().unwrap();
        stand_in.fly(0.02);
        stand_in.send().unwrap();
        let heard = xplane.turn_blocking(Instant::now()).unwrap();
        let made = turn(&heard, &mut sensors)(&mut pacer, &mut events);
        seen_flags.push(made.is_new_flight);
        if heard.record.is_some() {
            got_record = true;
            break;
        }
    }
    assert!(got_record);
    assert!(seen_flags.iter().all(|flag| !flag));
    stand_in.clock_s = 0.5;
    let mut got_new = false;
    for _ in 0..200 {
        stand_in.take().unwrap();
        stand_in.fly(0.02);
        stand_in.send().unwrap();
        let heard = xplane.turn_blocking(Instant::now()).unwrap();
        let made = turn(&heard, &mut sensors)(&mut pacer, &mut events);
        if made.is_new_flight {
            got_new = true;
            break;
        }
    }
    assert!(got_new);
}

fn step_xplane(
    stand_in: &mut StandIn,
    xplane: &mut XPlane,
    sensors: &mut Sensors,
    beside: &mut Beside<Seen>,
) {
    stand_in.take().unwrap();
    stand_in.fly(0.02);
    stand_in.send().unwrap();
    let heard = xplane.turn_blocking(Instant::now()).unwrap();
    beside.go_on(turn(&heard, sensors)).unwrap();
}

#[test]
fn xplane_dial_changes_update_altimeter_heading_altitude_and_both_courses() {
    use avionics_base::readings::AltimeterSetting;
    use sim1000_avionics::deck::Hand;
    use sim1000_avionics::softkeys::Display;

    let mut stand_in = StandIn::start().unwrap();
    stand_in.set(
        "sim/cockpit2/gauges/actuators/barometer_setting_in_hg_pilot",
        30.12,
    );
    stand_in.set("sim/cockpit2/autopilot/heading_dial_deg_mag_pilot", 135.0);
    stand_in.set("sim/cockpit2/autopilot/altitude_dial_ft", 7_500.0);
    stand_in.set(
        "sim/cockpit2/radios/actuators/nav1_obs_deg_mag_pilot",
        210.0,
    );
    stand_in.set("sim/cockpit2/radios/actuators/nav2_obs_deg_mag_pilot", 45.0);
    let mut xplane = XPlane::open(stand_in.address(), fitted().unwrap()).unwrap();
    let mut sensors = Sensors::new(fitted().unwrap());
    let mut beside = Beside::new();
    for _ in 0..200 {
        step_xplane(&mut stand_in, &mut xplane, &mut sensors, &mut beside);
        if beside.left().is_some() {
            break;
        }
    }
    let shown = *beside.left().unwrap().unit.shown();
    assert_eq!(
        shown.altimeter,
        AltimeterSetting::InchesOfMercury { hundredths: 3_012 }
    );
    assert_eq!(
        (
            shown.selected_heading.unwrap(),
            shown.selected_altitude.feet
        ),
        (135, Some(7_500))
    );

    // Switch CDI to NAV1, then NAV2 to verify both courses updated regardless of active source.
    for (slot, want) in [(6, Some(210)), (6, Some(45))] {
        beside.take(Hand {
            on: Display::Flight,
            act: Act::Softkey(slot),
        });
        step_xplane(&mut stand_in, &mut xplane, &mut sensors, &mut beside);
        let course = beside.left().unwrap().unit.shown().course;
        assert_eq!(course.measured().unwrap().degrees, want);
    }

    // Switch to HPA and confirm subsequent X-Plane IN altimeter updates display in HPA.
    for slot in [4, 6, 3] {
        beside.take(Hand {
            on: Display::Flight,
            act: Act::Softkey(slot),
        });
        step_xplane(&mut stand_in, &mut xplane, &mut sensors, &mut beside);
    }
    stand_in.set(
        "sim/cockpit2/gauges/actuators/barometer_setting_in_hg_pilot",
        29.82,
    );
    for _ in 0..10 {
        step_xplane(&mut stand_in, &mut xplane, &mut sensors, &mut beside);
        let altimeter = beside.left().unwrap().unit.shown().altimeter;
        if altimeter == (AltimeterSetting::Hectopascals { whole: 1_010 }) {
            return;
        }
    }
    panic!(
        "altimeter did not update to 1010 HPA: {:?}",
        beside.left().unwrap().unit.shown().altimeter
    );
}

#[test]
fn adf_is_fitted_on_bus_one_and_reports_bearing() {
    let mut set = vec![
        (
            "sim/cockpit2/radios/actuators/adf1_frequency_hz".to_owned(),
            350.0,
        ),
        ("sim/cockpit2/radios/actuators/adf1_power".to_owned(), 1.0),
        (
            "sim/cockpit2/radios/indicators/adf1_relative_bearing_deg".to_owned(),
            45.0,
        ),
    ];
    for (place, letter) in "NDB".bytes().enumerate() {
        set.push((
            format!("sim/cockpit2/radios/indicators/adf1_nav_id[{place}]"),
            f32::from(letter),
        ));
    }
    let alive = seen_with([10.0, 0.0], &set);
    let [adf] = alive.readings().adfs else {
        panic!("one ADF is fitted");
    };
    let read = adf.read_at(Message::at(adf));
    assert_eq!(read.is_on.known(), Some(true));
    assert_eq!(read.letters.known().as_deref(), Some("NDB"));
    assert_eq!(read.relative_bearing.valid().map(|deg| deg.0), Some(45.0));

    let dark = seen_with([9.9, 28.0], &set);
    let [adf] = dark.readings().adfs else {
        panic!("one ADF is fitted");
    };
    assert_eq!(adf.read_at(Message::at(adf)).is_on.known(), Some(false));
}

mod servos;
