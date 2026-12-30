// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The tones, made here. The guide says when they sound and not how. Basis of all numbers: assumed, requirements
//! ANN-355 and AFC-401.

use std::f64::consts::TAU;
use std::iter;

/// So many samples are a second.
const RATE: u32 = 22_050;
/// The loudest, of what a sample can have. A tone is as loud all the time and a voice is not, so that this has to be
/// well below the loudest of a voice for the voice to be heard above a chime.
const LOUD: f64 = 0.25;
/// A note begins and ends within so many seconds, so that it does not click.
const EDGE_S: f64 = 0.01;

/// The files with the tones.
pub(super) const WARNING: &str = "warning.wav";
pub(super) const CAUTION: &str = "caution.wav";
pub(super) const ALTITUDE: &str = "altitude.wav";
pub(super) const DISCONNECTED: &str = "disconnected.wav";
pub(super) const TESTED: &str = "tested.wav";

pub(super) const ALL: [(&str, Tone); 5] = [
    (
        WARNING,
        Tone(&[(988.0, 0.18), (784.0, 0.18), (988.0, 0.18), (784.0, 0.4)]),
    ),
    (CAUTION, Tone(&[(784.0, 0.5)])),
    (ALTITUDE, Tone(&[(1_000.0, 1.0)])),
    (
        DISCONNECTED,
        Tone(&[
            (1_319.0, 0.2),
            (1_047.0, 0.2),
            (1_319.0, 0.2),
            (1_047.0, 0.2),
        ]),
    ),
    (TESTED, Tone(&[(1_319.0, 0.5)])),
];

/// Notes one after the other, each with its pitch in hertz and its length in seconds.
#[derive(Debug, Clone, Copy)]
pub(super) struct Tone(&'static [(f64, f64)]);

impl Tone {
    /// The samples from -1 to 1.
    fn samples(self) -> impl Iterator<Item = f64> {
        let rate = f64::from(RATE);
        self.0.iter().flat_map(move |(hertz, seconds)| {
            let count = (seconds * rate) as u32;
            (0..count).map(move |at| {
                let at_s = f64::from(at) / rate;
                let edge = (at_s / EDGE_S).min((seconds - at_s) / EDGE_S);
                (TAU * hertz * at_s).sin() * edge.clamp(0.0, 1.0) * LOUD
            })
        })
    }

    /// It as a file of the form WAVE, with samples of 16 bits for one ear.
    pub(super) fn in_a_file(self) -> Vec<u8> {
        const HEAD: u32 = 36;
        let samples: Vec<u8> = self
            .samples()
            .flat_map(|sample| ((sample * f64::from(i16::MAX)) as i16).to_le_bytes())
            .collect();
        let length = samples.len() as u32;
        let head = [
            *b"RIFF",
            HEAD.saturating_add(length).to_le_bytes(),
            *b"WAVE",
            *b"fmt ",
            16_u32.to_le_bytes(),
            // Plain samples of one channel.
            [1, 0, 1, 0],
            RATE.to_le_bytes(),
            RATE.saturating_mul(2).to_le_bytes(),
            [2, 0, 16, 0],
            *b"data",
            length.to_le_bytes(),
        ];
        iter::once(head.concat())
            .chain([samples])
            .flatten()
            .collect()
    }
}

#[cfg(test)]
mod tests;
