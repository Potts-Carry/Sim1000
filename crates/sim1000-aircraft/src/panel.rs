// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The panel with the screens, as a layer over the simulator's model.
//!
//! Lengths are metres in the frame of that model: x to the right, y forward, z up. The dials and radios
//! that it switches off leave their cases behind, which are one piece with the rest of the panel, so a
//! cover stands in front of them. The keys and knobs on the bezels of the displays are parts of their own,
//! which the simulator moves.

mod controls;
mod mesh;
#[cfg(test)]
mod tests;
mod words;

use crate::aircraft::{AIRFRAME, EQUIPMENT};
use crate::{FLIGHT_DISPLAY, MULTI_FUNCTION_DISPLAY, STANDBY_INSTRUMENT, Screen};
pub(crate) use controls::manifest;
use mesh::{Edge, Mesh};

/// The front of the cover, some millimetres nearer to the crew than the foremost knob behind it.
const FRONT: f64 = 0.556;
/// Its back, at the simulator's panel.
const BACK: f64 = 0.606;
/// The front of the frames around the screens.
const FRAME_FRONT: f64 = 0.552;
/// How far a frame reaches beyond its screen: to the left, to the right, below and above. That of the
/// standby instrument is the same all round.
const FRAME: [f64; 4] = [0.012; 4];
/// The bezel of a display has its keys and knobs beside the screen and its softkeys below it, in the
/// proportions of 02177-03b#fig-1-2.
const BEZEL: [f64; 4] = [0.0395, 0.0395, 0.02, 0.0105];
/// The screens, close behind the front of their frames: those who sit above look over the upper edge, and
/// a screen that lay deeper would lose its first line there.
const GLASS: f64 = 0.5523;
/// The upper edge of the simulator's panel, x and z from left to right. The glare shield follows it.
const TOP: [[f64; 2]; 8] = [
    [-0.473, 0.243],
    [-0.438, 0.296],
    [-0.369, 0.328],
    [-0.258, 0.354],
    [-0.144, 0.364],
    [0.0, 0.368],
    [0.144, 0.364],
    [0.258, 0.354],
];
/// How far the cover stays below that edge.
const BELOW_TOP: f64 = 0.006;
/// The parts of the cover from left to right: from x, to x, and the lower edge. The one in the middle
/// leaves room for the shaft of the pilot's wheel.
const COVER: [[f64; 3]; 3] = [
    [-0.455, -0.262, 0.06],
    [-0.262, -0.202, 0.08],
    [-0.202, 0.21, 0.028],
];

/// A screen and where it is.
struct Place {
    screen: Screen,
    /// Its middle, x and z.
    middle: [f64; 2],
    /// Its width.
    width: f64,
    /// Its frame, as [`FRAME`] says.
    frame: [f64; 4],
}

/// Where the screens are.
const PLACES: [Place; 3] = [
    Place {
        screen: FLIGHT_DISPLAY,
        middle: [-0.232, 0.227],
        width: 0.2112,
        frame: BEZEL,
    },
    Place {
        screen: MULTI_FUNCTION_DISPLAY,
        middle: [0.0612, 0.227],
        width: 0.2112,
        frame: BEZEL,
    },
    Place {
        screen: STANDBY_INSTRUMENT,
        middle: [-0.0937, 0.078],
        width: 0.072,
        frame: FRAME,
    },
];

impl Place {
    /// Left, right, bottom and top of the screen.
    fn sides(&self) -> [f64; 4] {
        let [across, down] = self.screen.pixels.map(f64::from);
        let [x, z] = self.middle;
        let half = self.width / 2.0;
        let high = half * down / across;
        [x - half, x + half, z - high, z + high]
    }

    /// The same of its frame.
    fn outer(&self) -> [f64; 4] {
        let [left, right, bottom, top] = self.sides();
        let [aside_left, aside_right, below, above] = self.frame;
        [
            left - aside_left,
            right + aside_right,
            bottom - below,
            top + above,
        ]
    }
}

/// The height at which the cover ends at `x`.
fn top(x: f64) -> f64 {
    let next = TOP.iter().skip(1);
    let height = TOP.iter().zip(next).find_map(|(&[x0, z0], &[x1, z1])| {
        (x0..=x1)
            .contains(&x)
            .then_some(z0 + (z1 - z0) * (x - x0) / (x1 - x0))
    });
    // The cover does not reach beyond the edge, so there is a height for each of its places.
    height.unwrap_or(0.0) - BELOW_TOP
}

