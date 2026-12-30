// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Drawing tests for the DME information window.

use sim_glass::{Canvas, CanvasBuffers, Faces};
use sim1000_avionics::bearings::Stations;
use sim1000_avionics::bearings::dme::DmeInfo;
use sim1000_avionics::flight_display::{FlightDisplay, OverGround};
use sim1000_avionics::map::{Map, Room};
use sim1000_avionics::setup::Follows;

use super::{GROUND, ON_MAP, WHOLE, box_for};
use crate::colours::{CYAN, WHITE};
use crate::flight_display::compass::form::Form;
use crate::seen::{Seen, Shape, instrument, seen, texts};

fn shown_with(dme: Option<DmeInfo>) -> Vec<Seen> {
    let display = FlightDisplay {
        stations: Stations {
            pointers: [None; 2],
            dme,
        },
        ..FlightDisplay::default()
    };
    instrument(&display, 5)
}

fn info(mode: Follows, khz: Option<u32>, distance_nm: Option<f64>) -> DmeInfo {
    DmeInfo {
        mode,
        khz,
        distance_nm,
    }
}

/// [2: PFD-113]
#[test]
fn whole_card_places_the_box_with_four_lines() {
    let seen = shown_with(Some(info(Follows::First, Some(117_800), Some(43.3))));
    assert_eq!(box_for(&Form::WHOLE), WHOLE);
    let bg = seen
        .iter()
        .find(|item| item.colour == GROUND && matches!(item.shape, Shape::Area(_)));
    assert!(bg.is_some(), "missing DME background box");
    let white = texts(&seen, WHITE);
    let cyan = texts(&seen, CYAN);
    assert!(white.iter().any(|(w, _)| w == "DME"), "{white:?}");
    assert!(white.iter().any(|(w, _)| w == "43.3"), "{white:?}");
    assert!(white.iter().any(|(w, _)| w == "NM"), "{white:?}");
    assert!(cyan.iter().any(|(w, _)| w == "NAV1"), "{cyan:?}");
    assert!(cyan.iter().any(|(w, _)| w == "117.80"), "{cyan:?}");
}

/// [2: PFD-114 invalid]
#[test]
fn invalid_frequency_and_distance_show_dashes() {
    let seen = shown_with(Some(info(Follows::Hold, None, None)));
    let white = texts(&seen, WHITE);
    let cyan = texts(&seen, CYAN);
    assert!(cyan.iter().any(|(w, _)| w == "HOLD"), "{cyan:?}");
    assert!(cyan.iter().any(|(w, _)| w == "---.--"), "{cyan:?}");
    assert!(white.iter().any(|(w, _)| w == "--.-"), "{white:?}");
    assert!(white.iter().any(|(w, _)| w == "NM"), "{white:?}");
}

#[test]
fn map_compass_shifts_the_box_clear_of_the_rim() {
    let over_ground = OverGround {
        map: Some(Map {
            room: Room::Compass,
            ..Map::default()
        }),
        ..OverGround::default()
    };
    let display = FlightDisplay {
        stations: Stations {
            pointers: [None; 2],
            dme: Some(info(Follows::Second, Some(111_400), Some(6.0))),
        },
        over_ground,
        ..FlightDisplay::default()
    };
    assert_eq!(box_for(&Form::WITH_MAP), ON_MAP);
    assert!(ON_MAP.right() < 460.0 - 174.5);
    let bg = seen(&display)
        .into_iter()
        .find(|item| item.colour == GROUND && matches!(item.shape, Shape::Area(_)))
        .expect("DME box drawn on map compass");
    match &bg.shape {
        Shape::Area(points) => {
            let right = points
                .iter()
                .map(|[x, _]| *x)
                .fold(f32::NEG_INFINITY, f32::max);
            assert!(right < 285.5, "right={right}");
        }
        other => panic!("unexpected shape: {other:?}"),
    }
}

#[test]
fn every_line_fits_inside_the_box() {
    let faces = Faces::load().unwrap();
    let mut buffers = CanvasBuffers::new(faces);
    for (mode, khz, dist) in [
        (Follows::First, Some(117_950), Some(199.9)),
        (Follows::First, Some(117_950), Some(99.9)),
        (Follows::Second, Some(108_000), Some(0.0)),
        (Follows::Hold, None, None),
    ] {
        let mut widths = Vec::new();
        buffers
            .scene(|canvas: &mut Canvas<'_>| {
                widths.push(("mode", canvas.width(super::SMALL, mode.label())));
                let freq = super::frequency(khz);
                widths.push(("freq", canvas.width(super::FREQ, &freq)));
                let nm = dist
                    .and_then(crate::flight_display::navigation_status::distance)
                    .unwrap_or_else(|| "--.-".into());
                widths.push((
                    "dist",
                    canvas.width(super::DIST, &nm) + canvas.width(super::UNIT, "NM"),
                ));
            })
            .unwrap();
        for (name, wide) in widths {
            assert!(
                wide <= WHOLE.w - super::PAD,
                "{name} {wide} exceeds box width for {mode:?} {khz:?} {dist:?}"
            );
        }
    }
}
