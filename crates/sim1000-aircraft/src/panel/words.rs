// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The words on the bezels, in plain letters of strokes.
//!
//! They say what the keys and knobs do, as 02177-03b#fig-1-2 has them, but only beside a control that is
//! there. Heights and places are metres.

use super::mesh::Mesh;

/// The material of the words.
pub(super) const MATERIAL: &str = "MatTwoDisplaysWords";
/// The two arrows on a key that exchanges frequencies.
pub(super) const EXCHANGE: &str = "=";
/// The letter with an arrow through it, on the key that leads straight to a waypoint.
pub(super) const DIRECT: &str = "@";
/// The triangle on a softkey, which points to its label on the screen.
pub(super) const UP: &str = "^";

/// How far the words stand out from what they are on, so that they are in front of it.
const PROUD: f64 = 0.0002;
/// A letter is so many units high, and as many wide as `WIDE`.
const HIGH: f64 = 6.0;
const WIDE: f64 = 4.0;
/// From the left side of a letter to that of the next, in units.
const APART: f64 = 5.6;
/// The width of a stroke, in units.
const STROKE: f64 = 0.8;

/// A word on the bezel itself.
pub(super) struct Word {
    pub(super) text: &'static str,
    /// Its middle against that of the screen, x and z.
    pub(super) at: [f64; 2],
    /// The height of its letters.
    pub(super) height: f64,
}

const fn word(text: &'static str, at: [f64; 2], height: f64) -> Word {
    Word { text, at, height }
}

/// The name of a knob, what its push does, and what a key does when it is held.
const NAME: f64 = 0.0024;
const PUSH: f64 = 0.0012;
/// The same of a volume knob, which is smaller.
const PUSH_VOLUME: f64 = 0.001;
/// What a turn and a tilt of the range knob do.
const AROUND: f64 = 0.0018;
const HELD: f64 = 0.0011;

/// The words beside the screen.
pub(super) const WORDS: [Word; 33] = [
    word("VOL", [-0.1313, 0.0672], HELD),
    word("PUSH", [-0.1272, 0.0682], PUSH_VOLUME),
    word("ID", [-0.1272, 0.0665], PUSH_VOLUME),
    word("VOL", [0.1291, 0.0672], HELD),
    word("PUSH", [0.1334, 0.0682], PUSH_VOLUME),
    word("SQ", [0.1334, 0.0665], PUSH_VOLUME),
    word("RANGE", [0.1262, -0.0086], NAME),
    word("-", [0.1183, -0.0147], AROUND),
    word("+", [0.1341, -0.0147], AROUND),
    word(UP, [0.1262, -0.0113], AROUND),
    word("<", [0.1183, -0.0194], AROUND),
    word(">", [0.1341, -0.0194], AROUND),
    word("v", [0.1262, -0.0275], AROUND),
    word("PUSH", [0.1262, -0.0302], PUSH),
    word("PAN", [0.1262, -0.0325], AROUND),
    word("NAV", [-0.1272, 0.0577], NAME),
    word("PUSH", [-0.1272, 0.0348], PUSH),
    word("1-2", [-0.1272, 0.0322], 0.0018),
    word("HDG", [-0.1272, 0.0241], NAME),
    word("PUSH", [-0.1272, 0.0019], PUSH),
    word("HDG SYNC", [-0.1272, -0.0002], PUSH),
    word("ALT", [-0.1272, -0.0725], NAME),
    word("EMERG", [0.1163, 0.0577], HELD),
    word("COM", [0.1262, 0.0577], NAME),
    word("PUSH", [0.1262, 0.0348], PUSH),
    word("1-2", [0.1262, 0.0322], 0.0018),
    word("CRS", [0.1213, 0.0241], NAME),
    word("BARO", [0.1332, 0.0241], NAME),
    word("PUSH", [0.1262, 0.0019], PUSH),
    word("CRS CTR", [0.1262, -0.0002], PUSH),
    word("DFLT MAP", [0.1163, -0.0712], HELD),
    word("FMS", [0.1262, -0.0725], NAME),
    word("PUSH CRSR", [0.1262, -0.0955], PUSH),
];

