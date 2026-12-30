// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::path::Path;
use std::process::Command;

use sim1000_avionics::chimes::Chime;
use sim1000_avionics::voices::Saying;

use super::programs::Hears;
use super::*;
use crate::folder::Folder;

const WARNING: Sounds = Sounds {
    chime: Some(Chime::Repeats),
    altitude_tone: false,
    autopilot_tone: None,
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
    female: None,
    male: None,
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
            female: writes(file),
            male: writes(file),
        };
        Self::with_blocking(Players::in_folder_blocking(programs, tones))
    }
}

/// Whether the program with this number is still there.
#[cfg(unix)]
fn runs(id: u32) -> bool {
    let mut asks = Command::new("ps");
    let its = asks.args(["-p", &id.to_string()]).stdout(Stdio::null());
    its.status().unwrap().success()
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
    let last = players.playing[0].1.id();
    assert!(runs(last));
    drop(players);
    assert!(!runs(last));
    assert!(!tones.exists());
}

/// Two chimes of a program that is slow may overlap, and those of one that hangs do not become more and more.
#[cfg(unix)]
#[test]
fn a_program_that_hangs_is_ended_for_the_next_of_its_sound() {
    let folder = Folder::new("sounds-hang");
    let mut players = players(&folder, ENDLESS);
    players.begin_blocking(Sound::Altitude);
    let mut begun = Vec::new();
    for _ in 0..6 {
        players.begin_blocking(Sound::Warning);
        begun.extend(players.playing.last().map(|(_, child)| child.id()));
    }
    let [first, warnings @ ..] = &mut players.playing[..] else {
        panic!("nothing sounds");
    };
    assert_eq!(first.0, Sound::Altitude);
    let still: Vec<_> = warnings.iter().map(|(_, child)| child.id()).collect();
    assert_eq!(still, begun[3..]);
    let there: Vec<_> = begun.iter().map(|id| runs(*id)).collect();
    assert_eq!(there, [false, false, false, true, true, true]);
}

/// The word that nothing sounds any more ends the chime, however long its program takes.
///
/// [2: ANN-355]
#[cfg(unix)]
#[test]
fn the_thread_ends_the_chime_that_is_acknowledged() {
    let folder = Folder::new("sounds-acknowledged");
    for (then, left) in [
        (Sounds::default(), &[][..]),
        (WARNING, &[Sound::Warning]),
        (
            Sounds {
                chime: Some(Chime::Once),
                ..WARNING
            },
            &[Sound::Caution],
        ),
    ] {
        let mut players = players(&folder, ENDLESS);
        let (to, from) = sync_channel(WAITING);
        for sounds in [WARNING, then] {
            to.try_send((sounds, Voice::Female)).unwrap();
        }
        drop(to);
        players.go_on_blocking(&from);
        let sounds: Vec<_> = players.playing.iter().map(|(sound, _)| *sound).collect();
        assert_eq!(sounds, left);
    }
}

/// Each is told once, for a chime comes again and again.
#[test]
fn a_computer_without_a_program_is_silent() {
    let programs = Programs {
        plays: program("sim1000-no-such-program", &[]),
        female: None,
        male: None,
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

/// The words of the deck reach the programs, each with the voice that the crew has chosen then.
///
/// [2: ANN-355] [2: SYS-352]
#[cfg(unix)]
#[test]
fn the_thread_plays_what_the_deck_says() {
    let folder = Folder::new("sounds-thread");
    let [said, by_a_man] = ["said", "said-by-a-man"].map(|name| folder.file(name));
    let programs = Programs {
        plays: program("sh", &["-c", "cat \"$1\" > \"$1.played\"", "sh"]),
        female: writes(&said),
        male: writes(&by_a_man),
    };
    let mut players = players(&folder, programs);
    let (to, from) = sync_channel(WAITING);
    let says = Sounds {
        chime: Some(Chime::Once),
        altitude_tone: true,
        autopilot_tone: Some(Chime::Once),
        says: Some(Saying::Minimums),
    };
    to.try_send((says, Voice::Female)).unwrap();
    let says = Sounds {
        says: Some(Saying::VerticalTrack),
        ..Sounds::default()
    };
    to.try_send((says, Voice::Male)).unwrap();
    drop(to);
    players.go_on_blocking(&from);
    // One that is over already may have left the list.
    for (sound, child) in &mut players.playing {
        assert!(child.wait().unwrap().success(), "{sound:?}");
    }
    let read = |file: &Path| std::fs::read_to_string(file).unwrap();
    assert_eq!(read(&said), "Minimums, minimums\n");
    assert_eq!(read(&by_a_man), "Vertical track\n");
    for name in ["altitude.wav", "caution.wav", "tested.wav"] {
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
        speaker.hear(sounds, Voice::Female);
    }
    drop(speaker);
    let heard: Vec<_> = from.iter().map(|(sounds, _)| sounds).collect();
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
    speaker.hear(once, Voice::Female);
    speaker.hear(WARNING, Voice::Female);
    assert_eq!(from.try_recv(), Ok((once, Voice::Female)));
    speaker.hear(WARNING, Voice::Male);
    assert_eq!(from.try_recv(), Ok((WARNING, Voice::Male)));
}

/// Without sounds it takes every word and does nothing.
#[test]
fn one_that_is_silent_hears_all_the_same() {
    let mut speaker = Speaker::default();
    speaker.hear(WARNING, Voice::Female);
    assert!(speaker.thread.is_none());
}
