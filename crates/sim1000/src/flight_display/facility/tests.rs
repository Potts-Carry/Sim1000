// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::memory::Ident;
use sim1000_avionics::facility::Facility;
use sim1000_avionics::flight_display::{FlightDisplay, Heard};
use sim1000_avionics::waypoint_page::Service;

use super::*;
use crate::seen::{Seen, instrument, near, texts};

/// The scene of the flight display with the name.
const SCENE: usize = 18;

fn told(facility: Option<Facility>) -> Vec<Seen> {
    let display = FlightDisplay {
        heard: Heard {
            facility,
            ..Heard::default()
        },
        ..FlightDisplay::default()
    };
    instrument(&display, SCENE)
}

fn tower(service: &str, has_others: bool) -> Facility {
    Facility {
        airport: Ident::new("KAAA").unwrap(),
        service: Service::new(service).unwrap(),
        has_others,
    }
}

/// [2: CNS-010]
#[test]
fn the_name_stands_below_the_box_with_a_sign_when_others_have_the_frequency() {
    assert!(texts(&told(None), GREEN).is_empty());
    let alone = texts(&told(Some(tower("Tower", false))), GREEN);
    let [(name, at)] = &alone[..] else {
        panic!("{alone:?}");
    };
    assert_eq!(name, "KAAA TOWER");
    // As in 02177-03b#fig-4-1.
    assert!(near(*at, [898.0, 69.5]), "{at:?}");
    let both = texts(&told(Some(tower("Tower", true))), GREEN);
    let [(same, there), (sign, beside)] = &both[..] else {
        panic!("{both:?}");
    };
    assert_eq!((same.as_str(), sign.as_str()), ("KAAA TOWER", "+"));
    // It is behind the name, whose middle that is.
    assert!(near(*at, *there) && (45.0..70.0).contains(&(beside[0] - at[0])));
}