/// The strokes of a letter, each from point to point, in units to the right and up. A space has none.
#[rustfmt::skip]
const fn strokes(letter: char) -> &'static [&'static [[f64; 2]]] {
    match letter {
        'A' => &[&[[0.0, 0.0], [0.0, 4.0], [2.0, 6.0], [4.0, 4.0], [4.0, 0.0]], &[[0.0, 2.0], [4.0, 2.0]]],
        'B' => &[
            &[[0.0, 0.0], [0.0, 6.0], [3.0, 6.0], [4.0, 5.0], [4.0, 4.0], [3.0, 3.0], [0.0, 3.0]],
            &[[3.0, 3.0], [4.0, 2.0], [4.0, 1.0], [3.0, 0.0], [0.0, 0.0]],
        ],
        'C' => &[&[[4.0, 5.0], [3.0, 6.0], [1.0, 6.0], [0.0, 5.0], [0.0, 1.0], [1.0, 0.0], [3.0, 0.0], [4.0, 1.0]]],
        'D' => &[&[[0.0, 0.0], [0.0, 6.0], [3.0, 6.0], [4.0, 5.0], [4.0, 1.0], [3.0, 0.0], [0.0, 0.0]]],
        'E' => &[&[[4.0, 6.0], [0.0, 6.0], [0.0, 0.0], [4.0, 0.0]], &[[0.0, 3.0], [3.0, 3.0]]],
        'F' => &[&[[4.0, 6.0], [0.0, 6.0], [0.0, 0.0]], &[[0.0, 3.0], [3.0, 3.0]]],
        'G' => &[&[
            [4.0, 5.0], [3.0, 6.0], [1.0, 6.0], [0.0, 5.0], [0.0, 1.0], [1.0, 0.0], [3.0, 0.0], [4.0, 1.0],
            [4.0, 3.0], [2.0, 3.0],
        ]],
        'H' => &[&[[0.0, 0.0], [0.0, 6.0]], &[[4.0, 0.0], [4.0, 6.0]], &[[0.0, 3.0], [4.0, 3.0]]],
        'I' => &[&[[2.0, 0.0], [2.0, 6.0]]],
        'L' => &[&[[0.0, 6.0], [0.0, 0.0], [4.0, 0.0]]],
        'M' => &[&[[0.0, 0.0], [0.0, 6.0], [2.0, 3.0], [4.0, 6.0], [4.0, 0.0]]],
        'N' => &[&[[0.0, 0.0], [0.0, 6.0], [4.0, 0.0], [4.0, 6.0]]],
        'O' => &[&[
            [1.0, 0.0], [0.0, 1.0], [0.0, 5.0], [1.0, 6.0], [3.0, 6.0], [4.0, 5.0], [4.0, 1.0], [3.0, 0.0],
            [1.0, 0.0],
        ]],
        'P' => &[&[[0.0, 0.0], [0.0, 6.0], [3.0, 6.0], [4.0, 5.0], [4.0, 4.0], [3.0, 3.0], [0.0, 3.0]]],
        'Q' => &[
            &[
                [1.0, 0.0], [0.0, 1.0], [0.0, 5.0], [1.0, 6.0], [3.0, 6.0], [4.0, 5.0], [4.0, 1.0], [3.0, 0.0],
                [1.0, 0.0],
            ],
            &[[2.5, 1.5], [4.0, 0.0]],
        ],
        'R' => &[
            &[[0.0, 0.0], [0.0, 6.0], [3.0, 6.0], [4.0, 5.0], [4.0, 4.0], [3.0, 3.0], [0.0, 3.0]],
            &[[2.0, 3.0], [4.0, 0.0]],
        ],
        'S' => &[&[
            [4.0, 5.0], [3.0, 6.0], [1.0, 6.0], [0.0, 5.0], [0.0, 4.0], [1.0, 3.0], [3.0, 3.0], [4.0, 2.0],
            [4.0, 1.0], [3.0, 0.0], [1.0, 0.0], [0.0, 1.0],
        ]],
        'T' => &[&[[0.0, 6.0], [4.0, 6.0]], &[[2.0, 6.0], [2.0, 0.0]]],
        'U' => &[&[[0.0, 6.0], [0.0, 1.0], [1.0, 0.0], [3.0, 0.0], [4.0, 1.0], [4.0, 6.0]]],
        'V' => &[&[[0.0, 6.0], [2.0, 0.0], [4.0, 6.0]]],
        'Y' => &[&[[0.0, 6.0], [2.0, 3.0], [4.0, 6.0]], &[[2.0, 3.0], [2.0, 0.0]]],
        '1' => &[&[[1.0, 5.0], [2.0, 6.0], [2.0, 0.0]]],
        '2' => &[&[[0.0, 5.0], [1.0, 6.0], [3.0, 6.0], [4.0, 5.0], [4.0, 4.0], [0.0, 0.0], [4.0, 0.0]]],
        '-' => &[&[[1.0, 3.0], [3.0, 3.0]]],
        '+' => &[&[[0.5, 3.0], [3.5, 3.0]], &[[2.0, 1.5], [2.0, 4.5]]],
        '@' => &[
            &[[-1.5, 3.0], [5.5, 3.0]],
            &[[0.5, 0.5], [0.5, 5.5], [2.5, 5.5], [3.5, 4.5], [3.5, 1.5], [2.5, 0.5], [0.5, 0.5]],
            &[[4.2, 4.3], [5.5, 3.0], [4.2, 1.7]],
        ],
        '=' => &[
            &[[-1.0, 3.0], [5.0, 3.0]],
            &[[0.5, 4.5], [-1.0, 3.0], [0.5, 1.5]],
            &[[3.5, 4.5], [5.0, 3.0], [3.5, 1.5]],
        ],
        '^' => &[&[[0.0, 1.5], [2.0, 4.5], [4.0, 1.5], [0.0, 1.5]]],
        'v' => &[&[[0.0, 4.5], [2.0, 1.5], [4.0, 4.5], [0.0, 4.5]]],
        '<' => &[&[[3.5, 1.0], [0.5, 3.0], [3.5, 5.0], [3.5, 1.0]]],
        '>' => &[&[[0.5, 1.0], [3.5, 3.0], [0.5, 5.0], [0.5, 1.0]]],
        _ => &[],
    }
}

