// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The satellites over the demonstration. They are made up and stand still, and there is one for each thing that a
//! receiver can make of a satellite but a fault.

use avionics_base::readings::Reception::{Collecting, Ready, Sought, Used};
use avionics_base::readings::{Message, Reading, Reception, Satellite, UnitKind};
use avionics_base::time::Time;

use super::is;

/// The number of each, how far the receiver has got with it, its direction and its height in degrees, and how strong it
/// is, decibel-hertz.
const OVER: [(u8, Reception, [f64; 3]); 13] = [
    (2, Used, [38.0, 62.0, 47.0]),
    (4, Used, [291.0, 24.0, 40.0]),
    (7, Used, [164.0, 48.0, 45.5]),
    (9, Used, [72.0, 31.0, 41.0]),
    (11, Collecting, [201.0, 9.0, 31.0]),
    (14, Used, [330.0, 55.0, 46.0]),
    (17, Used, [118.0, 19.0, 38.0]),
    (20, Used, [245.0, 71.0, 48.5]),
    (22, Used, [15.0, 14.0, 36.0]),
    (25, Ready, [186.0, 27.0, 34.5]),
    (30, Sought, [352.0, 4.0, 0.0]),
    (131, Used, [222.0, 38.0, 39.0]),
    (133, Ready, [240.0, 33.0, 37.5]),
];

/// What the receiver says of them `at` this time.
pub(super) fn say(at: Time) -> Vec<Message<Satellite>> {
    let one = |(number, reception, [azimuth, elevation, signal]): (_, _, [f64; 3])| {
        let is_heard = reception != Sought;
        let satellite = Satellite {
            azimuth: is(azimuth),
            elevation: is(elevation),
            signal: if is_heard {
                is(signal)
            } else {
                Reading::no_data()
            },
            reception: Reading::told(reception),
            is_corrected: Reading::told(reception == Used),
            ..Satellite::of(number)
        };
        Message::measured(at, UnitKind::SatelliteReceiver, 1, satellite)
    };
    OVER.into_iter().map(one).collect()
}
