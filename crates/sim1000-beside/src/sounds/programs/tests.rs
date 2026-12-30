// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::ffi::OsStr;

use sim1000_avionics::voices::Saying;

use super::*;

const VOICE: Sound = Sound::Voice(Saying::Minimums);
const VOICES: [Voice; 2] = [Voice::Female, Voice::Male];

fn run_with(system: &str, sound: Sound, voice: Voice) -> Command {
    let program = Programs::of(system).of_the_sound(sound, voice).unwrap();
    program.command(sound, Path::new("the folder"))
}

fn run(system: &str, sound: Sound) -> Command {
    run_with(system, sound, Voice::Female)
}

/// The file and the words are one argument each, however many blanks they have.
///
/// [2: ANN-355]
#[test]
fn a_program_is_told_the_file_or_the_words() {
    let folder = Path::new("the folder");
    let last = |command: &Command| command.get_args().last().map(OsStr::to_owned);
    for system in ["macos", "linux"] {
        for (sound, name) in [
            (Sound::Warning, "warning.wav"),
            (Sound::Caution, "caution.wav"),
            (Sound::Altitude, "altitude.wav"),
            (Sound::Disconnected, "disconnected.wav"),
            (Sound::Tested, "tested.wav"),
        ] {
            let file = folder.join(name).into_os_string();
            assert_eq!(last(&run(system, sound)), Some(file));
        }
    }
    for voice in VOICES {
        let words = OsStr::new("Minimums, minimums").to_owned();
        assert_eq!(last(&run_with("linux", VOICE, voice)), Some(words));
    }
    let names = |system| [Sound::Warning, VOICE].map(|of| run(system, of).get_program().to_owned());
    assert_eq!(names("macos"), ["/usr/bin/afplay", "/bin/sh"]);
    assert_eq!(names("linux"), ["aplay", "spd-say"]);
}

/// A shell would take an argument for a part of what it runs.
#[test]
fn a_shell_finds_the_file_or_the_words_in_a_variable() {
    let file = Path::new("the folder")
        .join("altitude.wav")
        .into_os_string();
    let words = OsStr::new("Minimums, minimums").to_owned();
    for (system, sound, told) in [
        ("windows", Sound::Altitude, file),
        ("windows", VOICE, words.clone()),
        ("macos", VOICE, words),
    ] {
        let command = run(system, sound);
        let variable = OsStr::new(VARIABLE);
        assert_eq!(
            command.get_envs().collect::<Vec<_>>(),
            [(variable, Some(told.as_os_str()))]
        );
        let script = command.get_args().last().unwrap().to_str().unwrap();
        let named = ["$env:SIM1000_SOUND", "\"$SIM1000_SOUND\""];
        assert!(named.iter().any(|name| script.contains(name)), "{script}");
    }
}

/// [2: SYS-352]
#[test]
fn each_system_has_a_voice_of_a_woman_and_one_of_a_man() {
    for (system, names) in [
        ("macos", ["-v Samantha", "-v Daniel"]),
        ("linux", ["female1", "male1"]),
        ("windows", ["Hints('Female')", "Hints('Male')"]),
    ] {
        let words = VOICES.map(|voice| {
            let command = run_with(system, VOICE, voice);
            let all = command.get_args().map(|word| word.to_str().unwrap());
            all.collect::<Vec<_>>().join(" ")
        });
        for (words, name) in words.iter().zip(names) {
            assert!(words.contains(name), "{system}: {words}");
        }
        assert_ne!(words[0], words[1], "{system}");
        // The tones know no voice.
        let tones = VOICES.map(|voice| {
            let command = run_with(system, Sound::Warning, voice);
            command.get_args().map(OsStr::to_owned).collect::<Vec<_>>()
        });
        assert_eq!(tones[0], tones[1], "{system}");
    }
}

#[test]
fn a_system_that_nobody_knows_is_silent() {
    let none = Programs::of("something else");
    for sound in [Sound::Warning, VOICE] {
        assert_eq!(none.of_the_sound(sound, Voice::Male), None);
    }
}

/// They are a part of the system.
#[cfg(target_os = "macos")]
#[test]
fn this_computer_has_the_programs() {
    let Programs {
        plays,
        female,
        male,
    } = Programs::of(std::env::consts::OS);
    for program in [plays, female, male] {
        assert!(Path::new(program.unwrap().name).is_file());
    }
    assert!(Path::new("/usr/bin/say").is_file());
}
