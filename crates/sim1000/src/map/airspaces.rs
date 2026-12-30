// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Airspace boundary polygons drawn on moving maps: 02177-03b#s5-2 and 02177-03b#s5-4.

use avionics_base::navdata::AirspaceClass;
use sim_glass::{Canvas, Point, Rgba8, polar};
use sim1000_avionics::map::{Airspaces, Map, Spot, class_is_shown, shows_airspaces};

use super::line::Chain;
use super::view::View;

const CLASS_B: Rgba8 = Rgba8::rgb(52, 130, 240);
const CLASS_C: Rgba8 = Rgba8::rgb(214, 70, 200);
const CLASS_D: Rgba8 = Rgba8::rgb(70, 150, 245);
const RESTRICTED: Rgba8 = Rgba8::rgb(235, 95, 70);
const MILITARY: Rgba8 = Rgba8::rgb(215, 135, 50);
const OTHER: Rgba8 = Rgba8::rgb(130, 155, 185);

/// Line style for one airspace class.
#[derive(Debug, Clone, Copy)]
struct Style {
    colour: Rgba8,
    width: f32,
    dash: Option<[f32; 2]>,
}

const fn style(class: AirspaceClass) -> Option<Style> {
    Some(match class {
        AirspaceClass::B | AirspaceClass::EuroAirway => Style {
            colour: CLASS_B,
            width: 2.0,
            dash: None,
        },
        AirspaceClass::C => Style {
            colour: CLASS_C,
            width: 2.0,
            dash: None,
        },
        AirspaceClass::D
        | AirspaceClass::RadarService
        | AirspaceClass::TrafficZone
        | AirspaceClass::MilitaryZone => Style {
            colour: CLASS_D,
            width: 1.6,
            dash: Some([5.0, 9.0]),
        },
        AirspaceClass::Restricted | AirspaceClass::Prohibited => Style {
            colour: RESTRICTED,
            width: 1.8,
            dash: None,
        },
        AirspaceClass::Military => Style {
            colour: MILITARY,
            width: 1.5,
            dash: Some([6.0, 10.0]),
        },
        AirspaceClass::A
        | AirspaceClass::Warning
        | AirspaceClass::Alert
        | AirspaceClass::ModeCVeil
        | AirspaceClass::Radar
        | AirspaceClass::Identification
        | AirspaceClass::Other => Style {
            colour: OTHER,
            width: 1.2,
            dash: Some([4.0, 8.0]),
        },
        AirspaceClass::E => return None,
    })
}

/// Draws all resident airspace boundary rings permitted by `map.detail` and `map.range`.
pub(super) fn draw(canvas: &mut Canvas<'_>, view: &View, map: &Map, airspaces: &Airspaces) {
    if !shows_airspaces(map.detail) || airspaces.is_empty() {
        return;
    }
    for (class, ring) in airspaces.iter() {
        if !class_is_shown(class, map.range, map.detail) {
            continue;
        }
        let Some(its) = style(class) else {
            continue;
        };
        stroke_ring(canvas, view, ring, its);
    }
}

/// Draws all resident airspace rings onto an embedded mini-map without declutter hiding them.
pub(super) fn draw_mini(canvas: &mut Canvas<'_>, view: &View, airspaces: &Airspaces) {
    for (class, ring) in airspaces.iter() {
        if let Some(its) = style(class) {
            stroke_ring(canvas, view, ring, its);
        }
    }
}

fn stroke_ring(canvas: &mut Canvas<'_>, view: &View, ring: &[Spot], its: Style) {
    let Some(first) = ring.first().copied() else {
        return;
    };
    if ring.len() < 3 {
        return;
    }
    let chains = projected_chains(view, ring.iter().copied().chain([first]));
    for chain in view.cut(chains) {
        if chain.len() < 2 {
            continue;
        }
        match its.dash {
            None => canvas.path(&chain, its.width, its.colour),
            Some([long, step]) => {
                for (at, angle) in view.beads(&chain, step) {
                    let ends = [-0.5, 0.5].map(|part| polar(at, long * part, angle));
                    canvas.line(ends[0], ends[1], its.width, its.colour);
                }
            }
        }
    }
}

/// Projects a closed vertex sequence into contiguous screen chains, breaking on polar/dateline jumps.
fn projected_chains(view: &View, spots: impl Iterator<Item = Spot>) -> Vec<Chain> {
    let half = (sim_glass::TILE_PX * view.projection.zoom.exp2() / 2.0) as f32;
    let mut chains: Vec<Chain> = vec![Vec::new()];
    for spot in spots {
        let point = view.at(spot);
        let last = chains.last().and_then(|chain| chain.last()).copied();
        let jumped = point
            .zip(last)
            .is_some_and(|(a, b): (Point, Point)| (a.x - b.x).hypot(a.y - b.y) > half);
        if jumped || point.is_none() {
            chains.push(Vec::new());
        }
        if let (Some(chain), Some(point)) = (chains.last_mut(), point) {
            chain.push(point);
        }
    }
    chains.retain(|chain| chain.len() > 1);
    chains
}
