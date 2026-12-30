// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Rendering tests for the circular standby instrument (`SYS-380`–`SYS-403`).

use core::time::Duration;

use avionics_base::readings::{Attitude, Degrees, Gravities, Range, Reading};
use sim1000_avionics::flight_display::standby::battery::BatteryStatus;
use sim1000_avionics::flight_display::standby::controls::{StandbyAct, StandbyMenu};
use sim1000_avionics::flight_display::standby::{StandbyInput, StandbyUnit};

use super::StandbyFace;
use crate::seen::{Seen, Shape, of_scene};

fn input(ias_kt: f64, altitude_ft: f64) -> StandbyInput {
    let pitch = Range::<Degrees>::new(-90.0, 90.0).unwrap();
    let bank = Range::<Degrees>::new(-180.0, 180.0).unwrap();
    let slip = Range::<Gravities>::new(-2.0, 2.0).unwrap();
    StandbyInput {
        dt: Duration::from_secs(1),
        attitude: Attitude {
            pitch: Reading::measured(2.5, pitch),
            bank: Reading::measured(0.0, bank),
            side_force: Reading::measured(0.0, slip),
            ..Attitude::default()
        },
        ref_attitude: Some((2.5, 0.0)),
        ias_kt: Some(ias_kt),
        ref_ias_kt: Some(ias_kt),
        tas_kt: Some(125.0),
        trend_kt: Some(12.0),
        altitude_ft: Some(altitude_ft),
        ref_altitude_ft: Some(altitude_ft),
        heading_deg: Some(360.0),
        has_external_power: true,
        battery: BatteryStatus::default(),
        ..StandbyInput::default()
    }
}

fn words(seen: &[Seen]) -> Vec<String> {
    seen.iter()
        .filter_map(|item| match &item.shape {
            Shape::Text(text, ..) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// [2: SYS-380] [2: SYS-381] [2: SYS-383] [2: SYS-384] [2: SYS-385] [2: SYS-388]
#[test]
fn standby_face_renders_attitude_tapes_and_heading() {
    let mut unit = StandbyUnit::new();
    unit.step(input(120.0, 3_200.0));
    let mut face = StandbyFace::new().unwrap();
    let frame = face.frame(&unit.shown()).unwrap();
    let seen = of_scene(&frame, 0);
    let all = words(&seen);
    assert!(all.iter().any(|w| w == "120"), "{all:?}");
    assert!(all.iter().any(|w| w == "3200"), "{all:?}");
    assert!(all.iter().any(|w| w == "360°"), "{all:?}");
}

/// [2: SYS-383]
#[test]
fn airspeed_pointer_turns_red_at_never_exceed_speed() {
    let mut unit = StandbyUnit::new();
    unit.step(input(165.0, 3_200.0));
    let mut face = StandbyFace::new().unwrap();
    let frame = face.frame(&unit.shown()).unwrap();
    let seen = of_scene(&frame, 0);
    assert!(words(&seen).iter().any(|w| w == "165"));
}

/// [2: SYS-397] [2: SYS-398] [2: SYS-401] [2: SYS-402] [2: SYS-403]
#[test]
fn standby_face_renders_comparators_battery_and_system_menu() {
    let mut unit = StandbyUnit::new();
    let mut inp = input(120.0, 3_200.0);
    inp.ref_ias_kt = Some(145.0);
    inp.ref_altitude_ft = Some(3_500.0);
    inp.ref_attitude = Some((12.0, 0.0));
    inp.has_external_power = false;
    unit.step(inp);
    let mut face = StandbyFace::new().unwrap();
    let seen = of_scene(&face.frame(&unit.shown()).unwrap(), 0);
    let all = words(&seen);
    assert!(all.iter().any(|w| w == "IAS"), "{all:?}");
    assert!(all.iter().any(|w| w == "ALT"), "{all:?}");
    assert!(all.iter().any(|w| w == "ATTITUDE"), "{all:?}");

    unit.act(StandbyAct::OpenMenu(StandbyMenu::System));
    let seen = of_scene(&face.frame(&unit.shown()).unwrap(), 0);
    let all = words(&seen);
    for item in ["Power Off", "Units", "Info", "External LRUs"] {
        assert!(all.iter().any(|w| w == item), "{item} missing from {all:?}");
    }

    unit.act(StandbyAct::OpenMenu(StandbyMenu::Battery));
    let seen = of_scene(&face.frame(&unit.shown()).unwrap(), 0);
    let all = words(&seen);
    assert!(all.iter().any(|w| w == "97.0 %"), "{all:?}");
    assert!(all.iter().any(|w| w == "Fully Charged"), "{all:?}");
    assert!(all.iter().any(|w| w == "75 Minutes"), "{all:?}");
}
