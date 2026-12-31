// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The navigation database that a host gives its deck.

use std::fmt;
use std::io::ErrorKind;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use avionics_base::navdata::{Edition, EmptyNavDb, NavDb};
pub use avionics_navfiles::Folders;
use avionics_navfiles::open_blocking;
use avionics_navpacks::{Airspaces, Obstacles};
use sha2::{Digest, Sha256};
use tracing::{error, info, warn};

/// The compiled airspace archive published beside the other navigation packs.
const AIRSPACES: &str = "airspace.pmtiles";
/// Optional auxiliary airspace areas (radar service areas, veils, identification zones).
const AIRSPACE_AREAS: &str = "airspace_areas.json";
/// The authority's Digital Obstacle File published beside the other navigation packs.
const OBSTACLES: &str = "DOF.DAT";

/// A navigation database. The default has nothing in it.
pub struct Database(Box<dyn NavDb + Send + Sync>);

impl Database {
    /// This one.
    #[must_use]
    pub fn new(database: impl NavDb + Send + Sync + 'static) -> Self {
        Self(Box::new(database))
    }

    /// The navigation data of this computer that are in force by its clock: those in the folder
    /// that is `named`, or where the simulator and its flight bag keep theirs. The log says which
    /// they are, and until when they are good. It takes a moment, so a host does it before the
    /// flight.
    ///
    /// The clock is that of the computer and not that of the flight: a simulator may fly in
    /// another year, for which nobody has data.
    #[must_use]
    pub fn of_this_computer_blocking(named: Option<PathBuf>) -> Self {
        let folders = with_named(named, Folders::of_this_computer());
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let utc_s = now.map_or(0, |since| since.as_secs().cast_signed());
        Self::in_folders_blocking(&folders, utc_s)
    }

    /// Those in other `folders`, in force at `utc_s`, in seconds from 1970.
    #[must_use]
    pub fn in_folders_blocking(folders: &Folders, utc_s: i64) -> Self {
        let places = folders.places_blocking(utc_s);
        match open_blocking(&places, utc_s) {
            Ok(packs) => {
                let packs = packs
                    .with_airspaces(airspaces_blocking(&places))
                    .with_obstacles(obstacles_blocking(&places));
                tell(&packs, utc_s);
                Self::new(packs)
            }
            Err(error) => {
                error!(%error, "there are no navigation data");
                Self::default()
            }
        }
    }

    /// It as the deck takes it.
    #[must_use]
    pub fn get(&self) -> &dyn NavDb {
        &*self.0
    }
}

impl Default for Database {
    fn default() -> Self {
        Self::new(EmptyNavDb)
    }
}

impl fmt::Debug for Database {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Database").finish_non_exhaustive()
    }
}

/// Opens the first readable airspace archive in `places`, with optional auxiliary areas beside it.
fn airspaces_blocking(places: &[PathBuf]) -> Option<Airspaces> {
    for folder in places {
        let path = folder.join(AIRSPACES);
        if !path.is_file() {
            continue;
        }
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) => {
                warn!(path = %path.display(), %error, "the airspace archive cannot be read");
                continue;
            }
        };
        let mut airspaces = match Airspaces::read(&bytes) {
            Ok(airspaces) => airspaces,
            Err(error) => {
                warn!(path = %path.display(), %error, "the airspace archive is not used");
                continue;
            }
        };
        let areas_path = folder.join(AIRSPACE_AREAS);
        if areas_path.is_file() {
            match std::fs::read(&areas_path)
                .map_err(|error| error.to_string())
                .and_then(|json| {
                    airspaces
                        .add_areas(&json)
                        .map_err(|error| error.to_string())
                }) {
                Ok(effective) => info!(path = %areas_path.display(), effective, "airspace areas"),
                Err(error) => {
                    warn!(path = %areas_path.display(), error, "the airspace areas are not used");
                }
            }
        }
        info!(
            folder = %folder.display(),
            volumes = airspaces.len(),
            cycle = airspaces.cycle(),
            "airspaces"
        );
        return Some(airspaces);
    }
    warn!(?places, "there are no airspaces");
    None
}

/// Opens the first readable `DOF.DAT` obstacle file in `places`, verifying an optional `.sha256` sidecar.
fn obstacles_blocking(places: &[PathBuf]) -> Option<Obstacles> {
    for folder in places {
        let path = folder.join(OBSTACLES);
        if !path.is_file() {
            continue;
        }
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) => {
                warn!(path = %path.display(), %error, "the obstacle file cannot be read");
                continue;
            }
        };
        if !checksum_matches_blocking(&path, &bytes) {
            warn!(path = %path.display(), "the obstacle file checksum does not match");
            continue;
        }
        let obstacles = match Obstacles::read(&bytes) {
            Ok(obstacles) => obstacles,
            Err(error) => {
                warn!(path = %path.display(), %error, "the obstacle file is not used");
                continue;
            }
        };
        info!(
            folder = %folder.display(),
            obstacles = obstacles.len(),
            as_of = obstacles.as_of(),
            "obstacles"
        );
        return Some(obstacles);
    }
    warn!(?places, "there are no obstacles");
    None
}

/// Checks an optional `<path>.sha256` sidecar (`<hex>  <name>`). Returns `true` when absent or matching.
fn checksum_matches_blocking(path: &Path, bytes: &[u8]) -> bool {
    let mut beside = path.as_os_str().to_owned();
    beside.push(".sha256");
    let text = match std::fs::read_to_string(beside) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return true,
        Err(_) => return false,
    };
    let expected = text.split_whitespace().next().unwrap_or("");
    let digest = Sha256::digest(bytes);
    let actual: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    !expected.is_empty() && expected.eq_ignore_ascii_case(&actual)
}

/// A folder that this program was told goes before one that every program on the computer is told.
fn with_named(named: Option<PathBuf>, folders: Folders) -> Folders {
    Folders {
        named: named.or(folders.named),
        ..folders
    }
}

/// How far an edition can be trusted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Trust {
    InForce,
    NotYet,
    OutOfDate,
    /// Nobody can tell how long it is good.
    Undated,
}

fn trust(edition: &Edition<'_>, utc_s: i64) -> Trust {
    let begins = edition.effective_utc_s;
    let expires = edition.expires_utc_s;
    if edition.is_undated() {
        Trust::Undated
    } else if expires.is_some_and(|expires| utc_s >= expires) {
        Trust::OutOfDate
    } else if begins.is_some_and(|begins| utc_s < begins) {
        Trust::NotYet
    } else {
        Trust::InForce
    }
}

/// Says in the log which editions `database` has.
fn tell(database: &dyn NavDb, utc_s: i64) {
    let told = database.editions(&mut |edition| {
        let (of, until) = (edition.coverage, edition.expires);
        match trust(edition, utc_s) {
            Trust::Undated => warn!(
                of,
                "nobody can tell how long these navigation data are good"
            ),
            Trust::NotYet => {
                let from = edition.effective;
                warn!(of, from, "these navigation data are not in force yet");
            }
            Trust::OutOfDate => warn!(of, until, "these navigation data are out of date"),
            Trust::InForce => info!(of, until, "navigation data"),
        }
        ControlFlow::Continue(())
    });
    if let Err(error) = told {
        warn!(%error, "nobody can tell of which edition the navigation data are");
    }
}

#[cfg(test)]
mod airac_2613;
#[cfg(test)]
mod airac_2613_e2e;
#[cfg(test)]
mod tests;
