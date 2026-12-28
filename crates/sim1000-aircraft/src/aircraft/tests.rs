// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The simulator takes the aircraft, and a changed simulator gives a reason instead of an aircraft.

use sim_pack::{DirectoryPackageSource, SyspackManifest, VariantRegistry};

use super::*;

/// The simulator's light single, to be changed.
struct Base {
    manifest: SyspackManifest,
    files: BTreeMap<String, Vec<u8>>,
}

impl Base {
    fn new() -> Self {
        let package = sim_pack::builtin_c172s_package().unwrap();
        let manifest = package.manifest().clone();
        let paths = manifest.assets.keys();
        let files = paths
            .map(|path| (path.clone(), package.asset(path).unwrap().to_vec()))
            .collect();
        Self { manifest, files }
    }

    /// Puts a file in, with the hash that belongs to it.
    fn with(mut self, path: &str, bytes: &[u8]) -> Self {
        self.manifest.assets.insert(path.to_owned(), digest(bytes));
        self.files.insert(path.to_owned(), bytes.to_vec());
        self
    }

    /// Takes a file away.
    fn without(mut self, path: &str) -> Self {
        assert!(self.manifest.assets.remove(path).is_some());
        self.files.remove(path);
        self
    }

    fn made(self) -> Result<Aircraft, AircraftError> {
        let manifest = serde_json::to_vec(&self.manifest).unwrap();
        Aircraft::made_from(&MemoryPackageSource::new(manifest, self.files))
    }
}

/// A folder for one test, empty at its start and gone after it.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("{ID}-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&path).ok();
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

#[test]
fn the_simulator_takes_the_aircraft_from_its_folder_beside_its_own() {
    let folder = Folder::new("taken");
    let aircraft = Aircraft::of_the_simulator().unwrap();
    let own = aircraft.write_into(&folder.0).unwrap();
    assert_eq!(own, folder.0.join(ID));

    let mut registry = VariantRegistry::builtin().unwrap();
    assert_eq!(registry.import_variant_dir(&own).unwrap(), ID);
    let taken = registry.variant(ID).unwrap();
    assert!(taken.is_external);
    assert_eq!(taken.name, NAME);
    assert_eq!(taken.default_livery_id(), Some("plain"));
    // It is no variant of the aircraft that it was made from.
    assert_eq!(registry.families().last().unwrap().variant_ids, [ID]);
}

#[test]
fn it_flies_as_the_simulators_and_has_its_letters_for_the_switches() {
    let made = LoadedSyspack::load(&Aircraft::of_the_simulator().unwrap().source()).unwrap();
    let base = sim_pack::builtin_c172s_package().unwrap();
    // The simulator prints what is written in the cabin, and the card of the compass, from this pack.
    assert!(made.instrument_pack().is_some());
    assert_eq!(made.instrument_pack(), base.instrument_pack());
    let (made, base) = (made.manifest(), base.manifest());
    assert_eq!(made.dynamics, base.dynamics);
    assert_eq!(made.components, base.components);
    assert_eq!(made.controls, base.controls);
    assert_eq!(made.devices, base.devices);
    for path in KEPT {
        assert_eq!(made.assets[path], base.assets[path]);
    }
}

/// All of the simulator's controls but these three belong to its avionics.
#[test]
fn the_switches_of_the_simulators_aircraft_are_where_they_were() {
    let list = |package: &LoadedSyspack| -> Value {
        serde_json::from_slice(package.asset(CONTROLS_FILE).unwrap()).unwrap()
    };
    let switches = |list: &Value| -> Vec<Value> {
        let entries = list["controls"].as_array().unwrap().iter();
        let of_the_aircraft = entries.filter(|entry| entry["avionics"] != true);
        of_the_aircraft.cloned().collect()
    };
    let theirs = list(&sim_pack::builtin_c172s_package().unwrap());
    let made = LoadedSyspack::load(&Aircraft::of_the_simulator().unwrap().source()).unwrap();
    let ours = list(&made);
    assert_eq!(switches(&ours).len(), 3);
    assert_eq!(switches(&ours), switches(&theirs));
    assert_eq!(ours["schema_version"], theirs["schema_version"]);
}

#[test]
fn the_package_holds_the_notices_and_no_livery_of_the_simulator() {
    let aircraft = Aircraft::of_the_simulator().unwrap();
    let text = |path: &str| std::str::from_utf8(&aircraft.files[path]).unwrap();
    let notice = text(AIRFRAME_NOTICE_FILE);
    assert!(notice.starts_with("BSD 3-Clause License\n\nCopyright (c) "));
    assert!(notice.contains("must retain the above copyright notice"));
    let origin = text(ORIGIN_FILE);
    assert!(origin.contains(SIMULATOR_REVISION) && origin.contains("AGPL-3.0-or-later"));
    let pin = format!("Simulate\", rev = \"{SIMULATOR_REVISION}\"");
    assert!(include_str!("../../../../Cargo.toml").contains(&pin));

    let own = [
        MODEL_ROOT,
        CONTROLS_FILE,
        LIVERY_CATALOG_ASSET,
        livery::LIVERY_FILE,
        SET_FILE,
        AIRFRAME_NOTICE_FILE,
        ORIGIN_FILE,
    ];
    let mut expected = MODEL.map(|(path, _)| path).to_vec();
    expected.extend(KEPT);
    expected.extend(own);
    expected.sort_unstable();
    assert!(aircraft.files.keys().eq(expected));
}

