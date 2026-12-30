// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Tests for the standalone standby instrument (`SYS-379`–`SYS-404`).

use core::time::Duration;

use avionics_base::readings::{Attitude, Degrees, Gravities, Range, Reading};

use super::battery::{BATTERY_ON_MAX, BATTERY_ON_MIN, BatterySign, BatteryStatus, BatteryTone};
use super::battery::{GROUND_SHUTDOWN, PowerLostNotice, PowerState};
use super::comparators::{AdcSource, AhrsSource, ComparatorKind, FlagState};
use super::controls::{SYSTEM_MENU_ITEMS, StandbyAct, StandbyMenu};
use super::settings::{BaroUnit, TempKind, WindFormat, standard_rate_bank_deg};
use super::{StandbyInput, StandbyUnit};

fn attitude(pitch_deg: f64, bank_deg: f64) -> Attitude {
    let pitch = Range::<Degrees>::new(-90.0, 90.0).unwrap();
    let bank = Range::<Degrees>::new(-180.0, 180.0).unwrap();
    let slip = Range::<Gravities>::new(-2.0, 2.0).unwrap();
    Attitude {
        pitch: Reading::measured(pitch_deg, pitch),
        bank: Reading::measured(bank_deg, bank),
        side_force: Reading::measured(0.0, slip),
        ..Attitude::default()
    }
}

fn nominal() -> StandbyInput {
    StandbyInput {
        dt: Duration::from_secs(1),
        attitude: attitude(2.5, 0.0),
        ref_attitude: Some((2.5, 0.0)),
        ias_kt: Some(120.0),
        ref_ias_kt: Some(120.0),
        tas_kt: Some(125.0),
        gs_kt: Some(118.0),
        trend_kt: Some(10.0),
        altitude_ft: Some(3_200.0),
        ref_altitude_ft: Some(3_200.0),
        heading_deg: Some(360.0),
        gps_track_deg: Some(5.0),
        oat_c: Some(10.0),
        isa_dev_c: Some(1.0),
        tat_c: Some(12.0),
        wind: Some((270.0, 12.0)),
        has_external_power: true,
        is_on_ground: false,
        battery: BatteryStatus::default(),
        photocell_pct: 80,
        dimmer_pct: 60,
        ..StandbyInput::default()
    }
}

/// [2: SYS-379]
#[test]
fn backlight_uses_photocell_dimmer_and_saves_offset_on_back() {
    let mut unit = StandbyUnit::new();
    unit.step(nominal());
    assert_eq!(unit.shown().backlight.effective_pct(), 60);
    unit.act(StandbyAct::OpenMenu(StandbyMenu::Backlight));
    unit.act(StandbyAct::BacklightStep(-20));
    unit.act(StandbyAct::InnerKnob(5));
    // Unsaved until Back is pressed, while effective_pct previews the draft live.
    assert_eq!(unit.shown().backlight.saved_offset_pct, 0);
    assert_eq!(unit.shown().backlight.draft_offset_pct, -15);
    assert_eq!(unit.shown().backlight.effective_pct(), 45);
    unit.act(StandbyAct::Back);
    assert_eq!(unit.shown().backlight.saved_offset_pct, -15);
    assert_eq!(unit.shown().backlight.effective_pct(), 45);
}

/// [2: SYS-382]
#[test]
fn standard_rate_turn_bank_scales_with_true_airspeed() {
    let slow = standard_rate_bank_deg(60.0).unwrap();
    let fast = standard_rate_bank_deg(120.0).unwrap();
    assert!(slow < fast && fast < 25.0, "{slow} {fast}");
    assert!((fast - 18.0).abs() < 1.5, "{fast}");
    assert_eq!(standard_rate_bank_deg(0.0), None);
}

