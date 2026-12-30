// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Airspeed and altitude tapes for the circular standby instrument (`SYS-383`–`SYS-391`).

use avionics_base::readings::PressureUnit;
use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::airspeed_ranges::OF_172S;
use sim1000_avionics::flight_display::standby::StandbyShown;
use sim1000_avionics::flight_display::standby::settings::{BaroUnit, SpeedBugs};

use super::CENTRE;
use crate::colours::{
    BLACK, CYAN, LOST, MAGENTA, POINTER, RANGE_AMBER, RANGE_GREEN, RANGE_RED, STRIP, WHITE,
};

const IAS_WIN: Rect = Rect::new(50.0, 140.0, 78.0, 200.0);
const ALT_WIN: Rect = Rect::new(348.0, 140.0, 82.0, 200.0);
const IAS_PX_PER_KT: f32 = 2.6;
const ALT_PX_PER_FT: f32 = 0.25;
const TICK_TXT: Text = Text::new(FaceId::Regular, 13.0, WHITE);
const PTR_TXT: Text = Text::new(FaceId::Regular, 19.0, WHITE);
const BOX_TXT: Text = Text::new(FaceId::Regular, 13.0, CYAN);

pub(super) fn draw_airspeed(canvas: &mut Canvas<'_>, shown: &StandbyShown) {
    canvas.layer(LayerId::Tapes);
    canvas.fill(IAS_WIN, STRIP);
    let Some(ias) = shown.ias_kt.map(|v| v as f32) else {
        LOST.field(canvas, IAS_WIN);
        LOST.cross(canvas, IAS_WIN);
        return;
    };
    let cy = CENTRE.y;
    let strip_x = IAS_WIN.x + IAS_WIN.w - 14.0;
    canvas.clipped(IAS_WIN, |canvas| {
        draw_ias_bands(canvas, ias, cy, strip_x);
        draw_ias_ticks(canvas, ias, cy, strip_x);
        draw_ias_trend(canvas, shown.trend_kt.map(|v| v as f32), cy, strip_x);
        draw_ias_bugs(canvas, &shown.bugs, ias, cy, strip_x);
    });
    // Pointer turns red at or above never-exceed speed (SYS-383).
    let fill = if ias >= OF_172S.never_exceed {
        RANGE_RED
    } else {
        POINTER
    };
    let ptr = [
        pt(IAS_WIN.x + 2.0, cy - 16.0),
        pt(strip_x - 8.0, cy - 16.0),
        pt(strip_x, cy),
        pt(strip_x - 8.0, cy + 16.0),
        pt(IAS_WIN.x + 2.0, cy + 16.0),
    ];
    canvas.edged_polygon(&ptr, fill, 1.2, WHITE);
    let readout = format!("{ias:.0}");
    canvas.text(pt(strip_x - 12.0, cy), PTR_TXT.right(), &readout);
}

fn draw_ias_bands(canvas: &mut Canvas<'_>, ias: f32, cy: f32, strip_x: f32) {
    let band = |canvas: &mut Canvas<'_>, lo: f32, hi: f32, x: f32, w: f32, colour| {
        let y_hi = cy - (hi - ias) * IAS_PX_PER_KT;
        let y_lo = cy - (lo - ias) * IAS_PX_PER_KT;
        canvas.fill(Rect::new(x, y_hi, w, y_lo - y_hi), colour);
    };
    band(canvas, 20.0, OF_172S.low_to, strip_x, 6.0, RANGE_RED);
    band(
        canvas,
        OF_172S.normal_from,
        OF_172S.caution_from,
        strip_x,
        6.0,
        RANGE_GREEN,
    );
    band(
        canvas,
        OF_172S.caution_from,
        OF_172S.never_exceed,
        strip_x,
        6.0,
        RANGE_AMBER,
    );
    band(
        canvas,
        OF_172S.low_to,
        OF_172S.flaps_to,
        strip_x - 3.0,
        3.0,
        WHITE,
    );
    // Red/white barber pole above Vne.
    let mut k = OF_172S.never_exceed;
    let mut stripe = 0_u32;
    while k < 260.0 {
        let colour = if stripe.is_multiple_of(2) {
            RANGE_RED
        } else {
            WHITE
        };
        band(canvas, k, k + 6.0, strip_x, 6.0, colour);
        k += 6.0;
        stripe = stripe.wrapping_add(1);
    }
}

fn draw_ias_ticks(canvas: &mut Canvas<'_>, ias: f32, cy: f32, strip_x: f32) {
    let mut kt = 20_i32;
    while kt <= 240 {
        let y = cy - (kt as f32 - ias) * IAS_PX_PER_KT;
        if (IAS_WIN.y - 10.0..=IAS_WIN.y + IAS_WIN.h + 10.0).contains(&y) {
            let len = if kt % 10 == 0 { 10.0 } else { 5.0 };
            canvas.line(pt(strip_x - len, y), pt(strip_x, y), 1.4, WHITE);
            if kt % 20 == 0 {
                let label = format!("{kt}");
                canvas.text(pt(strip_x - 14.0, y), TICK_TXT.right(), &label);
            }
        }
        kt = kt.saturating_add(5);
    }
}

fn draw_ias_trend(canvas: &mut Canvas<'_>, trend: Option<f32>, cy: f32, strip_x: f32) {
    let Some(delta) = trend.filter(|v| v.abs() >= 1.0) else {
        return;
    };
    let y_end = cy - delta * IAS_PX_PER_KT;
    canvas.line(
        pt(strip_x + 7.5, cy),
        pt(strip_x + 7.5, y_end),
        3.0,
        MAGENTA,
    );
}

