// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The tape of the altitude with the selected altitude above and the altimeter setting below.
//!
//! Places and sizes are derived: measured in 02177-03b#fig-5-83, which has the original size, and in
//! #fig-2-8, to about half a unit. What is assumed says so.

use avionics_base::readings::{AltimeterSetting, Feet, FeetPerMinute, Reading};
use avionics_scales::rolling::Counter;
use glass_instruments::{Outer, plate};
use sim_glass::{Align, Canvas, FaceId, LayerId, Rect, Text, pt};
use sim1000_avionics::flight_display::{FlightDisplay, HeightUnit, Marker};
use sim1000_avionics::flight_plan::Glidepath;
use sim1000_avionics::glideslope::Glideslope;
use sim1000_avionics::minimum_altitude::MinimumAltitude;
use sim1000_avionics::scales::Scale;
use sim1000_avionics::selected_altitude::SelectedAltitude;
use sim1000_avionics::setup::QfeMode;

use super::Scales;
use super::tape::{self, HEIGHT, Pointer, TOP, Tape, room_for_a_sign};
use crate::FaceError;
use crate::colours::{self, BOX, CYAN, FIGURES, NAME, RIM, WHITE};

mod glidepath;
mod glideslope;
mod low;
mod marker;
mod minimum;
mod other_unit;
mod path_down;
mod qfe;
mod selected;
mod trend;

/// The tape, which is also what is crossed out without an altitude.
pub(super) const FIELD: Rect = Rect::new(703.5, TOP, 105.0, HEIGHT);
/// The box with the name of the unit, in the corner of the tape, and the middle of its word.
const UNIT: Rect = Rect::new(732.5, 429.5, 76.0, 25.5);
const UNIT_AT: [f32; 2] = [771.2, 441.8];
/// The box of the setting, below the tape.
const SETTING: Rect = Rect::new(703.5, 455.0, 105.0, 27.5);
const SETTING_Y: f32 = 467.5;
/// Radius of its round corner.
const ROUND: f32 = 10.0;
const POINTER: Pointer = Pointer {
    main: [716.5, 771.5],
    end: 804.5,
    tip: 709.5,
    beside: 762.8,
    rest: (
        801.0,
        Text::new(FaceId::Regular, 18.0, WHITE)
            .in_cells(14.2)
            .right(),
    ),
    next: 27.3,
};
/// The figures of the tape: their right end, and how much higher than the tick they stand.
const RIGHT: f32 = 800.5;
const LIFT: f32 = 1.5;
const FEET_PER_METER: f64 = 1.0 / 0.3048;
/// The figures of an altitude, and its last two places, which are smaller.
const TALL: Text = Text::new(FaceId::Regular, 17.7, FIGURES).in_cells(14.2);
const SMALL: Text = Text::new(FaceId::Regular, 15.0, FIGURES).in_cells(11.9);

/// What of the display is drawn here.
pub(super) struct Shown {
    altitude: Reading<Feet>,
    unit: HeightUnit,
    has_other_unit: bool,
    marker: Option<Marker>,
    qfe: Option<QfeMode>,
    is_low: bool,
    vertical_speed: Reading<FeetPerMinute>,
    /// These go at an unusual attitude.
    /// With the word whether it is dark, because it flashes.
    setting: Option<(AltimeterSetting, bool)>,
    selected: Option<SelectedAltitude>,
    glideslope: Option<Glideslope>,
    glidepath: Option<Glidepath>,
    /// How far the path of the plan lies above the aircraft. The scale has room for one thing that guides, and what
    /// leads down on an approach goes first. Basis: assumed.
    path_down: Option<f64>,
    minimum: Option<MinimumAltitude>,
}

impl Shown {
    pub(super) fn of(display: &FlightDisplay) -> Self {
        let stays = !display.is_unusual;
        let path = display.navigation.way_down.and_then(|path| path.line);
        let glidepath = display.navigation.glidepath;
        let is_free =
            display.glideslope.is_none() && matches!(glidepath, None | Some(Glidepath::Preview(_)));
        let path = path.filter(|_| stays && is_free);
        Self {
            altitude: display.altitude,
            unit: display.height_unit,
            has_other_unit: display.settings.has_other_unit,
            marker: display.heard.marker,
            qfe: display.settings.qfe,
            is_low: display.navigation.is_low,
            vertical_speed: display.vertical_speed,
            setting: stays.then_some((display.altimeter, display.settings.is_altimeter_dark)),
            selected: stays.then_some(display.selected_altitude),
            glideslope: display.glideslope.filter(|_| stays),
            glidepath: glidepath.filter(|_| stays),
            path_down: path.map(|line| line.above),
            minimum: display.settings.minimum.filter(|_| stays),
        }
    }
}

/// How the altimeter counts in one unit.
struct Counting {
    scale: Scale,
    name: &'static str,
    /// Feet in one of it.
    feet: f64,
    /// From one figure of the lowest wheel to the next, and how many figures that has.
    step: u8,
    figures: u8,
}

const fn counting(unit: HeightUnit) -> Counting {
    match unit {
        HeightUnit::Feet => Counting {
            scale: Scale::AltitudeFeet,
            name: "FEET",
            feet: 1.0,
            step: 20,
            figures: 5,
        },
        HeightUnit::Meters => Counting {
            scale: Scale::AltitudeMeters,
            name: "METERS",
            feet: FEET_PER_METER,
            step: 10,
            figures: 10,
        },
    }
}

