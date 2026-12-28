// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The panel with the screens, as a layer over the simulator's model.
//!
//! Lengths are metres in the frame of that model: x to the right, y forward, z up. Below this layer the
//! cabin has everything but the sheet of its panel and what stands on that, which each livery of the
//! simulator brings along. Ours takes the sheet of one of them, which has no holes for instruments, and
//! nothing else of it. The keys and knobs on the bezels of the displays are parts of their own, which the
//! simulator moves.

mod controls;
mod mesh;
#[cfg(test)]
mod tests;
mod words;

use crate::aircraft::{AIRFRAME, EQUIPMENT, SHEET};
use crate::{FLIGHT_DISPLAY, MULTI_FUNCTION_DISPLAY, STANDBY_INSTRUMENT, Screen};
pub(crate) use controls::manifest;
use mesh::{Edge, Mesh};

/// The front of the frames around the screens, nearer to the crew than any screw behind them.
const FRAME_FRONT: f64 = 0.664;
/// Their back, within the sheet, which leans and has folds.
const BACK: f64 = 0.677;
/// How far a frame reaches beyond its screen: to the left, to the right, below and above. That of the
/// standby instrument is the same all round.
const FRAME: [f64; 4] = [0.012; 4];
/// The bezel of a display has its keys and knobs beside the screen and its softkeys below it, in the
/// proportions of 02177-03b#fig-1-2.
const BEZEL: [f64; 4] = [0.0395, 0.0395, 0.02, 0.0105];
/// The screens, close behind the front of their frames: those who sit above look over the upper edge, and
/// a screen that lay deeper would lose its first line there.
const GLASS: f64 = 0.6643;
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

/// Where the screens are: a frame covers a screw of the sheet whole or leaves it free. The two displays stand
/// below the edge of the glare shield, and the standby instrument between the shaft of the pilot's wheel and
/// its right grip, where the crew sees it.
const PLACES: [Place; 3] = [
    Place {
        screen: FLIGHT_DISPLAY,
        middle: [-0.232, 0.341],
        width: 0.2112,
        frame: BEZEL,
    },
    Place {
        screen: MULTI_FUNCTION_DISPLAY,
        middle: [0.0612, 0.341],
        width: 0.2112,
        frame: BEZEL,
    },
    Place {
        screen: STANDBY_INSTRUMENT,
        middle: [-0.151, 0.1851],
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
            mesh.slab(sides.map(|x| Edge { x, bottom, top }), [FRAME_FRONT, BACK]);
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

/// The layer: the simulator's model with a bare sheet for a panel, and the screens on it.
///
/// What a layer refers to brings no material from outside of itself, so the sheet gets those of the cabin,
/// which have the same names.
pub(crate) fn layer() -> String {
    let [equipment, airframe, sheet] =
        [EQUIPMENT, AIRFRAME, SHEET].map(|path| path.trim_start_matches("usd/"));
    let materials = [
        material("MatTwoDisplaysFrame", 0.03, 0.45),
        material("MatTwoDisplaysGlass", 0.005, 0.1),
        material(controls::MATERIAL, 0.09, 0.5),
        material(words::MATERIAL, 0.75, 0.6),
    ]
    .concat();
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
def "Fascia" (
    prepend references = @{sheet}@</C172/Cabin/InstrumentPanel/Fascia>
)
{{
over "Panel"
{{
    rel material:binding = </C172/Materials/MatPanel>
}}
over "Shroud"
{{
    rel material:binding = </C172/Materials/MatShroud>
}}
}}
def Xform "TwoDisplays"
{{
{frames}{screens}{controls}}}
}}
}}
}}
"#
    )
}
