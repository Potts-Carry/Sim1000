// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The package: which files of the simulator's aircraft it keeps, and which are its own.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde_json::Value;
use sha2::{Digest, Sha256};
use sim_pack::{
    AIRSPEED_ENVELOPE_ASSET, AssetDigest, CALIBRATION_SUITE_ASSET, CAMERA_VIEWS_ASSET,
    LIVERY_CATALOG_ASSET, LoadedSyspack, MANIFEST_FILE, MemoryPackageSource,
    PITOT_STATIC_CALIBRATION_ASSET, PackageSource, STRUCTURAL_LANDMARKS_ASSET,
};

use crate::{AircraftError, livery, panel};

#[cfg(test)]
mod tests;

/// The name by which the simulator knows the aircraft, and that of its folder.
pub const ID: &str = "sim1000-light-single";
/// Its name for people.
pub(crate) const NAME: &str = "Light single with two displays";
/// The file that names the aircraft and its livery.
pub(crate) const SET_FILE: &str = "sim1000-light-single-set.xml";
/// The layer of the model with the panel. It stands on the two below.
pub(crate) const MODEL_ROOT: &str = "usd/two_displays.usda";
/// The simulator's layer with the equipment and, below it, the cabin.
pub(crate) const EQUIPMENT: &str = "usd/c172s_airframe.usda";
/// The simulator's airframe.
pub(crate) const AIRFRAME: &str = "usd/c172.usdc";
/// The paint of the simulator's aircraft and what is fitted on its outside.
const SKIN: &str = "usd/c172s_skin.usdc";
/// The simulator's cabin, with the switches below the panel and the glare shield above it.
const CABIN: &str = "usd/c172s_detail.usdc";
/// The panel of one of the simulator's liveries, whose bare sheet the screens stand on.
pub(crate) const SHEET: &str = "usd/n172sp_panel.usdc";

/// The model that the panel was made for: each file with its SHA-256. In another one the sheet and what is
/// screwed to it may stand elsewhere, and cut through the frames of the screens.
const MODEL: [(&str, &str); 5] = [
    (
        AIRFRAME,
        "f5904a4344cc7db3154861c291656384f277644c807c91535f703ea485a32b68",
    ),
    (
        EQUIPMENT,
        "7476c0dbcf07e3bfa54c99f44099200a1bc68de3faefeb82a641ec6f2b6ba58c",
    ),
    (
        SKIN,
        "081af8d54da18a514087bc0a0a5e65e0d710d7daa1c58a169fb9f0ccb1a7d928",
    ),
    (
        CABIN,
        "3c86155bdb40e948bf911b7ef2875984c169ee351570489977e02af06fcf24be",
    ),
    (
        SHEET,
        "4c2be7479390f6ee37b1d1315f4ba1753cc87f751c9e9d06b237c467dafafb01",
    ),
];

/// What else is kept: how the aircraft flies, its speeds and measures, and where cameras stand.
const KEPT: [&str; 6] = [
    "fdm/c172s.xml",
    STRUCTURAL_LANDMARKS_ASSET,
    AIRSPEED_ENVELOPE_ASSET,
    PITOT_STATIC_CALIBRATION_ASSET,
    CALIBRATION_SUITE_ASSET,
    CAMERA_VIEWS_ASSET,
];

/// Where the simulator looks for the places of the controls that a hand can work.
const CONTROLS_FILE: &str = "cockpit/controls.json";
/// What locks the controls of a parked aircraft. No layer of the simulator's model has it.
const PARKED: &str = "usd/c172s_parked.usdc";

/// Where the notice of the airframe's licence stands in the package.
const AIRFRAME_NOTICE_FILE: &str = "notices/airframe.txt";
/// The notice itself, which has to go along with the airframe.
const AIRFRAME_NOTICE: &str = include_str!("../notices/airframe.txt");
/// Where it is said what the package was made from.
const ORIGIN_FILE: &str = "notices/origin.txt";
/// The revision of the simulator that this crate is built with.
const SIMULATOR_REVISION: &str = "ba73a90fe26ebee897858b78d419ee78d4af9989";

/// An aircraft package that the simulator can load.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aircraft {
    manifest: Vec<u8>,
    files: BTreeMap<String, Vec<u8>>,
}

impl Aircraft {
    /// Makes the aircraft from the light single in the simulator's library.
    pub fn of_the_simulator() -> Result<Self, AircraftError> {
        Self::made_from(&sim_pack::builtin_c172s_source())
    }