#[test]
fn the_one_livery_has_no_name_of_the_simulators_liveries() {
    let base = sim_pack::builtin_c172s_package().unwrap();
    let theirs = base.livery_catalog().unwrap();
    let made = LoadedSyspack::load(&Aircraft::of_the_simulator().unwrap().source()).unwrap();
    let ours = made.livery_catalog().unwrap();
    assert_eq!(ours.aircraft_id, ID);
    assert_eq!(ours.liveries.len(), 1);
    let ours = ours.default_entry().unwrap();
    assert_eq!(ours.usd_root_layer.as_deref(), Some(MODEL_ROOT));
    assert_eq!(ours.usd_sublayers, [EQUIPMENT, AIRFRAME]);
    assert_eq!((ours.pilot.as_str(), ours.unit.as_str()), ("", ""));
    assert_eq!(ours.serial_number, "");
    for livery in &theirs.liveries {
        assert_ne!(livery.id, ours.id);
        assert_ne!(livery.tail_code, ours.tail_code);
    }
}

#[test]
fn a_changed_simulator_gives_a_reason_and_no_aircraft() {
    let refused = |base: Base| base.made().unwrap_err();
    assert!(Base::new().made().is_ok());

    for (path, _) in MODEL {
        let changed = refused(Base::new().with(path, b"another model"));
        assert!(
            matches!(&changed, AircraftError::ModelChanged { path: found, .. } if found == path),
            "{changed}"
        );
    }
    let more = refused(Base::new().with("fdm/engine.xml", b"<engine/>"));
    assert!(matches!(more, AircraftError::Unknown { path } if path == "fdm/engine.xml"));
    let less = refused(Base::new().without(CAMERA_VIEWS_ASSET));
    assert!(matches!(less, AircraftError::Missing { path } if path == CAMERA_VIEWS_ASSET));
    let without_controls = Base::new().without(CONTROLS_FILE);
    let less = refused(without_controls);
    assert!(matches!(less, AircraftError::Missing { path } if path == CONTROLS_FILE));
    let bare = refused(Base::new().without(LIVERY_CATALOG_ASSET));
    assert!(matches!(bare, AircraftError::NoLiveries));

    let mut damaged = Base::new();
    damaged.files.insert(CABIN.to_owned(), Vec::new());
    assert!(matches!(refused(damaged), AircraftError::Simulator(_)));
}

#[test]
fn a_folder_left_half_written_is_no_package_and_is_made_whole() {
    let folder = Folder::new("again");
    let aircraft = Aircraft::of_the_simulator().unwrap();
    let own = aircraft.write_into(&folder.0).unwrap();
    let load = || LoadedSyspack::load(&DirectoryPackageSource::new(&own));
    let first = load().unwrap();

    // The panel cannot be written where a folder of its name stands.
    let panel = own.join(MODEL_ROOT);
    std::fs::remove_file(&panel).unwrap();
    std::fs::create_dir(&panel).unwrap();
    let failed = aircraft.write_into(&folder.0).unwrap_err();
    assert!(matches!(failed, AircraftError::Write { path, .. } if path == panel));
    assert!(!own.join(MANIFEST_FILE).exists());
    assert!(load().is_err());

    std::fs::remove_dir(&panel).unwrap();
    aircraft.write_into(&folder.0).unwrap();
    assert_eq!(load().unwrap(), first);
}

/// [2: PFD-251]
#[test]
fn the_ranges_of_the_airspeed_are_those_of_the_simulators_aircraft() {
    let package = sim_pack::builtin_c172s_package().unwrap();
    let speeds: Value =
        serde_json::from_slice(package.asset(AIRSPEED_ENVELOPE_ASSET).unwrap()).unwrap();
    let ranges = sim1000_avionics::airspeed_ranges::OF_172S;
    for (name, ours) in [
        ("vs0_kt", ranges.low_to),
        ("vs1_kt", ranges.normal_from),
        ("vfe_kt", ranges.flaps_to),
        ("vno_kt", ranges.caution_from),
        ("vne_kt", ranges.never_exceed),
    ] {
        assert_eq!(speeds[name].as_f64(), Some(f64::from(ours)), "{name}");
    }
}

/// [2: PFD-254]
#[test]
fn the_speeds_that_a_crew_refers_to_are_those_of_the_simulators_aircraft() {
    let package = sim_pack::builtin_c172s_package().unwrap();
    let speeds: Value =
        serde_json::from_slice(package.asset(AIRSPEED_ENVELOPE_ASSET).unwrap()).unwrap();
    let ours = sim1000_avionics::speed_references::OF_THE_172S;
    for (speed, name) in ours.iter().zip(["vg_kt", "vr_kt", "vx_kt", "vy_kt"]) {
        let theirs = speeds[name].as_f64();
        assert_eq!(theirs, Some(f64::from(speed.first)), "{name}");
    }
}