/// Adds `text` with its middle at `x`, `z` and letters of this `height` to what has its front at `front`.
pub(super) fn write(mesh: &mut Mesh, text: &str, [x, z]: [f64; 2], height: f64, front: f64) {
    let unit = height / HIGH;
    let letters = text.chars().fold(0.0, |count, _| count + 1.0);
    let width = (letters - 1.0) * APART + WIDE;
    let mut left = -width / 2.0;
    for letter in text.chars() {
        let on_panel =
            |[aside, up]: [f64; 2]| [x + (left + aside) * unit, z + (up - HIGH / 2.0) * unit];
        for stroke in strokes(letter) {
            for (&from, &to) in stroke.iter().zip(stroke.iter().skip(1)) {
                line(
                    mesh,
                    on_panel(from),
                    on_panel(to),
                    STROKE * unit,
                    front - PROUD,
                );
            }
        }
        left += APART;
    }
}

/// Adds a straight stroke of this `width`, which reaches half of that beyond its ends.
fn line(mesh: &mut Mesh, [a, b]: [f64; 2], [c, d]: [f64; 2], width: f64, y: f64) {
    let length = (c - a).hypot(d - b);
    let [along, up] = [c - a, d - b].map(|part| part / length * width / 2.0);
    mesh.quad([
        [a - along + up, y, b - up - along],
        [c + along + up, y, d + up - along],
        [c + along - up, y, d + up + along],
        [a - along - up, y, b - up + along],
    ]);
}

#[cfg(test)]
mod tests;
