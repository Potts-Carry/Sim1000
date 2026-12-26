// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The keys and knobs stand on their bezels, apart from each other, and the list says what the model has.

use std::collections::BTreeSet;

use super::*;
use crate::panel::layer;

/// Left, right, bottom and top of a part.
fn sides(part: &Part) -> [f64; 4] {
    let ([x, z], [aside, up]) = (part.middle, part.half);
    [x - aside, x + aside, z - up, z + up]
}

/// How far two rectangles are from each other, less than nothing where they overlap.
fn apart([a, b, c, d]: [f64; 4], [left, right, bottom, top]: [f64; 4]) -> f64 {
    (left - b).max(a - right).max(bottom - d).max(c - top)
}

#[test]
fn every_key_and_knob_is_on_its_bezel_beside_the_screen() {
    for display in displays() {
        let [left, right, bottom, top] = display.outer();
        for part in parts(display) {
            let name = &part.name;
            let [a, b, c, d] = sides(&part);
            let margin = (a - left).min(right - b).min(c - bottom).min(top - d);
            assert!(margin > 0.001, "{name} reaches over the edge: {margin}");
            let gap = apart(sides(&part), display.sides());
            assert!(gap > 0.001, "{name} covers the screen: {gap}");
            let [front, back] = part.depth;
            assert!(front < back && back <= FRAME_FRONT, "{name}");
        }
    }
}

#[test]
fn no_two_of_them_are_in_one_place_but_the_rings_of_a_knob() {
    for display in displays() {
        let parts = parts(display);
        for (at, part) in parts.iter().enumerate() {
            for other in parts.iter().skip(at + 1) {
                let gap = apart(sides(part), sides(other));
                let one_before_the_other = part.depth[0] >= other.depth[1];
                let on_one_shaft = part.middle == other.middle && one_before_the_other;
                let both = (&part.name, &other.name);
                assert!(on_one_shaft || gap > 0.001, "{both:?}: {gap}");
            }
        }
    }
}

#[test]
fn every_face_of_a_part_looks_outwards() {
    for part in displays().flat_map(parts) {
        let mesh = part.mesh();
        let [x, z] = part.middle;
        let middle = [x, f64::midpoint(part.depth[0], part.depth[1]), z];
        assert_eq!(mesh.points.len(), mesh.normals.len());
        for (point, normal) in mesh.points.iter().zip(&mesh.normals) {
            let outwards: f64 = (0..3).map(|i| (point[i] - middle[i]) * normal[i]).sum();
            assert!(outwards > 0.0, "{}: {point:?} {normal:?}", part.name);
        }
    }
}

#[test]
fn the_list_moves_each_part_of_the_model_and_nothing_that_it_has_not() {
    let layer = layer();
    let mut in_model = BTreeSet::new();
    for screen in ["flight_display", "multi_function_display"] {
        let start = format!("def Xform \"{screen}_controls\"\n{{\n");
        let (_, group) = layer.split_once(&start).unwrap();
        let (group, _) = group.split_once("}\n}\n").unwrap();
        for part in group.split("def Mesh \"").skip(1) {
            let (name, _) = part.split_once('"').unwrap();
            let path = format!("{PANEL}/{screen}_controls/{name}");
            assert!(in_model.insert(path), "{name} stands twice");
        }
    }
    let list = manifest();
    let moved: Vec<&str> = list["controls"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|entry| entry["prims"]["moving"][0].as_str())
        .collect();
    assert_eq!(moved.len(), in_model.len());
    assert!(moved.iter().all(|path| in_model.contains(*path)));
    // The path is that of the panel in the layer.
    let mut rest = layer.as_str();
    for name in PANEL.split('/').skip(1) {
        let (_, inner) = rest.split_once(&format!("\"{name}\"\n{{\n")).unwrap();
        rest = inner;
    }
}
