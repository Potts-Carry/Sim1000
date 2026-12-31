// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::path::Path;

use avionics_base::earth::LatLon;
use avionics_base::navdata::{Holds, NavDbError, PointKind};

use super::*;

const HERE: LatLon = LatLon::new(39.13, -75.47);

fn airports(database: &Database) -> Result<usize, NavDbError> {
    let mut airports = 0_usize;
    let asked = database
        .get()
        .nearest(PointKind::Airport, HERE, 9, &mut |_| {
            airports = airports.wrapping_add(1);
            ControlFlow::Continue(())
        });
    asked.map(|_| airports)
}

#[test]
fn a_deck_that_nobody_gives_a_database_has_none() {
    assert_eq!(airports(&Database::default()), Err(NavDbError::Missing));
}

#[test]
fn without_a_file_there_are_the_airports_that_the_program_carries() {
    let database = Database::in_folders_blocking(&Folders::default(), 1_798_102_860);
    assert_eq!(airports(&database), Ok(9));
}

/// A folder for a test, which goes with it.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let own = format!("sim1000-{name}-{}", std::process::id());
        let path = std::env::temp_dir().join(own);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

/// The published procedures lie beside the airports, and the deck can ask for them. Without that file it is told that
/// they are missing, and not that an airport has none.
#[test]
fn a_folder_with_published_procedures_gives_them_to_the_deck() {
    let folder = Folder::new("procedures");
    let folders = Folders {
        named: Some(folder.path().to_owned()),
        ..Folders::default()
    };
    let departures = || {
        let database = Database::in_folders_blocking(&folders, 1_798_102_860);
        let mut titles = Vec::new();
        let asked = database.get().procedures("QAAA", 9, &mut |head| {
            titles.push(head.title.to_owned());
            ControlFlow::Continue(())
        });
        asked.map(|_| titles)
    };
    assert_eq!(departures(), Err(NavDbError::Missing));
    let lines = [
        "HDR01FAACIFP18         P013200000022613",
        "SQQQP QAAAQQA        0          N40000000W075000000",
        "SQQQP QAAAQQDAWAYS45      010QAAA QQPA0        IF",
    ];
    let text = lines.map(|line| format!("{line:132}\r\n")).concat();
    std::fs::write(folder.path().join("FAACIFP18"), text).unwrap();
    assert_eq!(departures(), Ok(vec!["AWAYS4".to_owned()]));
}

/// What the user tells this program goes before what the computer tells all of them, and the rest stays.
#[test]
fn the_folder_that_the_user_names_is_the_one_that_counts() {
    let folder = |name: &str| Some(PathBuf::from(name));
    let of_computer = Folders {
        named: folder("of all"),
        of_programs: folder("programs"),
        home: folder("home"),
    };
    let both = with_named(folder("this"), of_computer.clone());
    let wanted = Folders {
        named: folder("this"),
        ..of_computer.clone()
    };
    assert_eq!(both, wanted);
    assert_eq!(with_named(None, of_computer.clone()), of_computer);
}

/// The log warns of all but the first.
#[test]
fn an_edition_is_in_force_from_the_second_in_which_it_begins_to_that_in_which_it_ends() {
    let ends = |expires_utc_s| Edition {
        holds: Holds::default(),
        effective_utc_s: Some(500),
        expires_utc_s,
        ..Edition::default()
    };
    for (expires, at, wanted) in [
        (Some(1_000), 999, Trust::InForce),
        (Some(1_000), 500, Trust::InForce),
        (Some(1_000), 499, Trust::NotYet),
        (Some(1_000), 1_000, Trust::OutOfDate),
        (None, 999, Trust::Undated),
    ] {
        assert_eq!(trust(&ends(expires), at), wanted);
    }
}

/// Missing or unreadable airspace archives are skipped without taking down the rest of the database.
#[test]
fn a_missing_or_damaged_airspace_archive_is_skipped() {
    let empty = Folder::new("airspaces-empty");
    assert!(airspaces_blocking(&[empty.path().to_owned()]).is_none());

    let damaged = Folder::new("airspaces-damaged");
    std::fs::write(damaged.path().join(AIRSPACES), b"not an airspace archive").unwrap();
    assert!(airspaces_blocking(&[damaged.path().to_owned()]).is_none());

    let folders = Folders {
        named: Some(damaged.path().to_owned()),
        ..Folders::default()
    };
    let database = Database::in_folders_blocking(&folders, 1_798_102_860);
    assert_eq!(airports(&database), Ok(9));
}

fn sample_dof_bytes() -> Vec<u8> {
    let heading = "  CURRENCY DATE = 11/26/26\n\
OAS#      V CO ST CITY             LATITUDE     LONGITUDE     OBSTACLE             AGL   AMSL LT ACC MAR FAA\n";
    let record = format!(
        "10-000123 O US DE {:<16} 39 45 30.00N 075 32 15.50W {:<18} 1 00310 00505 R 4 D M {:<14} A 2026123\n",
        "WILMINGTON", "TOWER", "1998AEA00512OE"
    );
    format!("{heading}{record}").into_bytes()
}

/// `DOF.DAT` loads with or without a matching `.sha256` sidecar, and corrupt or mismatched files are skipped.
#[test]
fn a_folder_with_obstacles_loads_and_verifies_optional_sha256() {
    let empty = Folder::new("dof-empty");
    assert!(obstacles_blocking(&[empty.path().to_owned()]).is_none());

    let valid = Folder::new("dof-valid");
    let bytes = sample_dof_bytes();
    let dof_path = valid.path().join(OBSTACLES);
    std::fs::write(&dof_path, &bytes).unwrap();
    let digest = Sha256::digest(&bytes);
    let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    std::fs::write(
        valid.path().join("DOF.DAT.sha256"),
        format!("{hex}  DOF.DAT\n"),
    )
    .unwrap();

    let folders = Folders {
        named: Some(valid.path().to_owned()),
        ..Folders::default()
    };
    let database = Database::in_folders_blocking(&folders, 1_798_102_860);
    let mut seen = 0_usize;
    let found = database
        .get()
        .obstacles(LatLon::new(39.76, -75.54), 5.0, 10, &mut |_| {
            seen = seen.wrapping_add(1);
            ControlFlow::Continue(())
        });
    assert!(found.is_ok());
    assert_eq!(seen, 1);

    // Mismatched checksum skips the file.
    let bad_sum = Folder::new("dof-bad-sum");
    std::fs::write(bad_sum.path().join(OBSTACLES), &bytes).unwrap();
    std::fs::write(
        bad_sum.path().join("DOF.DAT.sha256"),
        "0000000000000000000000000000000000000000000000000000000000000000  DOF.DAT\n",
    )
    .unwrap();
    assert!(obstacles_blocking(&[bad_sum.path().to_owned()]).is_none());

    // Corrupt obstacle file without sidecar is skipped without failing the database.
    let corrupt = Folder::new("dof-corrupt");
    std::fs::write(corrupt.path().join(OBSTACLES), b"not an obstacle file").unwrap();
    assert!(obstacles_blocking(&[corrupt.path().to_owned()]).is_none());
    let folders = Folders {
        named: Some(corrupt.path().to_owned()),
        ..Folders::default()
    };
    let database = Database::in_folders_blocking(&folders, 1_798_102_860);
    assert_eq!(airports(&database), Ok(9));
}
