// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Regression tests covering review findings in the autopilot binding.

use avionics_base::cause::FaultKind;
use avionics_base::navdata::AltitudeLimit;
use avionics_base::readings::{Dme, Heard};
use avionics_plan::CrewAltitude;

use super::*;
use crate::deck::Hand;
use crate::voices::Saying;

/// Starting a new flight while a NAV radio is selected does not report an automatic localizer handover.
///
/// [2: PFD-123]
#[test]
fn new_flight_with_a_radio_selected_does_not_report_a_handover() {
    let mut aboard = Aboard::new();
    aboard.works(&[Act::Softkey(6)]);
    aboard.goes_on(STEP);
    aboard.crew.flight.deck.new_flight();
    aboard.goes_on(STEP);
    assert!(!aboard.reads().plan.unwrap().has_changed_to_localizer);
}

/// Choosing a source manually clears any prior automatic localizer handover flag.
///
/// [2: PFD-123]
#[test]
fn manual_source_change_clears_handover_flag() {
    let mut aboard = Aboard::new();
    aboard.works(&[Act::Softkey(6)]);
    aboard.goes_on(STEP);
    aboard.crew.flight.deck.coupled.has_gone_over = true;
    assert!(aboard.reads().plan.unwrap().has_changed_to_localizer);
    aboard.works(&[Act::Softkey(6)]);
    aboard.goes_on(STEP);
    assert!(!aboard.reads().plan.unwrap().has_changed_to_localizer);
}

/// Pressing AP on the bezel and DISCONNECT on the yoke in the same step leaves the autopilot disengaged.
///
/// [2: AFC-248]
#[test]
fn disconnect_on_the_yoke_wins_over_same_step_autopilot_key() {
    let mut aboard = Aboard::new();
    aboard.presses(AutopilotKey::Heading);
    aboard.was_held = Some(DISCONNECT);
    let hand = Hand {
        on: Display::Flight,
        act: Act::Autopilot(AutopilotKey::Autopilot),
    };
    aboard.hands(&[hand]).unwrap();
    assert!(!aboard.autopilot().is_engaged);
}

/// A hardware fault on the DME ignores its reported distance.
///
/// [2: AFC-399]
#[test]
fn a_faulted_dme_is_not_trusted_for_distance() {
    let mut aboard = Aboard::new();
    aboard.crew.flight.says.nav = [Some([113_400, 108_000]); 2];
    let khz = |v| Reading::measured(v, Range::new(0.0, 200_000.0).unwrap());
    let signal = NavSignal {
        khz: khz(113_400.0),
        heard: Reading::told(Heard::Vor),
        radial: Reading::measured(175.0, Range::new(0.0, 360.0).unwrap()),
        ..NavSignal::default()
    };
    aboard.signals = [Some(signal); 2];
    aboard.works(&[Act::Softkey(6)]);
    aboard.goes_on(STEP);
    let now = aboard.crew.flight.now;
    let dme = Message::measured(
        now,
        UnitKind::Dme,
        1,
        Dme {
            khz: khz(113_400.0),
            is_on: Reading::told(true),
            is_heard: Reading::told(true),
            distance: Reading::measured(25.0, Range::new(0.0, 300.0).unwrap()),
            ..Dme::default()
        },
    );
    assert_eq!(
        aboard.reads_with(&[dme]).course.unwrap().station_nm,
        Some(25.0)
    );
    let fault = Message::measured(
        now,
        UnitKind::Dme,
        1,
        Report {
            fault: Reading::told(FaultKind::Hardware),
        },
    );
    aboard.faults = std::vec![fault];
    assert_eq!(aboard.reads_with(&[dme]).course.unwrap().station_nm, None);
}

/// A backward clock jump does not silence the repeating low-airspeed voice alert.
///
/// [2: AFC-227]
#[test]
fn clock_set_does_not_silence_repeating_airspeed_alert() {
    let mut aboard = Aboard::new();
    for key in [
        AutopilotKey::Heading,
        AutopilotKey::Altitude,
        AutopilotKey::Autopilot,
    ] {
        aboard.presses(key);
    }
    aboard.airspeed_kt = 57.0;
    aboard.goes_on(Duration::from_secs(2));
    let event = aboard.crew.flight.events.happen(
        Time::START,
        avionics_base::step::Of::Deck,
        avionics_base::step::Happening::ClockSet,
    );
    aboard.crew.flight.deck.hear(&event).unwrap();
    aboard.crew.flight.now = Time::START;
    let mut heard = 0_u32;
    for _ in 0..400 {
        aboard.goes_on(STEP);
        if aboard.crew.flight.deck.sounds().says == Some(Saying::Airspeed) {
            heard = heard.wrapping_add(1);
        }
    }
    assert!(
        heard > 0,
        "expected repeating Airspeed alert after ClockSet"
    );
}

/// In active `VPTH` descent, pressing display backup reverts vertical mode to `PIT` while keeping descent armed.
///
/// [2: AFC-317]
#[test]
fn vpth_reversion_keeps_descent_armed() {
    let mut aboard = Aboard::new();
    let plan = &mut aboard.crew.flight.deck.counted.plan;
    let leg = plan.navigation().plan().legs()[1].id();
    let altitude = CrewAltitude::Own(AltitudeLimit::At(3_000.0));
    let here = Here {
        at: aboard.crew.flight.at,
    };
    plan.command_at(&PlanCommand::SetAltitude { leg, altitude }, here);
    let at = |aboard: &mut Aboard, to_go_nm: f64| {
        let flight = &mut aboard.crew.flight;
        flight.at = Some(LatLon::new(1.0, 0.0).moved(180.0, to_go_nm));
        flight.says.altitude_ft = Some((3_000.0 + to_go_nm * 265.3).min(5_000.0));
        aboard.works(&[]);
    };
    aboard.crew.flight.says.altitude_ft = Some(5_000.0);
    aboard.works(&[Act::SelectAltitude(2_000)]);
    at(&mut aboard, 8.0);
    aboard.goes_on(Duration::from_secs(2));
    aboard.presses(AutopilotKey::VerticalNavigation);
    for step in 0..4_000 {
        at(&mut aboard, 8.0 - f64::from(step) / 1_500.0);
        if aboard.autopilot().director.unwrap().vertical == Vertical::Descent {
            break;
        }
    }
    let before = aboard.autopilot().director.unwrap();
    assert_eq!(before.vertical, Vertical::Descent);
    assert!(!before.vertical_armed.descent);
    aboard.works(&[Act::DisplayBackup]);
    aboard.goes_on(STEP);
    let after = aboard.autopilot().director.unwrap();
    assert_eq!(after.vertical, Vertical::Pitch);
    assert!(after.vertical_armed.descent);
}
