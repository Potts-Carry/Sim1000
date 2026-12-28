// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Why there is no aircraft.

use std::path::PathBuf;

use sim_pack::PackError;

/// Why the aircraft could not be made or written.
#[derive(Debug, thiserror::Error)]
pub enum AircraftError {
    /// The simulator's own aircraft does not load.
    #[error("the simulator's light single cannot be read")]
    Simulator(#[source] Box<PackError>),
    /// The simulator's aircraft has no list of liveries, by which this one tells what to leave out.
    #[error("the simulator's light single has no list of liveries")]
    NoLiveries,
    /// The simulator's aircraft lacks a file that this one needs.
    #[error("the simulator's light single has no file {path}")]
    Missing {
        /// The file, within the package.
        path: String,
    },
    /// The simulator's aircraft has a file that nobody has looked at for this one.
    #[error("the simulator's light single has a file that is not known here: {path}")]
    Unknown {
        /// The file, within the package.
        path: String,
    },
    /// The simulator's list of controls lacks one that this aircraft takes over.
    #[error("the simulator's light single has no control {id}")]
    NoControl {
        /// What the simulator calls it.
        id: &'static str,
    },
    /// The drawn model is another than the one that the screens were fitted into.
    #[error(
        "the panel was made for another model of the light single: {path} has the hash {found}"
    )]
    ModelChanged {
        /// The file, within the package.
        path: String,
        /// Its SHA-256, hexadecimal.
        found: String,
    },
    /// A file of the package could not be read or written as JSON.
    #[error("a file of the aircraft is no JSON or cannot be written as such")]
    Json(#[from] serde_json::Error),
    /// The simulator would refuse the aircraft that was made.
    #[error("the simulator refuses the aircraft with the screens")]
    Refused(#[source] Box<PackError>),
    /// A file or a folder could not be written.
    #[error("cannot write {}", path.display())]
    Write {
        /// The file or folder.
        path: PathBuf,
        /// What the system said.
        #[source]
        source: std::io::Error,
    },
}
