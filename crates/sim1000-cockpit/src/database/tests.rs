// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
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
