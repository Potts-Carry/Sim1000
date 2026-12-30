// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The checklists that a host lends its deck: those of the user, or the example that comes with the program.

use std::fs;
use std::path::{Path, PathBuf};

use sim1000_avionics::checklists::{Checklists, ChecklistsError};
use tracing::{error, info};

const EXAMPLE: &str = include_str!("../data/checklists.txt");
/// What the log calls it.
const OF_THE_PROGRAM: &str = "the example of the program";
/// What the crew sees as its name.
const NAME: &str = "example";

/// Why there are no checklists.
#[derive(Debug, thiserror::Error)]
enum NoChecklists {
    #[error("{file} cannot be read")]
    File {
        file: PathBuf,
        source: std::io::Error,
    },
    #[error("{file} has no checklists")]
    Text {
        file: PathBuf,
        source: ChecklistsError,
    },
}

/// The checklists in the file that is the user's `own`, and without one the example. None: that file cannot be used.
/// The log says why, and the example does not take its place: the crew would follow lists that are not theirs.
#[must_use]
pub fn checklists_blocking(own: Option<&Path>) -> Option<Box<Checklists>> {
    match read_blocking(own) {
        Ok(lists) => {
            let from = own.unwrap_or(Path::new(OF_THE_PROGRAM)).display();
            let count = lists.lists().len();
            info!(%from, count, "checklists");
            Some(lists)
        }
        Err(why) => {
            let because = std::error::Error::source(&why).map(ToString::to_string);
            error!(%why, because, "there are no checklists");
            None
        }
    }
}

fn read_blocking(own: Option<&Path>) -> Result<Box<Checklists>, NoChecklists> {
    let file = own.unwrap_or(Path::new(OF_THE_PROGRAM)).to_path_buf();
    let text = match own {
        Some(own) => fs::read_to_string(own).map_err(|source| NoChecklists::File {
            file: file.clone(),
            source,
        })?,
        None => EXAMPLE.to_owned(),
    };
    let lists = Checklists::read(&text);
    let lists = lists.map_err(|source| NoChecklists::Text { file, source })?;
    let name = own
        .and_then(Path::file_stem)
        .map(|name| name.to_string_lossy());
    Ok(Box::new(lists.from_file(name.as_deref().unwrap_or(NAME))))
}

#[cfg(test)]
mod tests;
