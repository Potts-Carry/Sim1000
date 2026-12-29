// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What goes into the figures by itself.

use avionics_base::readings::{Celsius, Knots, UnitKind};

use super::Inputs;
use crate::data_bar::Sources;
use crate::unit::told;

/// What the sensors say of what the crew can enter.
pub(super) fn automatic(sources: &Sources<'_>) -> Inputs {
    let Sources { now, readings, .. } = *sources;
    let counted = sources.counted;
    let ground = counted.plan.whereabouts(now, readings);
    // One that is only reckoned comes from the airspeed that was there last.
    let of_the_satellites = ground
        .measured()
        .and_then(|ground| ground.ground_speed.valid());
    let ground = ground.either();
    let air = told(readings.air, UnitKind::AirData, 1, now);
    let receiver = told(readings.position, UnitKind::SatelliteReceiver, 1, now);
    let altitude = counted.instruments.altitude.valid();
    let but_the_temperature = Inputs {
        departure: counted.utility.time_of_day(),
        ground_speed: knots(ground.ground_speed.valid()),
        fuel_flow: sources.flow(),
        fuel: sources.fuel(),
        airspeed: knots(air.airspeed.valid().or(of_the_satellites)),
        altitude: altitude
            .or_else(|| receiver.height_above_sea.valid())
            .map(|altitude| altitude.0),
        setting: Some(counted.instruments.altimeter.setting()),
        temperature: None,
    };
    let still: Option<Celsius> = air.outside_temperature.valid();
    Inputs {
        temperature: still.and_then(|still| but_the_temperature.at_the_probe(still)),
        ..but_the_temperature
    }
}

/// So many knots, for what tells a speed.
fn knots(speed: Option<Knots>) -> Option<f64> {
    speed.map(|speed| speed.0)
}
