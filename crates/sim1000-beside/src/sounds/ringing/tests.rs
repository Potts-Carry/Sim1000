// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const REPEATS: Sounds = Sounds {
    chime: Some(Chime::Repeats),
    altitude_tone: false,
    autopilot_tone: None,
    says: None,
};
const ONCE: Sounds = Sounds {
    chime: Some(Chime::Once),
    ..REPEATS
};

fn begins(due: Due) -> Vec<Sound> {
    due.begins.into_iter().flatten().collect()
}

fn stops(due: Due) -> Vec<Sound> {
    due.stops.into_iter().flatten().collect()
}

/// [2: ANN-355]
#[test]
fn the_chime_of_a_warning_comes_again_until_the_deck_is_done_with_it() {
    let begun = Instant::now();
    let mut ringing = Ringing::default();
    assert_eq!(begins(ringing.hear(REPEATS, begun)), [Sound::Warning]);
    assert_eq!(ringing.next(), Some(begun + Duration::from_millis(1_500)));
    let short = Duration::from_millis(1);
    // Neither a word of the deck nor the passing of time brings it early.
    let early = begun + PERIOD - short;
    assert_eq!(ringing.hear(REPEATS, early), Due::default());
    assert_eq!(ringing.go_on(early), Due::default());
    for times in 1..4 {
        let due = ringing.go_on(begun + PERIOD * times);
        assert_eq!((begins(due), stops(due)), (vec![Sound::Warning], vec![]));
    }
    // A word at the very moment brings it once.
    let fourth = begun + PERIOD * 4;
    assert_eq!(begins(ringing.hear(REPEATS, fourth)), [Sound::Warning]);
    assert_eq!(ringing.go_on(fourth), Due::default());
    let due = ringing.hear(Sounds::default(), fourth + short);
    assert_eq!((begins(due), stops(due)), (vec![], vec![Sound::Warning]));
    assert_eq!(ringing.next(), None);
    assert_eq!(ringing.go_on(begun + PERIOD * 9), Due::default());
}

/// After the computer has slept there is one chime, and the next comes after the usual time.
#[test]
fn what_was_missed_is_not_made_up_for() {
    let begun = Instant::now();
    let mut ringing = Ringing::default();
    ringing.hear(REPEATS, begun);
    let late = begun + PERIOD * 100 + PERIOD / 2;
    assert_eq!(begins(ringing.go_on(late)), [Sound::Warning]);
    assert_eq!(ringing.next(), Some(late + PERIOD));
}

/// [2: ANN-355]
#[test]
fn what_sounds_once_does_so_each_time_that_it_is_told() {
    let now = Instant::now();
    let mut ringing = Ringing::default();
    for _ in 0..2 {
        assert_eq!(begins(ringing.hear(ONCE, now)), [Sound::Caution]);
        assert_eq!(ringing.next(), None);
    }
    let all = Sounds {
        altitude_tone: true,
        says: Some(Saying::Minimums),
        ..REPEATS
    };
    let voice = Sound::Voice(Saying::Minimums);
    let due = ringing.hear(all, now);
    assert_eq!(begins(due), [voice, Sound::Altitude, Sound::Warning]);
    // The warning is acknowledged and a caution comes in one step.
    let due = ringing.hear(ONCE, now);
    let caution = (vec![Sound::Caution], vec![Sound::Warning]);
    assert_eq!((begins(due), stops(due)), caution);
}

/// The tone of an autopilot that is disconnected goes on beside the chime of a warning, and each ends for itself.
///
/// [2: AFC-401]
#[test]
fn the_tone_of_the_autopilot_goes_on_until_it_is_silenced() {
    let begun = Instant::now();
    let mut ringing = Ringing::default();
    let both = Sounds {
        autopilot_tone: Some(Chime::Repeats),
        ..REPEATS
    };
    let due = ringing.hear(both, begun);
    assert_eq!(begins(due), [Sound::Warning, Sound::Disconnected]);
    let mut heard = Vec::new();
    for _ in 0..5 {
        let next = ringing.next().unwrap();
        let ms = next.duration_since(begun).as_millis();
        heard.push((ms, begins(ringing.go_on(next))));
    }
    let [warning, tone] = [vec![Sound::Warning], vec![Sound::Disconnected]];
    let wanted = [
        (800, tone.clone()),
        (1_500, warning),
        (1_600, tone.clone()),
        (2_400, tone),
    ];
    assert_eq!(heard[..4], wanted);
    let due = ringing.hear(REPEATS, begun + PERIOD * 2 + PERIOD / 2);
    assert_eq!(
        (begins(due), stops(due)),
        (vec![], vec![Sound::Disconnected])
    );
    let tested = Sounds {
        autopilot_tone: Some(Chime::Once),
        ..Sounds::default()
    };
    let due = ringing.hear(tested, begun + PERIOD * 3);
    assert_eq!(
        (begins(due), stops(due)),
        (vec![Sound::Tested], vec![Sound::Warning])
    );
    assert_eq!(ringing.next(), None);
}
