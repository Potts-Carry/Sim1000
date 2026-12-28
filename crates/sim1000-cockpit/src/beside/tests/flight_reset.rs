// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A new flight resets flight-scoped state (minimum arming and altitude alerter).

use avionics_base::readings::{AirData, Airframe};
use sim1000_avionics::minimum_altitude::Stage as MinimumStage;
use sim1000_avionics::selected_altitude::Stage as AltitudeStage;

use super::*;

struct Aloft([Message<AirData>; 1], Message<Airframe>);

impl Observation for Aloft {
    fn readings(&self) -> Readings<'_> {
        Readings {
            air: &self.0,
            airframe: Some(self.1),
            ..Readings::NONE
        }
    }
}

fn aloft_frame(
    beside: &mut Beside<Aloft>,
    feet: Option<f64>,
    is_new_flight: bool,
    set_clock: Option<u64>,
) {
    let turn = |pacer: &mut Pacer, events: &mut Events| {
        let clock_set = set_clock.map(|micros| pacer.set_clock(micros, events));
        let steps = pacer.frame(avionics_base::time::STEP);
        let at = steps.clone().last().unwrap();
        let seen = feet.map(|feet| {
            let air = AirData {
                pressure_altitude: Reading::measured(feet, Range::new(-2_000.0, 50_000.0).unwrap()),
                ..AirData::default()
            };
            let frame = Airframe {
                on_ground: Reading::told(false),
                ..Airframe::default()
            };
            Aloft(
                [Message::measured(at, UnitKind::AirData, 1, air)],
                Message::measured(at, UnitKind::Airframe, 1, frame),
            )
        });
        Turn {
            clock_set,
            is_new_flight,
            steps,
            seen,
            changes: Vec::new(),
        }
    };
    beside.go_on(turn).unwrap();
}

/// Arms a 1,200 ft minimum and reaches a 2,000 ft selected altitude.
fn armed_and_reached() -> Beside<Aloft> {
    let mut beside = Beside::new();
    aloft_frame(&mut beside, Some(2_000.0), false, Some(0));
    for act in [
        Act::Softkey(10),
        Act::LargeFms(8),
        Act::SmallFms(1),
        Act::Enter,
        Act::SmallFms(120),
        Act::SelectAltitude(2_000),
    ] {
        beside.take(Hand {
            on: Display::Flight,
            act,
        });
    }
    aloft_frame(&mut beside, Some(2_000.0), false, None);
    let shown = beside.left().unwrap().unit.shown();
    assert_eq!(shown.settings.minimum.unwrap().feet, 1_200);
    assert_eq!(shown.selected_altitude.stage, AltitudeStage::Reached);
    beside
}

/// Starting a new flight in the air below a previously armed minimum must not report `Reached`,
/// and starting within seconds of a previously reached selected altitude must not report `Left`.
///
/// [2: PFD-193] [2: PFD-241]
#[test]
fn a_new_flight_disarms_minimum_and_resets_altitude_alerter() {
    // Mid-flight clock_set without is_new_flight keeps arming and alerter state.
    let mut mid_flight = armed_and_reached();
    aloft_frame(&mut mid_flight, Some(1_000.0), false, Some(500_000));
    let shown = mid_flight.left().unwrap().unit.shown();
    assert_eq!(shown.settings.minimum.unwrap().stage, MinimumStage::Reached);
    assert_eq!(shown.selected_altitude.stage, AltitudeStage::Left);

    // New flight clears arming and alerter state, keeps configured values, and re-arms on climb.
    let mut beside = armed_and_reached();
    aloft_frame(&mut beside, Some(1_000.0), true, Some(1_000_000));
    let shown = beside.left().unwrap().unit.shown();
    assert_eq!(shown.settings.minimum.unwrap().feet, 1_200);
    assert_eq!(shown.settings.minimum.unwrap().stage, MinimumStage::Set);
    assert_eq!(shown.selected_altitude.feet, Some(2_000));
    assert_eq!(shown.selected_altitude.stage, AltitudeStage::Approaching);
    aloft_frame(&mut beside, Some(1_360.0), false, None);
    aloft_frame(&mut beside, Some(1_000.0), false, None);
    let shown = beside.left().unwrap().unit.shown();
    assert_eq!(shown.settings.minimum.unwrap().stage, MinimumStage::Reached);

    // New flight without clock_set or seen drops the cached reading instead of replaying it.
    let mut silent = armed_and_reached();
    aloft_frame(&mut silent, None, true, None);
    let shown = silent.left().unwrap().unit.shown();
    assert_eq!(shown.altitude.valid(), None);
    assert_eq!(shown.settings.minimum.unwrap().stage, MinimumStage::Set);
}
