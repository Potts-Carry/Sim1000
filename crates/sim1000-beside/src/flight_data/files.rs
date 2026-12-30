// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The files on the card.

use std::fs::{File, OpenOptions};
use std::io::{self, ErrorKind, Write as _};
use std::path::{Path, PathBuf};

use sim1000_cockpit::LoggedLine;
use tracing::info;

/// So many files of one name have a number behind it, and the next is refused: a simulator can begin the same flight
/// at the same time again and again.
const MOST_ALIKE: u32 = 999;

/// The folder, and the file in it that is written.
#[derive(Debug)]
pub(super) struct Files {
    folder: PathBuf,
    begun: Option<Begun>,
}

/// A file that has begun.
#[derive(Debug)]
struct Begun {
    path: PathBuf,
    file: File,
}

impl Files {
    /// None has begun yet.
    pub(super) const fn new(folder: PathBuf) -> Self {
        Self {
            folder,
            begun: None,
        }
    }

    pub(super) fn folder(&self) -> &Path {
        &self.folder
    }

    /// Writes a line into the file that is written, or into the one that begins with it.
    pub(super) fn write_blocking(&mut self, line: &LoggedLine) -> io::Result<()> {
        let mut text = String::new();
        if let Some(begins) = &line.begins {
            self.begun = Some(Begun::in_blocking(&self.folder, &begins.name)?);
            text.push_str(&begins.head);
            text.push('\n');
        }
        text.push_str(&line.line);
        text.push('\n');
        // Whole lines at once: what is on the card when the program is killed can be read.
        self.begun
            .as_mut()
            .map_or(Ok(()), |begun| begun.write_blocking(&text))
    }
}

impl Begun {
    /// Begins a file of this `name`, or of one that nobody has yet: what is on the card stays as it is.
    fn in_blocking(folder: &Path, name: &str) -> io::Result<Self> {
        let (stem, ending) = name.rsplit_once('.').unwrap_or((name, ""));
        let others = (2..=MOST_ALIKE).map(|number| format!("{stem}-{number}.{ending}"));
        for name in std::iter::once(name.to_owned()).chain(others) {
            let path = folder.join(name);
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(file) => {
                    info!(file = %path.display(), "writes the data of the flight");
                    return Ok(Self { path, file });
                }
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
        Err(ErrorKind::AlreadyExists.into())
    }

    fn write_blocking(&mut self, text: &str) -> io::Result<()> {
        // A file that was taken away with its folder can still be written to where it is open, and nobody would ever
        // find what goes there.
        std::fs::metadata(&self.path)?;
        self.file.write_all(text.as_bytes())
    }
}

#[cfg(test)]
mod tests;