/// [2: SYS-386] [2: SYS-387]
#[test]
fn speed_bugs_toggle_edit_restore_and_reset_on_restart() {
    let mut unit = StandbyUnit::new();
    unit.act(StandbyAct::SpeedsAllOff);
    assert!(unit.shown().bugs.items.iter().all(|b| !b.is_on));
    unit.act(StandbyAct::SpeedToggle(0));
    assert!(unit.shown().bugs.items[0].is_on);
    unit.act(StandbyAct::SpeedsAllOn);
    assert!(unit.shown().bugs.items.iter().all(|b| b.is_on));
    unit.act(StandbyAct::SpeedSet {
        index: 1,
        knots: 60,
    });
    assert_eq!(unit.shown().bugs.items[1].knots, 60);
    unit.act(StandbyAct::SpeedsRestoreDefaults);
    assert_eq!(unit.shown().bugs.items[1].knots, 55);
    unit.act(StandbyAct::SpeedSet {
        index: 2,
        knots: 70,
    });
    unit.restart();
    assert_eq!(unit.shown().bugs.items[2].knots, 62);
}

/// [2: SYS-389] [2: SYS-390] [2: SYS-391] [2: SYS-392] [2: SYS-393] [2: SYS-394]
#[test]
fn independent_bugs_baro_units_and_misc_fields_work() {
    let mut unit = StandbyUnit::new();
    let mut input = nominal();
    input.heading_deg = None;
    unit.step(input);
    // Selected altitude changes by 100 ft and syncs on hold.
    unit.act(StandbyAct::SelectAltitude);
    unit.act(StandbyAct::InnerKnob(3));
    assert_eq!(unit.shown().selected_altitude_ft, 3_300);
    unit.act(StandbyAct::SyncAltitude);
    assert_eq!(unit.shown().selected_altitude_ft, 3_200);
    // Selected heading changes by 1 deg and syncs using GPS track fallback when heading is absent.
    unit.act(StandbyAct::SelectHeading);
    unit.act(StandbyAct::InnerKnob(10));
    assert_eq!(unit.shown().selected_heading_deg, 10);
    unit.act(StandbyAct::SyncHeading);
    assert_eq!(unit.shown().selected_heading_deg, 5);
    // Baro units cycle inHg -> hPa -> mb -> inHg.
    assert_eq!(unit.shown().baro_unit, BaroUnit::InHg);
    unit.act(StandbyAct::CycleBaroUnit);
    assert_eq!(unit.shown().baro_unit, BaroUnit::Hpa);
    unit.act(StandbyAct::CycleBaroUnit);
    assert_eq!(unit.shown().baro_unit, BaroUnit::Mb);
    unit.act(StandbyAct::CycleBaroUnit);
    assert_eq!(unit.shown().baro_unit, BaroUnit::InHg);
    // Misc fields toggle independently.
    unit.act(StandbyAct::ToggleTas);
    unit.act(StandbyAct::ToggleGs);
    unit.act(StandbyAct::SetTempField(Some(TempKind::Oat)));
    unit.act(StandbyAct::SetWindField(Some(WindFormat::DirectionSpeed)));
    let misc = unit.shown().misc;
    assert!(misc.tas && misc.gs);
    assert_eq!(misc.temperature, Some(TempKind::Oat));
    assert_eq!(misc.wind, Some(WindFormat::DirectionSpeed));
}

/// [2: SYS-395] [2: SYS-396] [2: SYS-397] [2: SYS-398]
#[test]
fn sources_never_auto_switch_and_comparators_flag_miscompare_and_nocompare() {
    let mut unit = StandbyUnit::new();
    let mut input = nominal();
    input.ref_ias_kt = Some(140.0);
    input.ref_altitude_ft = Some(3_500.0);
    input.ref_attitude = Some((12.0, 0.0));
    unit.step(input);
    assert_eq!(unit.shown().ahrs, AhrsSource::Standby);
    assert_eq!(unit.shown().adc, AdcSource::Standby);
    assert_eq!(unit.shown().comparators.airspeed, FlagState::Miscompare);
    assert_eq!(unit.shown().comparators.altitude, FlagState::Miscompare);
    assert_eq!(unit.shown().comparators.attitude, FlagState::Miscompare);
    // Manual switch only.
    unit.act(StandbyAct::SelectAhrs(AhrsSource::Ahrs1));
    unit.act(StandbyAct::SelectAdc(AdcSource::Adc2));
    assert_eq!(unit.shown().ahrs.reversion_label(), Some("AHRS1"));
    assert_eq!(unit.shown().adc.reversion_label(), Some("ADC2"));
    // No-compare white flag clears once its system message is acknowledged.
    input.ref_ias_kt = None;
    unit.step(input);
    assert_eq!(unit.shown().comparators.airspeed, FlagState::NoCompare);
    unit.act(StandbyAct::AcknowledgeComparator(ComparatorKind::Airspeed));
    assert_eq!(unit.shown().comparators.airspeed, FlagState::Hidden);
    // Bank comparison wraps across +-180 deg, and NaN reports NoCompare instead of Hidden.
    input.attitude = attitude(0.0, 179.0);
    input.ref_attitude = Some((0.0, -179.0));
    input.ref_ias_kt = Some(f64::NAN);
    unit.step(input);
    assert_eq!(unit.shown().comparators.attitude, FlagState::Hidden);
    assert_eq!(unit.shown().comparators.airspeed, FlagState::Hidden);
    input.ref_altitude_ft = Some(f64::NAN);
    unit.step(input);
    assert_eq!(unit.shown().comparators.altitude, FlagState::NoCompare);
}

