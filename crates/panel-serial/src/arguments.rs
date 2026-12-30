// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The command line of `panel-keys`.

use std::path::PathBuf;

use crate::units::Wanted;

/// How the program is called.
pub const USAGE: &str = "\
panel-keys [--list] [--port PORT]... [--speed 115200] [--file FILE]

Writes down what a hardware display unit sends when its keys are pressed and its knobs are turned. Press each
key and turn each knob both ways once, in any order, hold one key for three seconds, and turn one knob as fast
as you can. The key Enter on the keyboard ends it, and the report stands at the end of the file.

  --list   only lists the serial ports on USB and opens none
  --port   opens this port. Without it every unit is opened that is known by its USB numbers, and no other
           port. The option can be given several times
  --speed  bits in a second
  --file   the file to write, instead of panel-keys-<seconds since 1970>.txt in this folder

Nothing is ever written to a unit.";

/// What the command line asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked {
    /// To say how the program is called.
    Help,
    /// To list the ports.
    List,
    /// To write down what these units send.
    Capture {
        /// The units.
        wanted: Wanted,
        /// Where it is written.
        file: Option<PathBuf>,
    },
}

/// The command line is wrong.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum UsageError {
    /// This is no option.
    #[error("{0} is no option; --help says which there are")]
    Unknown(String),
    /// This option has nothing behind it, or nothing that it can use.
    #[error("{0} needs something behind it that it can use; --help says what")]
    Missing(String),
}

/// Reads what stands behind the name of the program.
pub fn parse(words: impl IntoIterator<Item = String>) -> Result<Asked, UsageError> {
    let mut wanted = Wanted::default();
    let mut file = None;
    let mut words = words.into_iter();
    while let Some(option) = words.next() {
        let mut behind = || words.next().filter(|word| !word.starts_with("--"));
        match option.as_str() {
            "--help" | "-h" => return Ok(Asked::Help),
            "--list" => return Ok(Asked::List),
            "--port" => wanted
                .ports
                .push(behind().ok_or(UsageError::Missing(option))?),
            "--speed" => {
                let speed = behind()
                    .and_then(|word| word.parse().ok())
                    .filter(|bits| *bits > 0);
                wanted.speed = speed.ok_or(UsageError::Missing(option))?;
            }
            "--file" => file = Some(behind().ok_or(UsageError::Missing(option))?.into()),
            _ => return Err(UsageError::Unknown(option)),
        }
    }
    Ok(Asked::Capture { wanted, file })
}

#[cfg(test)]
mod tests;