/// Draws the altitude, or what stands in its place, the setting and the selected altitude. The crew
/// chooses these, and they do not fail with the altitude.
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    scales: &Scales,
    shown: &Shown,
) -> Result<(), FaceError> {
    canvas.layer(LayerId::Tapes);
    if let Some(shown) = shown.setting {
        setting(canvas, shown);
    }
    let unit = counting(shown.unit);
    if let Some(shown) = &shown.selected {
        selected::boxed(canvas, shown, unit.feet);
    }
    let selected = shown.selected.and_then(|selected| selected.feet);
    beside(canvas, shown);
    let tape = Tape {
        scale: unit.scale,
        field: FIELD,
        foot: 704.5,
        major: 719.5,
        minor: 712.5,
    };
    let step = f64::from(unit.step);
    let altitude = shown
        .altitude
        .valid()
        .map(|altitude| altitude.0 / unit.feet);
    // Assumed: the sign comes when the nearest figure is no longer the zero.
    let minus = altitude.is_some_and(|altitude| altitude < -step / 2.0);
    let counter = altitude.and_then(|altitude| Counter::<3>::of(altitude, step, unit.figures));
    // An altitude for which the counter has too few wheels is not one of this aircraft.
    let counter = counter.filter(|counter| !minus || room_for_a_sign(counter));
    let (Some(altitude), Some(counter)) = (altitude, counter) else {
        return tape.lost(canvas, scales, 0.0);
    };
    tape::ground(canvas, FIELD, None);
    canvas.frame(FIELD, 1.0, RIM);
    tape.ticks(canvas, scales, altitude as f32, WHITE)?;
    tape.figures(canvas, scales, altitude as f32, label)?;
    if let Some(feet) = selected {
        let there = (f64::from(feet) / unit.feet) as f32;
        selected::bug(canvas, tape.held(scales, altitude as f32, there));
    }
    if let Some(feet) = trend::climb(shown.vertical_speed) {
        let there = (altitude + feet / unit.feet) as f32;
        let [from, to] = [altitude as f32, there].map(|at| tape.held(scales, altitude as f32, at));
        trend::draw(canvas, from, to);
    }
    canvas.fill(UNIT, NAME);
    let [x, y] = UNIT_AT;
    canvas.text(pt(x, y), Text::new(FaceId::Regular, 12.0, CYAN), unit.name);
    POINTER.body(canvas, colours::POINTER);
    POINTER.count(
        canvas,
        [colours::POINTER, WHITE],
        &counter,
        minus,
        |figure| format!("{:02}", figure.saturating_mul(unit.step)),
    );
    if let Some(minimum) = shown.minimum {
        let of = |feet: f64| tape.place(scales, altitude as f32, (feet / unit.feet) as f32);
        minimum::bug(canvas, minimum, of);
    }
    if shown.has_other_unit {
        other_unit::present(canvas, shown.unit, altitude * unit.feet);
        if let Some(feet) = selected {
            other_unit::selected(canvas, shown.unit, f64::from(feet));
        }
    }
    Ok(())
}

/// Draws what stands at the left of the tape.
fn beside(canvas: &mut Canvas<'_>, shown: &Shown) {
    if let Some(shown) = shown.glideslope {
        glideslope::draw(canvas, shown);
    }
    if let Some(above) = shown.path_down {
        path_down::draw(canvas, above);
    }
    if let Some(glidepath) = shown.glidepath {
        glidepath::draw(canvas, glidepath, shown.path_down.is_some());
    }
    if let Some(minimum) = shown.minimum {
        minimum::boxed(canvas, minimum);
    }
    if let Some(marker) = shown.marker {
        marker::draw(canvas, marker);
    }
    if let Some(mode) = shown.qfe {
        qfe::draw(canvas, mode);
    }
    if shown.is_low {
        low::draw(canvas);
    }
}

/// A figure of the tape.
fn label(canvas: &mut Canvas<'_>, y: f32, value: f32) {
    let (tall, low) = parts(value);
    let at = pt(RIGHT, y - LIFT);
    canvas.runs(at, Align::Right, &[(TALL, &tall), (SMALL, &low)]);
}

/// An altitude in figures: the hundreds, and the last two places.
fn parts(value: f32) -> (String, String) {
    let whole = value.abs() as u32;
    let sign = if value < 0.0 { "-" } else { "" };
    let (hundreds, rest) = (whole / 100, whole % 100);
    // Assumed for below a hundred, which the figures do not show: no zero before the first place.
    if hundreds == 0 {
        (sign.to_owned(), rest.to_string())
    } else {
        (format!("{sign}{hundreds}"), format!("{rest:02}"))
    }
}

/// The altimeter setting in its box, in the unit in which it was chosen. That its figures flash and not the box
/// is assumed.
fn setting(canvas: &mut Canvas<'_>, (setting, is_dark): (AltimeterSetting, bool)) {
    let corners = plate(SETTING, Outer::Right, ROUND, [false, true]);
    canvas.polygon(&corners, BOX);
    if is_dark {
        return;
    }
    let (figure, unit) = match setting {
        AltimeterSetting::Standard => {
            // Assumed: as high as the letters of the unit above. No figure has been measured.
            let style = Text::new(FaceId::Regular, 12.0, CYAN);
            canvas.text(pt(SETTING.centre().x, SETTING_Y), style, "STD BARO");
            return;
        }
        AltimeterSetting::InchesOfMercury { hundredths } => {
            let figure = format!("{}.{:02}", hundredths / 100, hundredths % 100);
            (figure, "IN")
        }
        AltimeterSetting::Hectopascals { whole } => (whole.to_string(), "HPA"),
    };
    let style = Text::new(FaceId::Regular, 15.0, CYAN);
    let runs = [(style, figure.as_str()), (style.sized(11.0), unit)];
    canvas.runs(pt(SETTING.centre().x, SETTING_Y), Align::Centre, &runs);
}

#[cfg(test)]
mod tests;
