// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::time::Instant;

use avionics_base::readings::Message;
use avionics_xplane::{StandIn, XPlane};

use super::*;

/// What the units say while the buses have so many volts.
fn seen(volts: [f64; 2]) -> Sensed {
    let mut stand_in = StandIn::start().unwrap();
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
