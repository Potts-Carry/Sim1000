// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Bottom heading arc, GPS track fallback, and independent selected heading box
//! (`SYS-392`, `SYS-393`).

use sim_glass::{Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::flight_display::standby::StandbyShown;

use super::CENTRE;
use crate::colours::{BLACK, CYAN, MAGENTA, STRIP, WHITE};

const HDG_WIN: Rect = Rect::new(130.0, 354.0, 220.0, 72.0);
const PX_PER_DEG: f32 = 2.6;
const CARD_TXT: Text = Text::new(FaceId::Regular, 13.0, WHITE);

pub(super) fn draw(canvas: &mut Canvas<'_>, shown: &StandbyShown) {
    canvas.layer(LayerId::Tapes);
    // Selected heading field below the airspeed tape (SYS-393).
    let sel_box = Rect::new(54.0, 344.0, 74.0, 22.0);
    canvas.fill(sel_box, BLACK);
    canvas.frame(sel_box, 1.2, CYAN);
    let sel = format!("{:03}°", shown.selected_heading_deg);
    canvas.text(
        pt(sel_box.x + sel_box.w - 6.0, sel_box.y + 11.0),
        Text::new(FaceId::Regular, 13.0, CYAN).right(),
        &sel,
    );
    canvas.fill(HDG_WIN, STRIP);
    let (value, is_track) = match (shown.heading_deg, shown.gps_track_deg) {
        (Some(hdg), _) => (Some(hdg as f32), false),
        (None, Some(trk)) => (Some(trk as f32), true),
        (None, None) => (None, false),
    };
    let Some(heading) = value else {
        canvas.text(pt(CENTRE.x, HDG_WIN.y + 24.0), CARD_TXT, "---°");
        return;
    };
    canvas.clipped(HDG_WIN, |canvas| {
        draw_ticks(canvas, heading);
        let diff = wrap_180(f32::from(shown.selected_heading_deg) - heading);
        let bx = CENTRE.x + diff * PX_PER_DEG;
        if (HDG_WIN.x..=HDG_WIN.x + HDG_WIN.w).contains(&bx) {
            canvas.fill(Rect::new(bx - 5.0, HDG_WIN.y + 1.0, 10.0, 8.0), CYAN);
        }
    });
    let readout_box = Rect::new(CENTRE.x - 32.0, HDG_WIN.y + 42.0, 64.0, 24.0);
    canvas.fill(readout_box, BLACK);
    canvas.frame(readout_box, 1.2, if is_track { MAGENTA } else { WHITE });
    let rounded = heading.round().rem_euclid(360.0) as u16;
    let shown_deg = if rounded == 0 { 360 } else { rounded };
    let text = if is_track {
        format!("T{shown_deg:03}°")
    } else {
        format!("{shown_deg:03}°")
    };
    canvas.text(
        pt(CENTRE.x, readout_box.y + 12.0),
        Text::new(
            FaceId::Regular,
            14.0,
            if is_track { MAGENTA } else { WHITE },
        ),
        &text,
    );
}

fn draw_ticks(canvas: &mut Canvas<'_>, heading: f32) {
    let mut deg = 0_i32;
    while deg < 360 {
        let diff = wrap_180(deg as f32 - heading);
        let x = CENTRE.x + diff * PX_PER_DEG;
        if (HDG_WIN.x - 16.0..=HDG_WIN.x + HDG_WIN.w + 16.0).contains(&x) {
            let len = if deg % 10 == 0 { 12.0 } else { 6.0 };
            canvas.line(
                pt(x, HDG_WIN.y + 2.0),
                pt(x, HDG_WIN.y + 2.0 + len),
                1.4,
                WHITE,
            );
            let label = match deg {
                0 => Some("N".to_owned()),
                90 => Some("E".to_owned()),
                180 => Some("S".to_owned()),
                270 => Some("W".to_owned()),
                d if d % 30 == 0 => Some(format!("{}", d / 10)),
                _ => None,
            };
            if let Some(label) = label {
                canvas.text(pt(x, HDG_WIN.y + 26.0), CARD_TXT, &label);
            }
        }
        deg = deg.saturating_add(5);
    }
}

fn wrap_180(deg: f32) -> f32 {
    let mut d = deg.rem_euclid(360.0);
    if d > 180.0 {
        d -= 360.0;
    }
    d
}
