// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{
    Message, NavSignal, Quantity, Radio, Range, Reading, Readings, UnitKind, Variation,
};
use avionics_base::time::STEP;

use super::*;
use crate::engine_strip::Counted;
use crate::unit::{Act, FlightUnit};

const FIRST: Source = Source::Radio(Which::First);
const SECOND: Source = Source::Radio(Which::Second);
const VOR: f64 = 113_900.0;

fn is<Q: Quantity>(value: f64) -> Reading<Q> {
    Reading::measured(value, Range::new(value - 1.0, value + 1.0).unwrap())
}

/// The first radio on this frequency, and what it hears there; the second one hears nothing.
fn shown(chosen: [Option<Source>; 2], khz: f64, signal: NavSignal) -> [Option<Pointer>; 2] {
    shown_from(North::Magnetic, None, (chosen, khz, signal))
}

/// The same from this north, where magnetic north lies so far to the `east`.
fn shown_from(
    north: North,
    east: Option<f64>,
    (chosen, khz, signal): ([Option<Source>; 2], f64, NavSignal),
) -> [Option<Pointer>; 2] {
    let now = Time::START;
    let radios = [(1, khz), (2, 117_800.0)].map(|(number, khz)| {
        let radio = Radio {
            active: is(khz),
            standby: is(108_000.0),
            ..Radio::default()
        };
        Message::measured(now, UnitKind::Nav, number, radio)
    });
    let signals = [Message::measured(now, UnitKind::Nav, 1, signal)];
    let readings = Readings {
        radios: &radios,
        signals: &signals,
        variation: east.map(|east| {
            let field = Variation { east: is(east) };
            Message::measured(now, UnitKind::SatelliteReceiver, 1, field)
        }),
        ..Readings::NONE
    };
    Bearings { chosen }.shown(now, &readings, &FlightPlan::default(), north)
}

/// A station tells its radials from magnetic north, and the pointer stands on the card of the display.
#[test]
fn a_radial_is_shown_from_the_north_of_the_display() {
    let to = |north, east| {
        let pointers = shown_from(north, east, ([Some(FIRST), None], VOR, on_radial(90.0)));
        let to = pointers[0].unwrap().to;
        to.map(|to| to.measured().unwrap().round())
    };
    assert_eq!(to(North::Magnetic, Some(4.0)), Some(270.0));
    assert_eq!(to(North::True, Some(4.0)), Some(274.0));
    assert_eq!(to(North::True, Some(-95.0)), Some(175.0));
    assert_eq!(to(North::Magnetic, None), Some(270.0));
    assert_eq!(to(North::True, None), None);
}

fn on_radial(radial: f64) -> NavSignal {
    NavSignal {
        khz: is(VOR),
        heard: Reading::told(Heard::Vor),
        radial: is(radial),
        ..NavSignal::default()
    }
}

/// [2: PFD-112, PFD-247] [2: SYS-192, SYS-193]
#[test]
fn each_key_goes_from_source_to_source_for_its_own_pointer() {
    let mut unit = FlightUnit::new(Time::START);
    let mut counted = Counted::default();
    let mut now = Time::START;
    let mut press = |label: &str| {
        now = now.after(STEP);
        let keys = unit.shown().softkeys;
        let slot = keys.iter().zip(1..).find_map(|(key, slot)| {
            let key = key.as_ref()?;
            (key.label == label).then_some(slot)
        });
        let act = slot.map(Act::Softkey);
        unit.step(now, &Readings::NONE, &mut counted, act).unwrap();
        unit.shown()
            .stations
            .pointers
            .map(|one| one.map(|one| one.source))
    };
    assert_eq!(press(""), [None; 2]);
    assert_eq!(press("PFD Opt"), [None; 2]);
    assert_eq!(press("Bearing 1"), [Some(FIRST), None]);
    assert_eq!(press("Bearing 1"), [Some(SECOND), None]);
    assert_eq!(press("Bearing 2"), [Some(SECOND), Some(FIRST)]);
    let gps = Some(Source::Satellites);
    assert_eq!(press("Bearing 1"), [gps, Some(FIRST)]);
    assert_eq!(press("Bearing 1"), [None, Some(FIRST)]);
    assert_eq!(press("Bearing 1"), [Some(FIRST); 2]);
}

/// [2: PFD-107, PFD-109]
#[test]
fn a_pointer_shows_the_way_to_the_station_and_its_window_the_name() {
    let mut signal = on_radial(74.0);
    let by = |signal| shown([Some(FIRST), None], VOR, signal);
    let pointer = |name, to| Pointer {
        source: FIRST,
        name: Some(name),
        to: Some(Placed::Measured(to)),
        distance_nm: None,
    };
    let frequency = Name::Frequency(113_900);
    assert_eq!(by(signal), [Some(pointer(frequency, 254.0)), None]);
    let letters = Ident::new("TOP").unwrap();
    signal.letters = Reading::told(letters);
    let named = pointer(Name::Letters(letters), 254.0);
    assert_eq!(by(signal), [Some(named), None]);
    signal.radial = is(300.0);
    assert_eq!(by(signal)[0].unwrap().to, Some(Placed::Measured(120.0)));
}

/// [2: PFD-111 invalid]
#[test]
fn without_a_station_or_a_waypoint_there_is_a_window_and_no_pointer() {
    let nothing = NavSignal {
        khz: is(VOR),
        heard: Reading::told(Heard::Nothing),
        ..NavSignal::default()
    };
    // What is heard on another frequency says nothing of this one.
    let elsewhere = NavSignal {
        khz: is(115_000.0),
        ..on_radial(74.0)
    };
    // A radial from nobody knows what is no way to a station.
    let unknown = NavSignal {
        heard: Reading::no_data(),
        ..on_radial(74.0)
    };
    for signal in [nothing, elsewhere, unknown, NavSignal::default()] {
        let of = |source, khz| {
            Some(Pointer {
                source,
                name: Some(Name::Frequency(khz)),
                to: None,
                distance_nm: None,
            })
        };
        let wanted = [of(FIRST, 113_900), of(SECOND, 117_800)];
        assert_eq!(shown([Some(FIRST), Some(SECOND)], VOR, signal), wanted);
    }
    let gps = Some(Pointer {
        source: Source::Satellites,
        name: None,
        to: None,
        distance_nm: None,
    });
    let by = [None, Some(Source::Satellites)];
    assert_eq!(shown(by, VOR, on_radial(74.0)), [None, gps]);
}

/// [2: PFD-108]
#[test]
fn on_the_frequency_of_a_localizer_there_is_neither() {
    let localizer = NavSignal {
        khz: is(110_300.0),
        heard: Reading::told(Heard::Localizer),
        inbound: is(90.0),
        ..NavSignal::default()
    };
    let [first, second] = shown([Some(FIRST), Some(SECOND)], 110_300.0, localizer);
    assert_eq!(first, None);
    assert!(second.is_some());
}
