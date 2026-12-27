// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The panel covers what it has to, and its screens are where they can be seen.

use super::*;

/// A dial or a radio of the simulator's panel: the middle, x and z, and how far it reaches from there
/// to each side and up and down.
type Thing = ([f64; 2], [f64; 2]);

/// What stands on the simulator's panel, by the measures from which its model is made. The compass is
/// not among them: it stands on the glare shield.
fn things() -> Vec<Thing> {
    let dial = |x: f64, z: f64, radius: f64| ([-0.232 + x, 0.222 + z], [radius + 0.002; 2]);
    let (large, small) = (0.0397, 0.0286);
    let mut things = vec![
        dial(-0.095, 0.045, large),
        dial(0.0, 0.045, large),
        dial(0.095, 0.045, large),
        dial(-0.095, -0.045, large),
        dial(0.0, -0.045, large),
        dial(0.095, -0.045, large),
        dial(0.095, -0.135, large),
        dial(-0.181, 0.017, small),
        dial(-0.181, -0.052, small),
        dial(-0.181, -0.121, small),
        dial(-0.095, -0.128, small),
    ];
    things.extend([0.045, -0.045, -0.135].map(|z| dial(0.19, z, 0.042)));
    // The radios in their rack.
    things.push(([0.088, 0.186], [0.0825, 0.156]));
    things
}

/// Whether the cover hides the place `x`, `z`.
fn hidden(x: f64, z: f64) -> bool {
    COVER
        .iter()
        .any(|[from, to, bottom]| (*from..=*to).contains(&x) && (*bottom..=top(x)).contains(&z))
}

#[test]
fn the_cover_hides_every_dial_and_radio() {
    for ([x, z], [aside, up]) in things() {
        for (u, v) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (0.0, 0.0)] {
            let (x, z) = (x + u * aside, z + v * up);
            assert!(hidden(x, z), "{x} {z} can be seen");
        }
    }
}

#[test]
fn the_wheel_has_room_for_its_shaft() {
    let ([x, z], radius) = ([-0.232, 0.049], 0.0265);
    for (u, v) in [(0.0, 1.0), (-1.0, 0.0), (1.0, 0.0), (0.0, 0.0)] {
        assert!(!hidden(x + u * radius, z + v * radius));
    }
}

#[test]
fn each_screen_with_its_frame_stands_on_the_cover_and_apart_from_the_others() {
    for (at, place) in PLACES.iter().enumerate() {
        let [left, right, bottom, top] = place.outer();
        for (x, z) in [(left, bottom), (left, top), (right, bottom), (right, top)] {
            assert!(hidden(x, z), "{} at {x} {z}", place.screen.name);
        }
        for other in PLACES.iter().skip(at + 1) {
            let [from, to, low, high] = other.outer();
            let apart = right < from || to < left || top < low || high < bottom;
            assert!(apart, "{} and {}", place.screen.name, other.screen.name);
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
    let order = [FRAME_FRONT, GLASS, FRONT, BACK];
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
    for mesh in [cover(), frames()] {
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
}

#[test]
fn the_layer_switches_off_what_it_covers_and_closes_every_brace() {
    let layer = layer();
    assert!(layer.starts_with("#usda 1.0\n"));
    assert!(layer.contains("subLayers = [@c172s_airframe.usda@, @c172.usdc@]"));
    for name in ["Instruments", "Radios", "Placards"] {
        let off = format!("over \"{name}\" (\n    active = false\n)");
        assert!(layer.contains(&off), "{name}");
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
