// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew has set on the pages for that and the profiles under which it keeps such settings, in the file
//! `setup.json` of a folder. They are in one file since what is set belongs to one of the profiles.
//!
//! Without a folder it ends with the program. When something of the file cannot be read, all is as on a new
//! display, the crew is told of it, and the file is put aside: 02177-03b#system-messages.

use std::path::Path;
use std::time::Instant;

use avionics_memory::{MemoryFile, Remembered};
use serde::{Deserialize, Serialize};
use sim1000_avionics::setup::Setup;
use sim1000_avionics::setup::profiles::CrewProfiles;
use tracing::warn;

const NAME: &str = "setup";

/// What the file has. One without profiles is whole.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
struct Memory {
    #[serde(flatten)]
    setup: Setup,
    #[serde(default)]
    crew_profiles: CrewProfiles,
}

/// The setup at the start, and the file that keeps it if there is one.
#[derive(Debug)]
pub struct KeptSetup {
    file: Option<MemoryFile<Memory>>,
    begins: Memory,
    is_lost: bool,
}

impl Memory {
    fn of(setup: &Setup, profiles: &CrewProfiles) -> Self {
        Self {
            setup: *setup,
            crew_profiles: profiles.clone(),
        }
    }
}

impl KeptSetup {
    /// Reads the file in `folder`, which is made if it is not there.
    pub fn read_blocking(folder: Option<&Path>) -> Self {
        let mut kept = Self {
            file: folder.map(|folder| MemoryFile::in_folder(folder, NAME)),
            begins: Memory::default(),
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
                kept.begins = memory.clone();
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
        self.begins.setup
    }

    /// The profiles of the crew then.
    pub const fn profiles(&self) -> &CrewProfiles {
        &self.begins.crew_profiles
    }

    /// Whether there was a setup that could not be read.
    pub const fn is_lost(&self) -> bool {
        self.is_lost
    }

    /// Keeps both now and then, if they have changed.
    pub fn go_on_blocking(&mut self, now: Instant, setup: &Setup, profiles: &CrewProfiles) {
        if let Some(file) = &mut self.file {
            told(file.step_blocking(now, || Memory::of(setup, profiles)));
        }
    }

    /// Keeps both at the end.
    pub fn keep_blocking(&mut self, setup: &Setup, profiles: &CrewProfiles) {
        if let Some(file) = &mut self.file {
            told(file.keep_blocking(Memory::of(setup, profiles)));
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
