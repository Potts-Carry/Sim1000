// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What stands on the page of a beacon or a VOR below its name.

use avionics_base::navdata::{NavaidKind, StationClass};
use sim_glass::{Canvas, Rect, pt};
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::setup::Units;
use sim1000_avionics::waypoint::Waypoint;
use sim1000_avionics::waypoint_page::{Beside, Cursor, Facts, Sort, WaypointPage};

use super::{BEHIND_X, RIGHT_END, SIGN_X, TEXT_X, UNIT, VALUE, boxed, framed, lies};
use crate::plan_window;
use crate::waypoint_sign;

pub(super) const FIRST_FOOT: f32 = 182.8;
const CLASS_Y: f32 = 229.6;
const FREQUENCY_Y: f32 = 376.8;
/// The frame of the frequency of a VOR.
const FRAME: Rect = Rect::new(755.5, FREQUENCY_Y - 11.0, 104.0, 22.0);
const AIRPORT_Y: f32 = 443.4;
const WAY_Y: f32 = 473.2;
/// Where the bearing and the distance of the airport begin.
const WAY_X: [f32; 2] = [781.5, 867.5];

pub(super) fn draw(canvas: &mut Canvas<'_>, page: &WaypointPage, units: Units) {
    let (sort, shown) = (page.sort, page.waypoint.as_ref());
    let (class, variation, nearest) = match &page.facts {
        Some(Facts::Navaid {
            class,
            variation_deg,
            airport,
        }) => (*class, *variation_deg, airport.as_ref()),
        _ => (None, None, None),
    };
    if let Some(word) = shown.and_then(|shown| shown.sends).and_then(kind) {
        canvas.text(pt(BEHIND_X, 102.3), VALUE.left(), word);
    }
    boxed(canvas, "Information", [206.2, 329.0]);
    if shown.is_some() {
        let line = pt(TEXT_X, CLASS_Y);
        canvas.text(
            line,
            VALUE.left(),
            &class.map_or("_______".to_owned(), of_class),
        );
        if sort == Sort::Vor {
            let end = pt(RIGHT_END, CLASS_Y);
            canvas.text(end, VALUE.right(), &written_variation(variation));
        }
    }
    lies(canvas, shown, [258.8, 288.5, 312.7], units);
    boxed(canvas, "Frequency", [353.0, 397.7]);
    if let Some(khz) = shown.and_then(Waypoint::khz) {
        if sort == Sort::Vor {
            let is_lit = matches!(page.cursor, Some(Cursor::Frequency(_))) && !page.is_dark;
            framed(canvas, FRAME, &of_a_range(khz), is_lit);
        } else {
            // That of a beacon is told in kilohertz, and goes to no radio.
            let line = pt(TEXT_X, FREQUENCY_Y);
            canvas.text(line, VALUE.left(), &format!("{khz}.0"));
        }
    }
    boxed(canvas, "Nearest Airport", [421.0, 494.0]);
    let way = nearest.map(|nearest| nearest.way).unwrap_or_default();
    let ends = WAY_X.map(|x| pt(x, WAY_Y));
    plan_window::way_to(
        canvas,
        ends,
        [VALUE, UNIT],
        (Placed::Measured(way), units.north),
    );
    if let Some(Beside { waypoint, .. }) = nearest {
        let line = pt(TEXT_X, AIRPORT_Y);
        canvas.text(line, VALUE.left(), waypoint.ident.as_str());
        waypoint_sign::draw(canvas, pt(SIGN_X, AIRPORT_Y), &waypoint.sign());
    }
}

/// What a range is called for what it sends. A beacon has no word there.
const fn kind(sends: NavaidKind) -> Option<&'static str> {
    Some(match sends {
        NavaidKind::Vor => "VOR",
        NavaidKind::VorDme => "VOR-DME",
        NavaidKind::Vortac => "VOR-TACAN",
        NavaidKind::Tacan => "TACAN",
        NavaidKind::Dme => "DME",
        NavaidKind::Ndb | NavaidKind::Locator => return None,
    })
}

/// The class. The guide has the words for a range, and of the beacons that for the locator; those of the others are
/// assumed.
pub(in super::super) fn of_class(class: StationClass) -> String {
    let word = class.word();
    match class {
        StationClass::High | StationClass::Low => format!("{word} Altitude"),
        StationClass::Terminal => word.to_owned(),
        StationClass::Locator => format!("Compass Locator ({word})"),
        StationClass::Medium | StationClass::Homing | StationClass::Powerful => {
            format!("Homing Beacon ({word})")
        }
    }
}

/// The frequency of a VOR in megahertz.
pub(in super::super) fn of_a_range(khz: u32) -> String {
    format!("{}.{:02}", khz / 1_000, khz % 1_000 / 10)
}

/// How far magnetic north lies from true north, in whole degrees with its side.
pub(in crate::multi_function_display) fn written_variation(east_deg: Option<f64>) -> String {
    let Some(east) = east_deg.map(f64::round) else {
        return "__\u{b0}_".to_owned();
    };
    let side = if east < 0.0 { "W" } else { "E" };
    format!("{:.0}\u{b0}{side}", east.abs())
}
