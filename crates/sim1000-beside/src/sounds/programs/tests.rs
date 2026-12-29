// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::ffi::OsStr;

use sim1000_avionics::voices::Saying;

use super::*;

const VOICE: Sound = Sound::Voice(Saying::Minimums);

fn run(system: &str, sound: Sound) -> Command {
    let program = Programs::of(system).of_the_sound(sound).unwrap();
    program.command(sound, Path::new("the folder"))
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
        ] {
            let file = folder.join(name).into_os_string();
            assert_eq!(last(&run(system, sound)), Some(file));
        }
        let words = OsStr::new("Minimums, minimums").to_owned();
        assert_eq!(last(&run(system, VOICE)), Some(words));
    }
    let names = |system| [Sound::Warning, VOICE].map(|of| run(system, of).get_program().to_owned());
    assert_eq!(names("macos"), ["/usr/bin/afplay", "/usr/bin/say"]);
    assert_eq!(names("linux"), ["aplay", "spd-say"]);
}

/// A shell would take an argument for a part of what it runs.
#[test]
fn a_shell_finds_the_file_or_the_words_in_a_variable() {
    let file = Path::new("the folder")
        .join("altitude.wav")
        .into_os_string();
    let words = OsStr::new("Minimums, minimums").to_owned();
    for (sound, told) in [(Sound::Altitude, file), (VOICE, words)] {
        let command = run("windows", sound);
        let variable = OsStr::new(VARIABLE);
        assert_eq!(
            command.get_envs().collect::<Vec<_>>(),
            [(variable, Some(told.as_os_str()))]
        );
        let script = command.get_args().last().unwrap().to_str().unwrap();
        assert!(script.contains("$env:SIM1000_SOUND"), "{script}");
    }
}

#[test]
fn a_system_that_nobody_knows_is_silent() {
    let none = Programs::of("something else");
    for sound in [Sound::Warning, VOICE] {
        assert_eq!(none.of_the_sound(sound), None);
    }
}

/// They are a part of the system.
#[cfg(target_os = "macos")]
#[test]
fn this_computer_has_the_programs() {
    let Programs { plays, speaks } = Programs::of(std::env::consts::OS);
    for program in [plays, speaks] {
        assert!(Path::new(program.unwrap().name).is_file());
    }
}