fn draw_ias_bugs(canvas: &mut Canvas<'_>, bugs: &SpeedBugs, ias: f32, cy: f32, strip_x: f32) {
    for (idx, item) in bugs.items.iter().enumerate() {
        if !item.is_on {
            continue;
        }
        let y = cy - (f32::from(item.knots) - ias) * IAS_PX_PER_KT;
        if (IAS_WIN.y..=IAS_WIN.y + IAS_WIN.h).contains(&y) {
            canvas.fill(Rect::new(strip_x + 1.0, y - 6.0, 10.0, 12.0), CYAN);
            canvas.text(
                pt(strip_x + 6.0, y),
                Text::new(FaceId::Regular, 9.5, BLACK),
                SpeedBugs::letter(idx),
            );
        }
    }
}

pub(super) fn draw_altitude(canvas: &mut Canvas<'_>, shown: &StandbyShown) {
    canvas.layer(LayerId::Tapes);
    canvas.fill(ALT_WIN, STRIP);
    // Selected altitude box above the tape (SYS-389).
    let sel_box = Rect::new(ALT_WIN.x, ALT_WIN.y - 24.0, ALT_WIN.w, 22.0);
    canvas.fill(sel_box, BLACK);
    canvas.frame(sel_box, 1.2, CYAN);
    let sel_label = format!("{}", shown.selected_altitude_ft);
    canvas.text(
        pt(sel_box.x + sel_box.w - 6.0, sel_box.y + 11.0),
        BOX_TXT.right(),
        &sel_label,
    );
    // Barometric unit readout below the tape (SYS-391).
    let baro_box = Rect::new(ALT_WIN.x, ALT_WIN.y + ALT_WIN.h + 2.0, ALT_WIN.w, 22.0);
    canvas.fill(baro_box, BLACK);
    canvas.frame(baro_box, 1.0, WHITE);
    let baro_text = format_baro(shown);
    canvas.text(
        pt(baro_box.x + baro_box.w - 5.0, baro_box.y + 11.0),
        Text::new(FaceId::Regular, 11.5, CYAN).right(),
        &baro_text,
    );
    let Some(alt) = shown.altitude_ft.map(|v| v as f32) else {
        LOST.field(canvas, ALT_WIN);
        LOST.cross(canvas, ALT_WIN);
        return;
    };
    let cy = CENTRE.y;
    let tick_x = ALT_WIN.x + 8.0;
    canvas.clipped(ALT_WIN, |canvas| {
        draw_alt_ticks(canvas, alt, cy, tick_x);
        // Selected altitude bug clamped to tape ends (SYS-389).
        let raw_y = cy - (shown.selected_altitude_ft as f32 - alt) * ALT_PX_PER_FT;
        let bug_y = raw_y.clamp(ALT_WIN.y + 8.0, ALT_WIN.y + ALT_WIN.h - 8.0);
        canvas.fill(Rect::new(ALT_WIN.x, bug_y - 6.0, 8.0, 12.0), CYAN);
    });
    let ptr = [
        pt(tick_x, cy),
        pt(tick_x + 8.0, cy - 16.0),
        pt(ALT_WIN.x + ALT_WIN.w - 2.0, cy - 16.0),
        pt(ALT_WIN.x + ALT_WIN.w - 2.0, cy + 16.0),
        pt(tick_x + 8.0, cy + 16.0),
    ];
    canvas.edged_polygon(&ptr, POINTER, 1.2, WHITE);
    let readout = format!("{alt:.0}");
    canvas.text(
        pt(ALT_WIN.x + ALT_WIN.w - 6.0, cy),
        Text::new(FaceId::Regular, 17.0, WHITE).right(),
        &readout,
    );
}

fn draw_alt_ticks(canvas: &mut Canvas<'_>, alt: f32, cy: f32, tick_x: f32) {
    let base = ((alt / 50.0).floor() as i32).saturating_mul(50);
    let mut ft = base.saturating_sub(500);
    let end = base.saturating_add(500);
    while ft <= end {
        let y = cy - (ft as f32 - alt) * ALT_PX_PER_FT;
        if (ALT_WIN.y - 10.0..=ALT_WIN.y + ALT_WIN.h + 10.0).contains(&y) {
            let len = if ft % 100 == 0 { 10.0 } else { 5.0 };
            canvas.line(pt(tick_x, y), pt(tick_x + len, y), 1.4, WHITE);
            if ft % 200 == 0 {
                let label = format!("{ft}");
                canvas.text(pt(tick_x + 14.0, y), TICK_TXT.left(), &label);
            }
        }
        ft = ft.saturating_add(50);
    }
}

fn format_baro(shown: &StandbyShown) -> String {
    use avionics_base::readings::AltimeterSetting;
    match shown.baro_unit {
        BaroUnit::InHg => match shown.baro.in_unit(PressureUnit::Inches) {
            AltimeterSetting::InchesOfMercury { hundredths } => {
                format!("{}.{:02}IN", hundredths / 100, hundredths % 100)
            }
            AltimeterSetting::Standard => "STD".to_owned(),
            AltimeterSetting::Hectopascals { whole } => format!("{whole}IN"),
        },
        BaroUnit::Hpa => match shown.baro.in_unit(PressureUnit::Hectopascals) {
            AltimeterSetting::Hectopascals { whole } => format!("{whole}hPa"),
            AltimeterSetting::Standard => "STD".to_owned(),
            AltimeterSetting::InchesOfMercury { hundredths } => format!("{hundredths}"),
        },
        BaroUnit::Mb => match shown.baro.in_unit(PressureUnit::Hectopascals) {
            AltimeterSetting::Hectopascals { whole } => format!("{whole}mb"),
            AltimeterSetting::Standard => "STD".to_owned(),
            AltimeterSetting::InchesOfMercury { hundredths } => format!("{hundredths}"),
        },
    }
}