/// The cover, in slabs between the bends of its edges.
fn cover() -> Mesh {
    let mut mesh = Mesh::default();
    for [from, to, bottom] in COVER {
        let edge = |x| Edge {
            x,
            bottom,
            top: top(x),
        };
        let bends = TOP.iter().map(|[x, _]| *x);
        let mut left = from;
        for right in bends.filter(|x| from < *x && *x < to).chain([to]) {
            mesh.slab([edge(left), edge(right)], [FRONT, BACK]);
            left = right;
        }
    }
    mesh
}

/// The frames around the screens.
fn frames() -> Mesh {
    let mut mesh = Mesh::default();
    for place in &PLACES {
        let [left, right, bottom, top] = place.sides();
        let [outer_left, outer_right, outer_bottom, outer_top] = place.outer();
        for (sides, [bottom, top]) in [
            ([outer_left, outer_right], [top, outer_top]),
            ([outer_left, outer_right], [outer_bottom, bottom]),
            ([outer_left, left], [bottom, top]),
            ([right, outer_right], [bottom, top]),
        ] {
            mesh.slab(sides.map(|x| Edge { x, bottom, top }), [FRAME_FRONT, FRONT]);
        }
    }
    mesh
}

/// The screen as the simulator looks for it: a flat face with the size of its picture, whose corners
/// say which part of the picture belongs there.
fn screen(place: &Place) -> String {
    let Screen {
        name,
        pixels: [across, down],
    } = place.screen;
    let [left, right, bottom, top] = place.sides();
    let mut mesh = Mesh::default();
    mesh.quad([
        [left, GLASS, bottom],
        [right, GLASS, bottom],
        [right, GLASS, top],
        [left, GLASS, top],
    ]);
    let body = mesh.text();
    format!(
        r#"def Xform "{name}"
{{
def Mesh "print" (
    prepend apiSchemas = ["MaterialBindingAPI"]
)
{{
    custom token sim:partRole = "display_surface"
    custom int2 sim:liveScreen = ({across}, {down})
    rel material:binding = </C172/Materials/MatTwoDisplaysGlass>
{body}    texCoord2f[] primvars:st = [(0, 1), (1, 1), (1, 0), (0, 0)] (
        interpolation = "vertex"
    )
}}
}}
"#
    )
}

/// A fixed part of the cabin, called `name`, of the material `material`.
fn fixed(name: &str, material: &str, mesh: &Mesh) -> String {
    let body = mesh.text();
    format!(
        r#"def Mesh "{name}" (
    prepend apiSchemas = ["MaterialBindingAPI"]
)
{{
    custom token sim:partRole = "cabin_interior"
    rel material:binding = </C172/Materials/{material}>
{body}}}
"#
    )
}

/// A material called `name` with this gray and roughness.
fn material(name: &str, gray: f64, roughness: f64) -> String {
    format!(
        r#"def Material "{name}"
{{
    token outputs:surface.connect = </C172/Materials/{name}/PreviewSurface.outputs:surface>

    def Shader "PreviewSurface"
    {{
        uniform token info:id = "UsdPreviewSurface"
        color3f inputs:diffuseColor = ({gray}, {gray}, {gray})
        float inputs:metallic = 0
        float inputs:roughness = {roughness}
        token outputs:surface
    }}
}}
"#
    )
}

/// The layer: the simulator's model with the dials, radios and placards switched off, and the panel.
pub(crate) fn layer() -> String {
    let [equipment, airframe] = [EQUIPMENT, AIRFRAME].map(|path| path.trim_start_matches("usd/"));
    let materials = [
        material("MatTwoDisplaysCover", 0.16, 0.6),
        material("MatTwoDisplaysFrame", 0.03, 0.45),
        material("MatTwoDisplaysGlass", 0.005, 0.1),
        material(controls::MATERIAL, 0.09, 0.5),
        material(words::MATERIAL, 0.75, 0.6),
    ]
    .concat();
    let cover = fixed("Cover", "MatTwoDisplaysCover", &cover());
    let frames = fixed("Frames", "MatTwoDisplaysFrame", &frames());
    let screens: String = PLACES.iter().map(screen).collect();
    let controls = controls::models();
    format!(
        r#"#usda 1.0
(
    defaultPrim = "C172"
    metersPerUnit = 1
    subLayers = [@{equipment}@, @{airframe}@]
    upAxis = "Z"
)

over "C172"
{{
over "Materials"
{{
{materials}}}
over "Cabin"
{{
over "InstrumentPanel"
{{
over "Instruments" (
    active = false
)
{{
}}
over "Radios" (
    active = false
)
{{
}}
over "Placards" (
    active = false
)
{{
}}
def Xform "TwoDisplays"
{{
{cover}{frames}{screens}{controls}}}
}}
}}
}}
"#
    )
}
