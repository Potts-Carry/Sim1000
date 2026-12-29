// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::path::Path;

use sim1000_avionics::chimes::Chime;
use sim1000_avionics::voices::Saying;

use super::programs::Hears;
use super::*;
use crate::folder::Folder;

const WARNING: Sounds = Sounds {
    chime: Some(Chime::Repeats),
    altitude_tone: false,
    says: None,
};

const fn program(name: &'static str, arguments: &'static [&'static str]) -> Option<Program> {
    Some(Program {
        name,
        arguments,
        hears: Hears::Argument,
    })
}

/// It goes on until it is ended, as a long chime does.
const ENDLESS: Programs = Programs {
    plays: program("tail", &["-f"]),
    speaks: None,
};

fn players(folder: &Folder, programs: Programs) -> Players {
    Players::in_folder_blocking(programs, folder.file("tones")).unwrap()
}

/// What writes its last argument on a line of `file`.
fn writes(file: &Path) -> Option<Program> {
    let script = format!("printf '%s\\n' \"$1\" >> '{}'", file.display());
    program("sh", Vec::leak(vec!["-c", String::leak(script), "sh"]))
}

impl Speaker {
    /// One that writes each sound on a line of `file`.
    pub(crate) fn writing_blocking(file: &Path) -> Self {
        let tones = file.with_extension("tones");
        let programs = Programs {
            plays: writes(file),
            speaks: writes(file),
        };
        Self::with_blocking(Players::in_folder_blocking(programs, tones))
    }
}

/// [2: ANN-355]
#[cfg(unix)]
#[test]
fn a_chime_that_is_acknowledged_ends_at_once_and_the_rest_with_the_deck() {
    let folder = Folder::new("sounds-end");
    let mut players = players(&folder, ENDLESS);
    for sound in [Sound::Warning, Sound::Altitude, Sound::Warning] {
        players.begin_blocking(sound);
    }
    let sounds = |players: &mut Players| {
        let playing = players.playing.iter_mut();
        let still = playing.map(|(sound, child)| (*sound, child.try_wait().unwrap().is_none()));
        still.collect::<Vec<_>>()
    };
    let [warning, altitude] = [(Sound::Warning, true), (Sound::Altitude, true)];
    assert_eq!(sounds(&mut players), [warning, altitude, warning]);
    players.stop_blocking(Sound::Warning);
    assert_eq!(sounds(&mut players), [altitude]);
    let tones = players.folder.clone();
    assert!(tones.join("warning.wav").is_file());
    drop(players);
    assert!(!tones.exists());
}

/// Each is told once, for a chime comes again and again.
#[test]
fn a_computer_without_a_program_is_silent() {
    let programs = Programs {
        plays: program("sim1000-no-such-program", &[]),
        speaks: None,
    };
    let folder = Folder::new("sounds-silent");
    let mut players = players(&folder, programs);
    for sound in [
        Sound::Warning,
        Sound::Voice(Saying::Minimums),
        Sound::Warning,
    ] {
        players.begin_blocking(sound);
    }
    assert!(players.playing.is_empty());
    assert_eq!(players.missing.len(), 1);
}

/// The words of the deck reach the programs.
///
/// [2: ANN-355]
#[cfg(unix)]
#[test]
fn the_thread_plays_what_the_deck_says() {
    let folder = Folder::new("sounds-thread");
    let said = folder.file("said");
    let programs = Programs {
        plays: program("sh", &["-c", "cat \"$1\" > \"$1.played\"", "sh"]),
        speaks: writes(&said),
    };
    let mut players = players(&folder, programs);
    let (to, from) = sync_channel(WAITING);
    let says = Sounds {
        chime: Some(Chime::Once),
        altitude_tone: true,
        says: Some(Saying::Minimums),
    };
    to.try_send(says).unwrap();
    drop(to);
    players.go_on_blocking(&from);
    // One that is over already may have left the list.
    for (sound, child) in &mut players.playing {
        assert!(child.wait().unwrap().success(), "{sound:?}");
    }
    assert_eq!(std::fs::read(&said).unwrap(), b"Minimums, minimums\n");
    for name in ["altitude.wav", "caution.wav"] {
        let read = |name: &str| std::fs::read(players.folder.join(name)).unwrap();
        assert_eq!(read(&format!("{name}.played")), read(name));
    }
    assert!(!players.folder.join("warning.wav.played").exists());
}

/// A chime that goes on is told once, and what sounds once each time.
#[test]
fn only_news_goes_to_the_thread() {
    let (to, from) = sync_channel(WAITING);
    let mut speaker = Speaker::default();
    speaker.to = Some(to);
    let once = Sounds {
        altitude_tone: true,
        ..WARNING
    };
    let none = Sounds::default();
    for sounds in [none, WARNING, WARNING, once, once, WARNING, none, none] {
        speaker.hear(sounds);
    }
    drop(speaker);
    let heard: Vec<_> = from.iter().collect();
    assert_eq!(heard, [WARNING, once, once, WARNING, none]);
}

/// What found no place is told again as long as it goes on.
#[test]
fn a_chime_that_found_no_place_is_told_later() {
    let (to, from) = sync_channel(1);
    let mut speaker = Speaker::default();
    speaker.to = Some(to);
    let once = Sounds {
        altitude_tone: true,
        ..Sounds::default()
    };
    speaker.hear(once);
    speaker.hear(WARNING);
    assert_eq!(from.try_recv(), Ok(once));
    speaker.hear(WARNING);
    assert_eq!(from.try_recv(), Ok(WARNING));
}

/// Without sounds it takes every word and does nothing.
#[test]
fn one_that_is_silent_hears_all_the_same() {
    let mut speaker = Speaker::default();
    speaker.hear(WARNING);
    assert!(speaker.thread.is_none());
}
