// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Comparator flags, battery icon, misc fields, reversion source badges, System/Battery menus,
//! and power-loss notices (`SYS-394`–`SYS-403`).

use sim_glass::{Canvas, FaceId, LayerId, Rect, Rgba8, Text, pt};
use sim1000_avionics::flight_display::standby::StandbyShown;
use sim1000_avionics::flight_display::standby::battery::{
    BatterySign, BatteryTone, PowerLostNotice,
};
use sim1000_avionics::flight_display::standby::comparators::{ComparatorKind, FlagState};
use sim1000_avionics::flight_display::standby::controls::{SYSTEM_MENU_ITEMS, StandbyMenu};
use sim1000_avionics::flight_display::standby::settings::TempKind;

use super::CENTRE;
use crate::colours::{AMBER, BLACK, CYAN, GAUGE_GREEN, GAUGE_RED, WHITE};

const FLAG_TXT: Text = Text::new(FaceId::Regular, 12.0, BLACK);
const SMALL_TXT: Text = Text::new(FaceId::Regular, 12.0, WHITE);
const PANEL_BG: Rgba8 = Rgba8::rgb(28, 32, 36);
const PANEL_EDGE: Rgba8 = Rgba8::rgb(130, 140, 150);

pub(super) fn draw_flags_and_badges(canvas: &mut Canvas<'_>, shown: &StandbyShown) {
    canvas.layer(LayerId::Annunciation);
    // Comparator flags at their manual positions (SYS-397, SYS-398).
    draw_flag(
        canvas,
        Rect::new(62.0, 198.0, 38.0, 18.0),
        ComparatorKind::Airspeed,
        shown.comparators.airspeed,
    );
    draw_flag(
        canvas,
        Rect::new(374.0, 198.0, 38.0, 18.0),
        ComparatorKind::Altitude,
        shown.comparators.altitude,
    );
    draw_flag(
        canvas,
        Rect::new(CENTRE.x - 42.0, CENTRE.y + 24.0, 84.0, 18.0),
        ComparatorKind::Attitude,
        shown.comparators.attitude,
    );
    // Upper-left battery icon (SYS-402).
    draw_battery_icon(canvas, shown.battery_sign);
    // Reversionary source names at top (SYS-395).
    if let Some(label) = shown.ahrs.reversion_label() {
        canvas.fill(Rect::new(160.0, 36.0, 62.0, 18.0), AMBER);
        canvas.text(pt(191.0, 45.0), FLAG_TXT, label);
    }
    if let Some(label) = shown.adc.reversion_label() {
        canvas.fill(Rect::new(258.0, 36.0, 62.0, 18.0), AMBER);
        canvas.text(pt(289.0, 45.0), FLAG_TXT, label);
    }
    draw_misc_fields(canvas, shown);
}

fn draw_flag(canvas: &mut Canvas<'_>, rect: Rect, kind: ComparatorKind, state: FlagState) {
    let fill = match state {
        FlagState::Hidden => return,
        FlagState::Miscompare => AMBER,
        FlagState::NoCompare => WHITE,
    };
    canvas.fill(rect, fill);
    canvas.text(
        pt(rect.x + rect.w / 2.0, rect.y + rect.h / 2.0),
        FLAG_TXT,
        kind.label(),
    );
}

fn draw_battery_icon(canvas: &mut Canvas<'_>, sign: BatterySign) {
    let tone_colour = |tone| match tone {
        BatteryTone::Green => GAUGE_GREEN,
        BatteryTone::Yellow => AMBER,
        BatteryTone::Red => GAUGE_RED,
    };
    let box_r = Rect::new(112.0, 88.0, 30.0, 16.0);
    let cap = Rect::new(142.0, 92.0, 3.0, 8.0);
    match sign {
        BatterySign::Hidden => {}
        BatterySign::OnBattery(tone) => {
            canvas.fill(box_r, tone_colour(tone));
            canvas.frame(box_r, 1.2, WHITE);
            canvas.fill(cap, WHITE);
        }
        BatterySign::Charging(tone) => {
            canvas.fill(box_r, tone_colour(tone));
            canvas.frame(box_r, 1.2, WHITE);
            canvas.fill(cap, WHITE);
            canvas.text(pt(127.0, 96.0), FLAG_TXT, "C");
        }
        BatterySign::Fault => {
            canvas.fill(box_r, WHITE);
            canvas.frame(box_r, 1.2, AMBER);
            canvas.fill(cap, AMBER);
            canvas.line(pt(114.0, 90.0), pt(140.0, 102.0), 2.0, AMBER);
            canvas.line(pt(140.0, 90.0), pt(114.0, 102.0), 2.0, AMBER);
        }
    }
}

