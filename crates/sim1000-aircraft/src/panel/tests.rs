// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The frames stand on the sheet and cut through nothing there, and the screens are where they can be seen.

use super::*;

/// What stands on the sheet around the frames, measured in the model whose hashes `aircraft` has: left, right,
/// bottom and top.
const FITTINGS: [[f64; 4]; 17] = [
    // The sockets for the shafts of the two wheels.
    [-0.2549, -0.2091, 0.1903, 0.2361],
    [0.2076, 0.2544, 0.1897, 0.2365],
    // The washers of the screws around them.
    [-0.2532, -0.2454, 0.1910, 0.1988],
    [-0.2514, -0.2436, 0.2293, 0.2371],
    [-0.2204, -0.2126, 0.1893, 0.1971],
    [-0.2204, -0.2126, 0.2293, 0.2371],
    [0.2147, 0.2225, 0.2342, 0.2420],
    // Those of the screws that hold the sheet.
    [-0.2483, -0.2361, 0.1371, 0.1495],
    [-0.1224, -0.1102, 0.1372, 0.1497],
    [-0.0129, -0.0006, 0.1367, 0.1491],
    [-0.0108, 0.0014, 0.2430, 0.2554],
    [-0.0156, -0.0034, 0.3380, 0.3504],
    [0.1719, 0.1841, 0.3390, 0.3514],
    [0.1721, 0.1843, 0.2181, 0.2305],
    [0.1724, 0.1847, 0.2023, 0.2147],
    // An outlet for power, with its screws.
    [-0.0615, -0.0338, 0.1913, 0.2192],
    // The hole for the cable of the pilot's wheel.
    [-0.2434, -0.2246, 0.1697, 0.1886],
];
/// The sides of the sheet, its lower edge, and that of the glare shield before it.
const SHEET_SIDES: [f64; 4] = [-0.491, 0.4978, 0.137, 0.4382];
/// How far from the crew the front of the sheet and its back are behind the frames, at most and at least.
const SHEET_FRONT: f64 = 0.6766;
const SHEET_BACK: f64 = 0.678;
/// The foremost point of what a frame covers.
const FOREMOST: f64 = 0.6692;

/// Whether all of the first rectangle lies within the second.
fn within([a, b, c, d]: [f64; 4], [left, right, bottom, top]: [f64; 4]) -> bool {
    left <= a && b <= right && bottom <= c && d <= top
}

/// Whether two rectangles have nothing in common.
fn apart([a, b, c, d]: [f64; 4], [left, right, bottom, top]: [f64; 4]) -> bool {
    b < left || right < a || d < bottom || top < c
}

#[test]
fn a_frame_covers_what_stands_on_the_sheet_whole_or_leaves_it_free() {
    for place in &PLACES {
        let outer = place.outer();
        for fitting in FITTINGS {
            let whole = within(fitting, outer) || apart(fitting, outer);
            assert!(whole, "{} cuts {fitting:?}", place.screen.name);
        }
    }
    const { assert!(GLASS < FOREMOST) };
}

#[test]
fn each_frame_stands_on_the_sheet_below_the_glare_shield_and_apart_from_the_others() {
    const { assert!(SHEET_FRONT < BACK && BACK < SHEET_BACK) };
    for (at, place) in PLACES.iter().enumerate() {
        let outer = place.outer();
        assert!(within(outer, SHEET_SIDES), "{}", place.screen.name);
        for other in PLACES.iter().skip(at + 1) {
            let both = (place.screen.name, other.screen.name);
            assert!(apart(outer, other.outer()), "{both:?}");
        }
    }
}

#[test]
fn the_pilot_sees_the_first_line_of_a_screen_over_its_frame() {
    // Down by 40 degrees, more than the pilot looks, the frame may hide a third of a millimetre.
    let hidden = (GLASS - FRAME_FRONT) * 40.0_f64.to_radians().tan();
    assert!(hidden < 0.00034, "{hidden}");
}

#[test]
fn a_screen_has_the_shape_of_its_picture_and_looks_at_the_crew() {
    let order = [FRAME_FRONT, GLASS, BACK];
    assert!(order.is_sorted());
    for place in &PLACES {
        let [left, right, bottom, top] = place.sides();
        let [across, down] = place.screen.pixels.map(f64::from);
        assert!(((right - left) / (top - bottom) - across / down).abs() < 1e-9);
        let text = screen(place);
        // Below left, below right, above right, above left. The first row of a picture is above.
        let corners = [(left, bottom), (right, bottom), (right, top), (left, top)]
            .map(|(x, z)| format!("({x:.5}, {GLASS:.5}, {z:.5})"))
            .join(", ");
        assert!(text.contains(&format!("points = [{corners}]")), "{text}");
        assert!(text.contains("primvars:st = [(0, 1), (1, 1), (1, 0), (0, 0)]"));
        assert!(text.contains(&format!("sim:liveScreen = ({across}, {down})")));
        let normals = text.replace("-0.000", "0.000");
        assert!(
            normals.contains("normals = [(0.000, -1.000, 0.000)"),
            "{text}"
        );
    }
}

#[test]
fn every_face_of_a_slab_looks_outwards() {
    let mesh = frames();
    assert_eq!(mesh.points.len(), mesh.normals.len());
    assert_eq!(mesh.points.len(), 2 * mesh.triangles.len());
    let mut corners = mesh.triangles.iter().flatten();
    assert!(corners.all(|at| *at < mesh.points.len()));
    for (points, normals) in mesh.points.chunks(24).zip(mesh.normals.chunks(24)) {
        let middle =
            [0, 1, 2].map(|axis| points.iter().map(|point| point[axis]).sum::<f64>() / 24.0);
        for (point, normal) in points.iter().zip(normals) {
            let outwards: f64 = (0..3).map(|i| (point[i] - middle[i]) * normal[i]).sum();
            assert!(outwards > 0.0, "{point:?} {normal:?}");
        }
    }
}

#[test]
fn the_layer_takes_the_bare_sheet_alone_and_closes_every_brace() {
    let layer = layer();
    assert!(layer.starts_with("#usda 1.0\n"));
    assert!(layer.contains("subLayers = [@c172s_airframe.usda@, @c172.usdc@]"));
    let sheet = "references = @n172sp_panel.usdc@</C172/Cabin/InstrumentPanel/Fascia>";
    assert!(layer.contains(&format!("def \"Fascia\" (\n    prepend {sheet}\n)")));
    assert_eq!(layer.matches("n172sp_panel").count(), 1);
    // Without these the simulator draws the sheet white.
    for (part, material) in [("Panel", "MatPanel"), ("Shroud", "MatShroud")] {
        let bound = format!("    rel material:binding = </C172/Materials/{material}>\n");
        assert!(layer.contains(&format!("over \"{part}\"\n{{\n{bound}}}\n")));
    }
    for place in &PLACES {
        let name = format!(
            "def Xform \"{}\"\n{{\ndef Mesh \"print\"",
            place.screen.name
        );
        assert_eq!(layer.matches(&name).count(), 1, "{name}");
    }
    for (open, close) in [('{', '}'), ('(', ')'), ('[', ']')] {
        assert_eq!(layer.matches(open).count(), layer.matches(close).count());
    }
}
