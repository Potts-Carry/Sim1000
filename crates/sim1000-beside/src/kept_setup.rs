// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew has set on the pages for that, in the file `setup.json` of a folder.
//!
//! Without a folder it ends with the program. When something of the file cannot be read, all is as on a new
//! display, the crew is told of it, and the file is put aside: 02177-03b#system-messages.

use std::path::Path;
use std::time::Instant;

use avionics_memory::{MemoryFile, Remembered};
use sim1000_avionics::setup::Setup;
use tracing::warn;

const NAME: &str = "setup";

/// The setup at the start, and the file that keeps it if there is one.
#[derive(Debug)]
pub struct KeptSetup {
    file: Option<MemoryFile<Setup>>,
    begins: Setup,
    is_lost: bool,
}

impl KeptSetup {
    /// Reads the file in `folder`, which is made if it is not there.
    pub fn read_blocking(folder: Option<&Path>) -> Self {
        let mut kept = Self {
            file: folder.map(|folder| MemoryFile::in_folder(folder, NAME)),
            begins: Setup::default(),
            is_lost: false,
        };
        if let Some(Err(error)) = folder.map(std::fs::create_dir_all) {
            warn!(?folder, %error, "there is no folder for what the crew sets");
        }
        let Some(file) = &mut kept.file else {
            return kept;
        };
        match file.read_blocking() {
            None => {}
            Some(Remembered {
                memory,
                damage: None,
                ..
            }) => {
                kept.begins = memory;
                file.begins_with(memory);
            }
            Some(Remembered {
                damage: Some(error),
                ..
            }) => {
                warn!(
                    error = &error as &dyn std::error::Error,
                    "what the crew had set is lost"
                );
                kept.is_lost = true;
            }
        }
        kept
    }

    /// The setup at the start of the program.
    pub const fn begins(&self) -> Setup {
        self.begins
    }

    /// Whether there was a setup that could not be read.
    pub const fn is_lost(&self) -> bool {
        self.is_lost
    }

    /// Keeps `setup` now and then, if it has changed.
    pub fn go_on_blocking(&mut self, now: Instant, setup: &Setup) {
        if let Some(file) = &mut self.file {
            told(file.step_blocking(now, || *setup));
        }
    }

    /// Keeps `setup` at the end.
    pub fn keep_blocking(&mut self, setup: &Setup) {
        if let Some(file) = &mut self.file {
            told(file.keep_blocking(*setup));
        }
    }
}

/// A disk that is full does not end a flight: it is tried again.
fn told(written: Result<(), avionics_memory::MemoryError>) {
    if let Err(error) = written {
        warn!(
            error = &error as &dyn std::error::Error,
            "what the crew has set is not kept"
        );
    }
}

#[cfg(test)]
mod tests;
