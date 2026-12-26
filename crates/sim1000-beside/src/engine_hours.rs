// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The file with the time that the engine has been in service.
//!
//! X-Plane does not keep it from one flight to the next. The file holds whole seconds as a number, so that
//! a person can give the engine another age. Without a file the engine is new at every start.

use std::ffi::OsString;
use std::fs::File;
use std::io::{self, ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use tracing::warn;

/// How often it is written while the engine runs. So much is lost at most when the program is killed.
const EVERY: Duration = Duration::from_secs(60);

/// The file cannot be used. It is left as it is, since it may be another one than was meant.
#[derive(Debug, thiserror::Error)]
pub enum EngineHoursError {
    /// It cannot be read.
    #[error("{0} cannot be read")]
    Read(PathBuf, #[source] io::Error),
    /// It holds something else.
    #[error("{0} does not hold the seconds of an engine in service, as a whole number")]
    Content(PathBuf),
}

/// The time in service, and the file that keeps it if there is one.
#[derive(Debug)]
pub struct EngineHours {
    file: Option<PathBuf>,
    /// What the file holds.
    kept: Duration,
}

impl EngineHours {
    /// Reads `file`. An engine without one, or whose file is not there yet, is new.
    pub fn read_blocking(file: Option<&Path>) -> Result<Self, EngineHoursError> {
        let kept = file.map_or(Ok(Duration::ZERO), read_blocking)?;
        Ok(Self {
            file: file.map(Path::to_path_buf),
            kept,
        })
    }

    /// What the file held at the start, or holds since.
    pub const fn kept(&self) -> Duration {
        self.kept
    }

    /// Keeps the time `in_service` when enough has been added.
    pub fn go_on_blocking(&mut self, in_service: Duration) {
        if in_service.saturating_sub(self.kept) >= EVERY {
            self.keep_blocking(in_service);
        }
    }

    /// Keeps the time `in_service`. A disk that is full does not end a flight: it is tried again when as
    /// much has been added once more.
    pub fn keep_blocking(&mut self, in_service: Duration) {
        let Some(file) = &self.file else {
            return;
        };
        if in_service.as_secs() == self.kept.as_secs() {
            return;
        }
        self.kept = in_service;
        if let Err(error) = write_blocking(file, in_service) {
            warn!(file = %file.display(), %error, "the time of the engine in service is not kept");
        }
    }
}

fn read_blocking(file: &Path) -> Result<Duration, EngineHoursError> {
    match std::fs::read_to_string(file) {
        Ok(text) => {
            let seconds = text.trim().parse().map(Duration::from_secs);
            seconds.map_err(|_| EngineHoursError::Content(file.to_path_buf()))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Duration::ZERO),
        Err(error) => Err(EngineHoursError::Read(file.to_path_buf(), error)),
    }
}

/// Puts a finished file in the place of the old one. It is on the disk before it goes there, so that after a
/// power cut the old hours or the new ones are there, and never half of them.
fn write_blocking(file: &Path, in_service: Duration) -> io::Result<()> {
    let mut beside: OsString = file.as_os_str().to_owned();
    beside.push(".new");
    let mut finished = File::create(&beside)?;
    writeln!(finished, "{}", in_service.as_secs())?;
    finished.sync_all()?;
    // Windows does not move a file that is open.
    drop(finished);
    std::fs::rename(&beside, file)
}

#[cfg(test)]
mod tests;
