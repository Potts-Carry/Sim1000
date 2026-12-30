// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The letters are there, look at the crew and stay where they belong.

use super::*;

fn written(text: &str) -> Mesh {
    let mut mesh = Mesh::default();
    write(&mut mesh, text, [0.1, 0.2], 0.006, 0.5);
    mesh
}

#[test]
fn every_letter_of_the_words_has_strokes() {
    let words = WORDS.iter().map(|word| word.text);
    for text in words.chain([
        "MENU",
        "CLR",
        "ENT",
        "AP HDG NAV VS",
        "FD BC FLC DN",
        EXCHANGE,
        UP,
    ]) {
        for letter in text.chars().filter(|letter| *letter != ' ') {
            assert!(!strokes(letter).is_empty(), "{letter} of {text}");
        }
    }
}

/// Seen by the crew, who look ahead, a letter is not turned round.
#[test]
fn a_letter_stands_upright_in_front_and_looks_at_the_crew() {
    let mesh = written("L");
    for ([_, y, _], [x, ahead, z]) in mesh.points.iter().zip(&mesh.normals) {
        assert!((y - (0.5 - PROUD)).abs() < 1e-9);
        assert!((ahead + 1.0).abs() < 1e-9 && x.abs() < 1e-9 && z.abs() < 1e-9);
    }
    // Its upright stroke is at the left and its flat one below.
    let within = |x: f64, z: f64| {
        mesh.points.chunks(4).any(|face| {
            let [[left, _, low], _, [right, _, high], _] = [face[0], face[1], face[2], face[3]];
            (left.min(right)..=left.max(right)).contains(&x)
                && (low.min(high)..=low.max(high)).contains(&z)
        })
    };
    assert!(within(0.098, 0.203) && within(0.098, 0.197) && within(0.102, 0.197));
    assert!(!within(0.102, 0.203) && !within(0.1, 0.2));
}

#[test]
fn a_word_has_its_middle_and_its_height() {
    for text in ["HEH", "H H", "H"] {
        let mesh = written(text);
        let ends = |axis: usize| {
            let along = mesh.points.iter().map(|point| point[axis]);
            along.fold((f64::MAX, f64::MIN), |(low, high), at| {
                (low.min(at), high.max(at))
            })
        };
        let ((left, right), (low, high)) = (ends(0), ends(2));
        assert!((f64::midpoint(left, right) - 0.1).abs() < 1e-9, "{text}");
        assert!((f64::midpoint(low, high) - 0.2).abs() < 1e-9, "{text}");
        // The strokes are as wide as they are, half of it beyond the height at each end.
        assert!((high - low - 0.0068).abs() < 1e-9, "{text}");
    }
}