fn draw_misc_fields(canvas: &mut Canvas<'_>, shown: &StandbyShown) {
    let mut y = 398.0_f32;
    if shown.misc.tas
        && let Some(tas) = shown.tas_kt
    {
        canvas.text(pt(64.0, y), SMALL_TXT.left(), &format!("TAS {tas:.0}"));
        y += 14.0;
    }
    if shown.misc.gs
        && let Some(gs) = shown.gs_kt
    {
        canvas.text(pt(64.0, y), SMALL_TXT.left(), &format!("GS {gs:.0}"));
    }
    if let Some(kind) = shown.misc.temperature {
        let (label, temp) = match kind {
            TempKind::Oat => ("OAT", shown.temps_c.0),
            TempKind::Isa => ("ISA", shown.temps_c.1),
            TempKind::Tat => ("TAT", shown.temps_c.2),
        };
        if let Some(t) = temp {
            canvas.text(
                pt(376.0, 398.0),
                SMALL_TXT.left(),
                &format!("{label} {t:.0}C"),
            );
        }
    }
}

pub(super) fn draw_menu(canvas: &mut Canvas<'_>, shown: &StandbyShown) {
    match shown.menu {
        StandbyMenu::System => draw_system_menu(canvas),
        StandbyMenu::Battery => draw_battery_page(canvas, shown),
        StandbyMenu::Backlight => draw_backlight_overlay(canvas, shown),
        _ => {}
    }
}

fn draw_system_menu(canvas: &mut Canvas<'_>) {
    let box_r = Rect::new(138.0, 92.0, 204.0, 276.0);
    canvas.rounded(box_r, 10.0, Some(PANEL_BG), Some((1.4, PANEL_EDGE)));
    canvas.text(
        pt(240.0, 114.0),
        Text::new(FaceId::Regular, 15.0, WHITE),
        "System",
    );
    for (idx, item) in SYSTEM_MENU_ITEMS.iter().enumerate() {
        let y = 140.0 + idx as f32 * 52.0;
        let btn = Rect::new(156.0, y, 168.0, 42.0);
        canvas.rounded(
            btn,
            6.0,
            Some(Rgba8::rgb(46, 52, 58)),
            Some((1.0, PANEL_EDGE)),
        );
        canvas.text(pt(240.0, y + 21.0), SMALL_TXT, item);
    }
}

fn draw_battery_page(canvas: &mut Canvas<'_>, shown: &StandbyShown) {
    let b = shown.battery;
    let box_r = Rect::new(118.0, 92.0, 244.0, 286.0);
    canvas.rounded(box_r, 10.0, Some(PANEL_BG), Some((1.4, PANEL_EDGE)));
    canvas.text(
        pt(240.0, 116.0),
        Text::new(FaceId::Regular, 15.0, WHITE),
        "Battery",
    );
    let rows = [
        "Remaining Charge".to_owned(),
        format!("{:.1} %", b.charge_pct),
        "Time To Full".to_owned(),
        if b.is_full {
            "Fully Charged".to_owned()
        } else {
            format!("{} Minutes", b.minutes_to_full.unwrap_or(0))
        },
        "Minimum Backup Time".to_owned(),
        format!("{} Minutes", b.min_backup_min),
        format!("{:.1}C, {:.3}V, {:.2}A", b.temp_c, b.volts, b.amps),
    ];
    for (idx, line) in rows.iter().enumerate() {
        let y = 152.0 + idx as f32 * 30.0;
        canvas.text(pt(240.0, y), SMALL_TXT, line);
    }
}

fn draw_backlight_overlay(canvas: &mut Canvas<'_>, shown: &StandbyShown) {
    let box_r = Rect::new(138.0, 170.0, 204.0, 130.0);
    canvas.rounded(box_r, 10.0, Some(PANEL_BG), Some((1.4, CYAN)));
    canvas.text(pt(240.0, 198.0), SMALL_TXT, "Backlight Offset");
    let txt = format!("{:+}%", shown.backlight.draft_offset_pct);
    canvas.text(
        pt(240.0, 236.0),
        Text::new(FaceId::Regular, 20.0, CYAN),
        &txt,
    );
    canvas.text(pt(240.0, 276.0), SMALL_TXT, "Back to Save");
}

pub(super) fn draw_power_lost(canvas: &mut Canvas<'_>, shown: &StandbyShown) {
    let Some(notice) = shown.power_lost else {
        return;
    };
    let box_r = Rect::new(108.0, 286.0, 264.0, 56.0);
    canvas.rounded(box_r, 8.0, Some(PANEL_BG), Some((1.6, AMBER)));
    let line = match notice {
        PowerLostNotice::GroundCountdown { seconds_left } => {
            format!("External power lost. Shutting down in {seconds_left}")
        }
        PowerLostNotice::InFlight => "External power lost.".to_owned(),
    };
    canvas.text(pt(240.0, 310.0), SMALL_TXT, &line);
    if matches!(notice, PowerLostNotice::GroundCountdown { .. }) {
        canvas.text(
            pt(180.0, 330.0),
            Text::new(FaceId::Regular, 12.0, CYAN),
            "Stay On",
        );
        canvas.text(
            pt(300.0, 330.0),
            Text::new(FaceId::Regular, 12.0, AMBER),
            "Pwr Off",
        );
    }
}