/// [2: SYS-399] [2: SYS-400] [2: SYS-401] [2: SYS-402] [2: SYS-403] [2: SYS-404]
#[test]
fn backup_battery_power_loss_countdown_signs_and_restart_rules() {
    assert_eq!(
        SYSTEM_MENU_ITEMS,
        ["Power Off", "Units", "Info", "External LRUs"]
    );
    let mut bat = BatteryStatus::default();
    assert_eq!(bat.sign(true), BatterySign::Hidden);
    assert_eq!(bat.sign(false), BatterySign::OnBattery(BatteryTone::Green));
    bat.min_backup_min = 45;
    assert_eq!(bat.sign(false), BatterySign::OnBattery(BatteryTone::Yellow));
    bat.min_backup_min = 10;
    assert_eq!(bat.sign(false), BatterySign::OnBattery(BatteryTone::Red));
    bat.is_full = false;
    bat.amps = 0.5;
    assert_eq!(bat.sign(true), BatterySign::Charging(BatteryTone::Red));
    bat.has_fault = true;
    assert_eq!(bat.sign(true), BatterySign::Fault);

    // Power lost in flight continues running on battery; StayOn is ignored on external power.
    let mut unit = StandbyUnit::new();
    let mut input = nominal();
    unit.step(input);
    unit.act(StandbyAct::StayOn);
    assert_eq!(unit.shown().power, PowerState::On);
    input.has_external_power = false;
    input.is_on_ground = false;
    unit.step(input);
    assert_eq!(unit.shown().power, PowerState::OnBattery { stay_on: true });
    assert_eq!(unit.shown().power_lost, Some(PowerLostNotice::InFlight));

    // Power lost on ground counts down and shuts down unless Stay On is selected.
    let mut ground = StandbyUnit::new();
    input.is_on_ground = true;
    ground.step(input);
    assert_eq!(
        ground.shown().power_lost,
        Some(PowerLostNotice::GroundCountdown {
            seconds_left: GROUND_SHUTDOWN.as_secs() as u32
        })
    );
    ground.act(StandbyAct::StayOn);
    input.dt = Duration::from_secs(60);
    ground.step(input);
    assert_eq!(
        ground.shown().power,
        PowerState::OnBattery { stay_on: true }
    );

    // Manual Power Off -> on battery alone needs 5..=9 s knob hold.
    ground.act(StandbyAct::PowerOff);
    assert_eq!(ground.shown().power, PowerState::Off);
    ground.act(StandbyAct::TouchKnobWhileOff {
        held: BATTERY_ON_MIN.saturating_sub(Duration::from_secs(1)),
    });
    assert_eq!(ground.shown().power, PowerState::Off);
    ground.act(StandbyAct::TouchKnobWhileOff {
        held: BATTERY_ON_MAX + Duration::from_secs(1),
    });
    assert_eq!(ground.shown().power, PowerState::Off);
    ground.act(StandbyAct::TouchKnobWhileOff {
        held: Duration::from_secs(6),
    });
    assert_eq!(ground.shown().power, PowerState::On);
}