    /// Makes the aircraft from the light single in `base`. Whatever is not as this crate knows it is
    /// an error, never an aircraft with half a panel.
    fn made_from(base: &dyn PackageSource) -> Result<Self, AircraftError> {
        let base =
            LoadedSyspack::load(base).map_err(|cause| AircraftError::Simulator(Box::new(cause)))?;
        let liveries = base.asset(LIVERY_CATALOG_ASSET);
        let liveries: Value = serde_json::from_slice(liveries.ok_or(AircraftError::NoLiveries)?)?;
        let own_liveries = livery::catalog(&liveries).ok_or(AircraftError::NoLiveries)?;
        let controls = base
            .asset(CONTROLS_FILE)
            .ok_or_else(missing(CONTROLS_FILE))?;
        let controls = panel::manifest(&serde_json::from_slice(controls)?)?;

        let mut files = kept_files(&base, &livery::texts(&liveries))?;
        for (path, bytes) in [
            (MODEL_ROOT, panel::layer().into_bytes()),
            (CONTROLS_FILE, serde_json::to_vec_pretty(&controls)?),
            (
                LIVERY_CATALOG_ASSET,
                serde_json::to_vec_pretty(&own_liveries)?,
            ),
            (livery::LIVERY_FILE, livery::description().into_bytes()),
            (SET_FILE, livery::set_file().into_bytes()),
            (AIRFRAME_NOTICE_FILE, AIRFRAME_NOTICE.as_bytes().to_vec()),
            (ORIGIN_FILE, origin().into_bytes()),
        ] {
            files.insert(path.to_owned(), bytes);
        }

        let mut manifest = base.manifest().clone();
        ID.clone_into(&mut manifest.id);
        NAME.clone_into(&mut manifest.name);
        env!("CARGO_PKG_VERSION").clone_into(&mut manifest.version);
        manifest.assets = files
            .iter()
            .map(|(path, bytes)| (path.clone(), digest(bytes)))
            .collect();
        let made = Self {
            manifest: serde_json::to_vec_pretty(&manifest)?,
            files,
        };
        LoadedSyspack::load(&made.source())
            .map_err(|cause| AircraftError::Refused(Box::new(cause)))?;
        Ok(made)
    }

    /// The package in memory, as the simulator reads it.
    #[must_use]
    pub fn source(&self) -> MemoryPackageSource {
        MemoryPackageSource::new(self.manifest.clone(), self.files.clone())
    }

    /// Writes the package into a folder of its own, named [`ID`], within `folder`, and says where
    /// that is. An older one there is replaced. The manifest goes first and comes last, so a folder
    /// that was left half written is no package.
    pub fn write_into(&self, folder: &Path) -> Result<PathBuf, AircraftError> {
        let own = folder.join(ID);
        let manifest = own.join(MANIFEST_FILE);
        match std::fs::remove_file(&manifest) {
            Err(cause) if cause.kind() != ErrorKind::NotFound => {
                return Err(unwritten(&manifest)(cause));
            }
            _ => {}
        }
        for (path, bytes) in &self.files {
            let path = own.join(path);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(unwritten(parent))?;
            }
            std::fs::write(&path, bytes).map_err(unwritten(&path))?;
        }
        std::fs::write(&manifest, &self.manifest).map_err(unwritten(&manifest))?;
        Ok(own)
    }
}

/// The files of `base` that the aircraft keeps. Left out are [`PARKED`], the list of the controls, which has
/// one of our own in its place, and the files that the list of liveries names among its `texts`. Anything
/// beyond that is an error.
fn kept_files(
    base: &LoadedSyspack,
    texts: &[&str],
) -> Result<BTreeMap<String, Vec<u8>>, AircraftError> {
    let mut files = BTreeMap::new();
    for path in MODEL.map(|(path, _)| path).into_iter().chain(KEPT) {
        let bytes = base.asset(path).ok_or_else(missing(path))?;
        files.insert(path.to_owned(), bytes.to_vec());
    }
    for (path, stated) in &base.manifest().assets {
        let left_out = [PARKED, CONTROLS_FILE, LIVERY_CATALOG_ASSET].contains(&path.as_str())
            || texts.contains(&path.as_str());
        if !left_out && !files.contains_key(path) {
            return Err(AircraftError::Unknown { path: path.clone() });
        }
        let known = MODEL.iter().find(|(name, _)| name == path);
        if known.is_some_and(|(_, hash)| *hash != stated.sha256) {
            return Err(AircraftError::ModelChanged {
                path: path.clone(),
                found: stated.sha256.clone(),
            });
        }
    }
    Ok(files)
}

/// What the manifest says of a file.
fn digest(bytes: &[u8]) -> AssetDigest {
    let hash = Sha256::digest(bytes);
    AssetDigest {
        sha256: hash.iter().map(|byte| format!("{byte:02x}")).collect(),
        size_bytes: bytes.len() as u64,
    }
}

/// What the package was made from and under which licence it stands.
fn origin() -> String {
    format!(
        "Made by sim1000-aircraft {} from the light single of the simulator Simulate,\n\
         https://github.com/SokolySystems/Simulate at revision\n\
         {SIMULATOR_REVISION}.\n\n\
         Changed: on the sheet of the panel stand three screens with keys and knobs, and no dials or\n\
         radios;\n\
         the liveries are replaced by a plain one; the name, the list of the controls and that of the\n\
         files are new.\n\n\
         Licence: AGPL-3.0-or-later, as that of the simulator, https://www.gnu.org/licenses/agpl-3.0.\n\
         {AIRFRAME} has a licence of its own, see {AIRFRAME_NOTICE_FILE}.\n",
        env!("CARGO_PKG_VERSION"),
    )
}

/// The error for a file that the simulator's aircraft lacks.
fn missing(path: &str) -> impl FnOnce() -> AircraftError {
    || AircraftError::Missing {
        path: path.to_owned(),
    }
}

/// The error for a file or folder that could not be written.
fn unwritten(path: &Path) -> impl FnOnce(std::io::Error) -> AircraftError + use<> {
    let path = path.to_owned();
    move |source| AircraftError::Write { path, source }
}
