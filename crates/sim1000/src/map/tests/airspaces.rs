// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Airspace boundary rendering on the MFD, Nearest Airspace page, and PFD inset maps.

use avionics_base::navdata::AirspaceClass;
use sim1000_avionics::map::Airspaces;

use super::*;

const CLASS_B: Rgba8 = Rgba8::rgb(52, 130, 240);
const CLASS_C: Rgba8 = Rgba8::rgb(214, 70, 200);
const CLASS_D: Rgba8 = Rgba8::rgb(70, 150, 245);
const RESTRICTED: Rgba8 = Rgba8::rgb(235, 95, 70);
const MILITARY: Rgba8 = Rgba8::rgb(215, 135, 50);

fn square(north_nm: f64, east_nm: f64, half_nm: f64) -> [Spot; 4] {
    let centre = HERE.moved(0.0, north_nm).moved(90.0, east_nm);
    [
        centre.moved(315.0, half_nm),
        centre.moved(45.0, half_nm),
        centre.moved(135.0, half_nm),
        centre.moved(225.0, half_nm),
    ]
    .map(Spot::of)
}

#[test]
fn draws_airspaces_on_mfd_nearest_and_pfd_inset_with_class_styles() {
    let b = square(4.0, -4.0, 3.0);
    let c = square(4.0, 4.0, 3.0);
    let d = square(-4.0, -4.0, 3.0);
    let r = square(-4.0, 4.0, 3.0);
    let m = square(0.0, 0.0, 2.0);
    let e = square(0.0, 6.0, 2.0);
    let air = Airspaces::of([
        (AirspaceClass::B, &b[..]),
        (AirspaceClass::C, &c[..]),
        (AirspaceClass::D, &d[..]),
        (AirspaceClass::Restricted, &r[..]),
        (AirspaceClass::Military, &m[..]),
        (AirspaceClass::E, &e[..]),
    ]);

    for room in [Room::Whole, Room::BesideColumn, Room::Inset] {
        let layers = match room {
            Room::Inset => Layers {
                airspaces_on_flight: air,
                ..Layers::NONE
            },
            _ => Layers {
                airspaces: air,
                ..Layers::NONE
            },
        };
        let mut range = MapRange::FIRST;
        while range.figure() > 10.0 {
            range = range.turned(-1);
        }
        let shown = shows(
            &Map {
                room,
                range,
                detail: Detail::All,
                ..map()
            },
            &layers,
        );
        // Solid Class B (closed ring => 5 vertices), Class C, Restricted.
        assert_eq!(chains(&shown, CLASS_B, 2.0).len(), 1, "{room:?}");
        assert_eq!(chains(&shown, CLASS_B, 2.0)[0].len(), 5, "{room:?}");
        assert_eq!(chains(&shown, CLASS_C, 2.0).len(), 1, "{room:?}");
        assert_eq!(chains(&shown, RESTRICTED, 1.8).len(), 1, "{room:?}");
        // Dashed Class D and MOA emit multiple segments.
        assert!(chains(&shown, CLASS_D, 1.6).len() >= 4, "{room:?}");
        assert!(chains(&shown, MILITARY, 1.5).len() >= 4, "{room:?}");
    }
}

#[test]
fn declutter_two_and_range_limits_hide_airspaces() {
    let b = square(2.0, 0.0, 3.0);
    let d = square(-2.0, 0.0, 3.0);
    let layers = Layers {
        airspaces: Airspaces::of([(AirspaceClass::B, &b[..]), (AirspaceClass::D, &d[..])]),
        ..Layers::NONE
    };
    let hidden = shows(
        &Map {
            room: Room::Whole,
            range: MapRange::FIRST,
            detail: Detail::Two,
            ..map()
        },
        &layers,
    );
    assert!(chains(&hidden, CLASS_B, 2.0).is_empty());
    assert!(chains(&hidden, CLASS_D, 1.6).is_empty());

    let wide = shows(
        &Map {
            room: Room::Whole,
            range: MapRange::FIRST,
            detail: Detail::Three,
            ..map()
        },
        &layers,
    );
    assert_eq!(chains(&wide, CLASS_B, 2.0).len(), 1);
    assert!(chains(&wide, CLASS_D, 1.6).is_empty());
}
