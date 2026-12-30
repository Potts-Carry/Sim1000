// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The programs of the operating systems that play a file and that speak.

use std::path::Path;
use std::process::Command;

use sim1000_avionics::setup::Voice;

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
    /// Says words with the voice of a woman.
    pub(super) female: Option<Program>,
    /// The same with that of a man.
    pub(super) male: Option<Program>,
}

const VARIABLE: &str = "SIM1000_SOUND";
/// What Windows runs.
const PLAYS: &str = "(New-Object Media.SoundPlayer $env:SIM1000_SOUND).PlaySync()";
/// The voices are asked for as a kind, of which it takes the best that there is.
const FEMALE: &str = "Add-Type -AssemblyName System.Speech; \
                      $voice = New-Object Speech.Synthesis.SpeechSynthesizer; \
                      $voice.SelectVoiceByHints('Female'); $voice.Speak($env:SIM1000_SOUND)";
const MALE: &str = "Add-Type -AssemblyName System.Speech; \
                    $voice = New-Object Speech.Synthesis.SpeechSynthesizer; \
                    $voice.SelectVoiceByHints('Male'); $voice.Speak($env:SIM1000_SOUND)";
/// What macOS runs. Its voices have names, and without the one that is asked for it says nothing; the crew hears the
/// voice of the computer then.
const SAMANTHA: &str =
    "/usr/bin/say -v Samantha \"$SIM1000_SOUND\" || exec /usr/bin/say \"$SIM1000_SOUND\"";
const DANIEL: &str =
    "/usr/bin/say -v Daniel \"$SIM1000_SOUND\" || exec /usr/bin/say \"$SIM1000_SOUND\"";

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
        let script = |name, script| {
            Some(Program {
                name,
                arguments: script,
                hears: Hears::Variable,
            })
        };
        match system {
            "macos" => Self {
                plays: program("/usr/bin/afplay", &[]),
                female: script("/bin/sh", &["-c", SAMANTHA]),
                male: script("/bin/sh", &["-c", DANIEL]),
            },
            "linux" => Self {
                plays: program("aplay", &["-q"]),
                female: program("spd-say", &["--wait", "--voice-type", "female1"]),
                male: program("spd-say", &["--wait", "--voice-type", "male1"]),
            },
            "windows" => Self {
                plays: script("powershell", &["-NoProfile", "-Command", PLAYS]),
                female: script("powershell", &["-NoProfile", "-Command", FEMALE]),
                male: script("powershell", &["-NoProfile", "-Command", MALE]),
            },
            _ => Self {
                plays: None,
                female: None,
                male: None,
            },
        }
    }

    /// The one that makes this sound, and says words with this voice.
    pub(super) const fn of_the_sound(&self, sound: Sound, voice: Voice) -> Option<Program> {
        match sound {
            Sound::Voice(_) => match voice {
                Voice::Female => self.female,
                Voice::Male => self.male,
            },
            Sound::Warning
            | Sound::Caution
            | Sound::Altitude
            | Sound::Disconnected
            | Sound::Tested => self.plays,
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
            Sound::Disconnected => folder.join(tones::DISCONNECTED).into_os_string(),
            Sound::Tested => folder.join(tones::TESTED).into_os_string(),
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
