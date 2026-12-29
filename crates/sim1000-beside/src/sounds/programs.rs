// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The programs of the operating systems that play a file and that speak.

use std::path::Path;
use std::process::Command;

use super::ringing::Sound;
use super::tones;

/// A program, and how it is told the file or the words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Program {
    pub(super) name: &'static str,
    pub(super) arguments: &'static [&'static str],
    pub(super) hears: Hears,
}

/// How a program is told what to play or to say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Hears {
    /// As its last argument.
    Argument,
    /// In the variable [`VARIABLE`], for a shell that would take an argument for a part of its script.
    Variable,
}

/// Those of one operating system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Programs {
    /// Plays a file.
    pub(super) plays: Option<Program>,
    /// Says words.
    pub(super) speaks: Option<Program>,
}

const VARIABLE: &str = "SIM1000_SOUND";
/// What Windows runs.
const PLAYS: &str = "(New-Object Media.SoundPlayer $env:SIM1000_SOUND).PlaySync()";
const SPEAKS: &str = "Add-Type -AssemblyName System.Speech; \
                      (New-Object Speech.Synthesis.SpeechSynthesizer).Speak($env:SIM1000_SOUND)";

impl Programs {
    /// Those of the system with this name, as Rust calls it.
    pub(super) fn of(system: &str) -> Self {
        let program = |name, arguments| {
            Some(Program {
                name,
                arguments,
                hears: Hears::Argument,
            })
        };
        let script = |script| {
            Some(Program {
                name: "powershell",
                arguments: script,
                hears: Hears::Variable,
            })
        };
        match system {
            "macos" => Self {
                plays: program("/usr/bin/afplay", &[]),
                speaks: program("/usr/bin/say", &[]),
            },
            "linux" => Self {
                plays: program("aplay", &["-q"]),
                speaks: program("spd-say", &["--wait"]),
            },
            "windows" => Self {
                plays: script(&["-NoProfile", "-Command", PLAYS]),
                speaks: script(&["-NoProfile", "-Command", SPEAKS]),
            },
            _ => Self {
                plays: None,
                speaks: None,
            },
        }
    }

    /// The one that makes this sound.
    pub(super) const fn of_the_sound(&self, sound: Sound) -> Option<Program> {
        match sound {
            Sound::Voice(_) => self.speaks,
            Sound::Warning | Sound::Caution | Sound::Altitude => self.plays,
        }
    }
}

impl Program {
    /// What makes the sound, with the tones in this folder.
    pub(super) fn command(self, sound: Sound, folder: &Path) -> Command {
        let mut command = Command::new(self.name);
        command.args(self.arguments);
        let what = match sound {
            Sound::Warning => folder.join(tones::WARNING).into_os_string(),
            Sound::Caution => folder.join(tones::CAUTION).into_os_string(),
            Sound::Altitude => folder.join(tones::ALTITUDE).into_os_string(),
            Sound::Voice(says) => says.words().into(),
        };
        match self.hears {
            Hears::Argument => command.arg(what),
            Hears::Variable => command.env(VARIABLE, what),
        };
        command
    }
}

#[cfg(test)]
mod tests;
