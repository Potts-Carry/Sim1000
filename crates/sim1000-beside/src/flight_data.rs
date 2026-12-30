// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The card that the data of the flight is written to, which is a folder.

use std::fs::{File, OpenOptions};
use std::io::{self, ErrorKind, Write as _};
use std::path::{Path, PathBuf};

use sim1000_cockpit::LoggedLine;
use tracing::{error, info, warn};

/// So many files of one name have a number behind it, and the next is refused: a simulator can begin the same flight
/// at the same time again and again.
const MOST_ALIKE: u32 = 999;

/// The card, and the file that is written.
#[derive(Debug, Default)]
pub struct FlightData {
    folder: Option<PathBuf>,
    file: Option<File>,
}

impl FlightData {
    /// A card in this `folder`. One that is not there is a card that nobody has put in: it is not made, so that
    /// nothing is written beside a card with a wrong name.
    pub fn in_blocking(folder: Option<PathBuf>) -> Self {
        let there = folder.filter(|folder| {
            let is_there = folder.is_dir();
            if !is_there {
                warn!(folder = %folder.display(), "there is no such folder for the data of the flight");
            }
            is_there
        });
        Self {
            folder: there,
            file: None,
        }
    }

    /// Whether there is a card to write to.
    pub const fn is_there(&self) -> bool {
        self.folder.is_some()
    }

    /// Writes these `lines`. When that fails, because the card is full or gone, there is no card any more.
    pub fn write_blocking(&mut self, lines: impl Iterator<Item = LoggedLine>) {
        for line in lines {
            let Some(folder) = self.folder.take() else {
                return;
            };
            match write_blocking(&folder, &mut self.file, &line) {
                Ok(()) => self.folder = Some(folder),
                Err(error) => {
                    self.file = None;
                    error!(folder = %folder.display(), %error, "the data of the flight is no longer written");
                }
            }
        }
    }
}

/// Writes a line into the `file`, or into the one that begins with it.
fn write_blocking(folder: &Path, file: &mut Option<File>, line: &LoggedLine) -> io::Result<()> {
    let mut text = String::new();
    if let Some(begins) = &line.begins {
        *file = Some(begin_blocking(folder, &begins.name)?);
        text.push_str(&begins.head);
        text.push('\n');
    }
    text.push_str(&line.line);
    text.push('\n');
    // Whole lines at once: what is on the card when the program is killed can be read.
    file.as_mut()
        .map_or(Ok(()), |file| file.write_all(text.as_bytes()))
}

/// Begins a file of this `name`, or of one that nobody has yet: what is on the card stays as it is.
fn begin_blocking(folder: &Path, name: &str) -> io::Result<File> {
    let (stem, ending) = name.rsplit_once('.').unwrap_or((name, ""));
    let others = (2..=MOST_ALIKE).map(|number| format!("{stem}-{number}.{ending}"));
    for name in std::iter::once(name.to_owned()).chain(others) {
        let path = folder.join(name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => {
                info!(file = %path.display(), "writes the data of the flight");
                return Ok(file);
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(ErrorKind::AlreadyExists.into())
}

#[cfg(test)]
mod tests;
