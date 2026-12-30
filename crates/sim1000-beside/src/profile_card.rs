// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Crew profile files stored on the SD card folder (`<card>/profiles/<NAME>.json`).

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use sim1000_avionics::setup::Setup;
use sim1000_avionics::setup::profiles::{ProfileCard, ProfileIoError, ProfileName};
use tracing::warn;

/// Subdirectory inside the SD card folder holding crew profile files.
pub const DIR_NAME: &str = "profiles";

/// Crew profile file storage backed by a folder on disk.
#[derive(Debug)]
pub struct FolderProfileCard {
    dir: PathBuf,
    names: Vec<ProfileName>,
}

impl FolderProfileCard {
    /// Opens the crew profile folder inside `card`, if `card` exists and is a directory.
    #[must_use]
    pub fn in_blocking(card: Option<&Path>) -> Option<Self> {
        let card = card?;
        if !card.is_dir() {
            return None;
        }
        let mut store = Self {
            dir: card.join(DIR_NAME),
            names: Vec::new(),
        };
        store.refresh_blocking();
        Some(store)
    }

    /// Re-reads the list of valid crew profile file names in the folder.
    pub fn refresh_blocking(&mut self) {
        self.names.clear();
        let Ok(entries) = fs::read_dir(&self.dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };
            if is_safe_name(stem)
                && let Ok(name) = ProfileName::new(stem)
            {
                self.names.push(name);
            }
        }
        self.names
            .sort_by(|left, right| left.as_str().cmp(right.as_str()));
    }

    fn path_for(&self, name: &ProfileName) -> Result<PathBuf, ProfileIoError> {
        if !is_safe_name(name) {
            return Err(ProfileIoError::InvalidName);
        }
        Ok(self.dir.join(format!("{}.json", name.as_str())))
    }
}

impl ProfileCard for FolderProfileCard {
    fn count(&self) -> usize {
        self.names.len()
    }

    fn name(&self, place: usize) -> Option<ProfileName> {
        self.names.get(place).copied()
    }

    fn has(&self, name: &ProfileName) -> bool {
        self.path_for(name).is_ok_and(|path| path.is_file())
    }

    fn read(&self, name: &ProfileName) -> Result<Setup, ProfileIoError> {
        let path = self.path_for(name)?;
        let bytes = fs::read(&path).map_err(|error| {
            if error.kind() == ErrorKind::NotFound {
                ProfileIoError::NotFound
            } else {
                warn!(file = %path.display(), %error, "crew profile could not be read");
                ProfileIoError::Failed
            }
        })?;
        serde_json::from_slice(&bytes).map_err(|error| {
            warn!(file = %path.display(), %error, "crew profile file could not be parsed");
            ProfileIoError::Failed
        })
    }

    fn write(
        &mut self,
        name: &ProfileName,
        setup: &Setup,
        overwrite: bool,
    ) -> Result<(), ProfileIoError> {
        let path = self.path_for(name)?;
        fs::create_dir_all(&self.dir).map_err(|error| {
            warn!(dir = %self.dir.display(), %error, "crew profile folder could not be created");
            ProfileIoError::Failed
        })?;
        let data = serde_json::to_vec_pretty(setup).map_err(|error| {
            warn!(%error, "crew profile could not be encoded");
            ProfileIoError::Failed
        })?;
        if overwrite {
            write_replacing(&path, &data)?;
        } else {
            write_new(&path, &data)?;
        }
        if !self.names.contains(name) {
            self.names.push(*name);
            self.names
                .sort_by(|left, right| left.as_str().cmp(right.as_str()));
        }
        Ok(())
    }
}

fn write_new(path: &Path, data: &[u8]) -> Result<(), ProfileIoError> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| {
            if error.kind() == ErrorKind::AlreadyExists {
                ProfileIoError::Exists
            } else {
                warn!(file = %path.display(), %error, "crew profile could not be created");
                ProfileIoError::Failed
            }
        })?;
    file.write_all(data)
        .and_then(|()| file.sync_all())
        .map_err(|error| {
            warn!(file = %path.display(), %error, "crew profile could not be written");
            ProfileIoError::Failed
        })
}

fn write_replacing(path: &Path, data: &[u8]) -> Result<(), ProfileIoError> {
    let tmp = path.with_extension("json.tmp");
    let wrote = (|| {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&tmp)?;
        file.write_all(data)?;
        file.sync_all()?;
        fs::rename(&tmp, path)
    })();
    if let Err(error) = wrote {
        if fs::remove_file(&tmp).is_err() {
            // Nothing to clean up when the temp file was never created.
        }
        warn!(file = %path.display(), %error, "crew profile could not be replaced");
        return Err(ProfileIoError::Failed);
    }
    Ok(())
}

fn is_safe_name(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name);
    let upper = stem.to_ascii_uppercase();
    let reserved = matches!(
        upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    );
    !name.is_empty()
        && !name.starts_with(' ')
        && !name.ends_with([' ', '.'])
        && name != "."
        && !name.contains("..")
        && !reserved
        && !name
            .chars()
            .any(|ch| ch.is_control() || matches!(ch, '/' | '\\' | ':' | '\0'))
}

#[cfg(test)]
mod tests;
