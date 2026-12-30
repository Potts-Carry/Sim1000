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

/// A list with the switches alone, and one more that nobody has asked for.
fn switches() -> Value {
    let mut ids = SWITCHES.to_vec();
    ids.push("nav.obs");
    let entries: Vec<Value> = ids
        .iter()
        .map(|id| json!({ "id": id, "panel": "electrics" }))
        .collect();
    json!({ "schema_version": 1, "controls": entries })
}

#[test]
fn the_switches_are_taken_over_as_they_are_and_nothing_else() {
    let mut theirs = switches();
    let list = manifest(&theirs).unwrap();
    let entries = list["controls"].as_array().unwrap();
    let taken = entries.iter().filter(|entry| entry["avionics"] != true);
    let given = theirs["controls"].as_array().unwrap().iter();
    assert!(taken.eq(given.take(SWITCHES.len())));
    theirs["controls"].as_array_mut().unwrap().remove(1);
    let missing = manifest(&theirs).unwrap_err();
    assert!(
        matches!(missing, AircraftError::NoControl { id } if id == "elec.alternator"),
        "{missing}"
    );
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
    let list = manifest(&switches()).unwrap();
    // The words on the bezel itself stay where they are.
    for screen in ["flight_display", "multi_function_display"] {
        assert!(in_model.remove(&format!("{PANEL}/{screen}_controls/words")));
    }
    let moved: Vec<&str> = list["controls"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|entry| entry["prims"]["moving"].as_array())
        .flatten()
        .map(|path| path.as_str().unwrap())
        .filter(|path| path.starts_with(PANEL))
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

/// Left, right, bottom and top of all points of a mesh.
fn reach(mesh: &Mesh) -> [f64; 4] {
    let start = [f64::MAX, f64::MIN, f64::MAX, f64::MIN];
    mesh.points
        .iter()
        .fold(start, |[left, right, low, high], [x, _, z]| {
            [left.min(*x), right.max(*x), low.min(*z), high.max(*z)]
        })
}

#[test]
fn a_word_is_on_its_key_or_free_beside_the_controls() {
    for display in displays() {
        let parts = parts(display);
        for part in &parts {
            let Some((name, mesh)) = part.written() else {
                assert!(matches!(part.motion, Motion::Knob { .. }), "{}", part.name);
                continue;
            };
            let ([a, b, c, d], [left, right, bottom, top]) = (reach(&mesh), sides(part));
            let margin = (a - left).min(right - b).min(c - bottom).min(top - d);
            assert!(margin > 0.0005, "{name}: {margin}");
            if part.name.starts_with("nose_") {
                // Between its two words the key is seen.
                let [_, z] = part.middle;
                let between = z + 0.0004;
                let mut heights = mesh.points.iter().map(|[_, _, height]| height - between);
                assert!(heights.all(|above| above.abs() > 0.0002), "{name}");
            }
        }
        let [x, z] = display.middle;
        let words: Vec<(&str, [f64; 4])> = WORDS
            .iter()
            .map(|word| {
                let mut mesh = Mesh::default();
                let at = [x + word.at[0], z + word.at[1]];
                words::write(&mut mesh, word.text, at, word.height, FRAME_FRONT);
                (word.text, reach(&mesh))
            })
            .collect();
        let [left, right, bottom, top] = display.outer();
        for (at, (text, word)) in words.iter().enumerate() {
            let [a, b, c, d] = *word;
            let margin = (a - left).min(right - b).min(c - bottom).min(top - d);
            assert!(margin > 0.001, "{text} reaches over the edge: {margin}");
            assert!(apart(*word, display.sides()) > 0.001, "{text}");
            for part in &parts {
                let gap = apart(*word, sides(part));
                assert!(gap > 0.0005, "{text} and {}: {gap}", part.name);
            }
            for (other, its) in words.iter().skip(at + 1) {
                let gap = apart(*word, *its);
                assert!(gap > 0.0005, "{text} and {other}: {gap}");
            }
        }
    }
}
