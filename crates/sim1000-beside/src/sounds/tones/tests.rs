// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::super::ringing::WITHOUT_A_GAP;
use super::*;

/// How often the samples go from below nought to above it.
fn rises(samples: &[f64]) -> usize {
    let pairs = samples.windows(2);
    pairs.filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0).count()
}

/// The names of the files say which is which.
///
/// [2: ANN-355] [2: AFC-401]
#[test]
fn a_warning_has_four_notes_and_the_others_have_one() {
    let notes = ALL.map(|(name, tone)| (name, tone.0.len()));
    let ours = [(WARNING, 4), (CAUTION, 1), (ALTITUDE, 1)];
    assert_eq!(notes[..3], ours);
    assert_eq!(notes[3..], [(DISCONNECTED, 4), (TESTED, 1)]);
    let [.., (_, altitude), (_, disconnected), (_, tested)] = ALL;
    let samples: Vec<_> = altitude.samples().collect();
    assert_eq!(samples.len(), RATE as usize);
    assert!(rises(&samples).abs_diff(1_000) <= 1, "{}", rises(&samples));
    // It is as long as the time until it comes again, so that there is no gap.
    let lasts = |tone: Tone| tone.samples().count() as f64 / f64::from(RATE);
    let gap = lasts(disconnected) - WITHOUT_A_GAP.as_secs_f64();
    assert!(gap.abs() < 1e-3, "{gap}");
    assert!((lasts(tested) - 0.5).abs() < 1e-3);
}

/// The voice of the computer has a mean of 0.24 where it is loudest, which was measured in a file of it.
///
/// [2: ANN-355]
#[test]
fn every_note_is_soft_at_its_edges_and_none_is_louder_than_the_voice() {
    for (name, tone) in ALL {
        let samples: Vec<_> = tone.samples().collect();
        let loudest = samples.iter().fold(0.0_f64, |most, at| most.max(at.abs()));
        assert!((0.2..=0.3).contains(&loudest), "{name} {loudest}");
        let squares: f64 = samples.iter().map(|at| at * at).sum();
        let mean = (squares / samples.len() as f64).sqrt();
        assert!(mean < 0.24 * 0.8, "{name} {mean}");
        let mut begins = 0;
        for (_, seconds) in tone.0 {
            let ends = begins + (seconds * f64::from(RATE)) as usize;
            for at in [begins, begins + 1, ends - 1] {
                assert!(samples[at].abs() < 0.01, "{name} {at}");
            }
            begins = ends;
        }
        assert_eq!(samples.len(), begins);
    }
}

/// The lengths in the head are those of the file.
#[test]
fn a_file_says_how_long_it_is() {
    for (name, tone) in ALL {
        let file = tone.in_a_file();
        let number = |at: usize| {
            let four = file[at..at + 4].try_into().unwrap();
            u32::from_le_bytes(four) as usize
        };
        assert_eq!([&file[..4], &file[8..16]], [&b"RIFF"[..], b"WAVEfmt "]);
        assert_eq!((number(4), number(16)), (file.len() - 8, 16));
        assert_eq!(&file[20..24], [1, 0, 1, 0]);
        assert_eq!((number(24), number(28)), (22_050, 44_100));
        assert_eq!(
            (&file[32..40], number(40)),
            (&b"\x02\0\x10\0data"[..], file.len() - 44)
        );
        assert_eq!(file.len(), 44 + 2 * tone.samples().count(), "{name}");
    }
}
