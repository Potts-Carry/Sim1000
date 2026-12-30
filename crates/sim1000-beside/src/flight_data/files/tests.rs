// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;
use crate::flight_data::tests::{NAME, first, line, read};
use crate::folder::Folder;

fn write(files: &mut Files, lines: &[LoggedLine]) {
    for line in lines {
        files.write_blocking(line).unwrap();
    }
}

/// [2: ADD-229, ADD-231]
#[test]
fn each_line_goes_into_the_file_that_was_begun_last() {
    let folder = Folder::new("flight-data");
    let mut files = Files::new(folder.0.clone());
    write(&mut files, &[first("1"), line("2")]);
    // What is written can be read at once, and nothing more is needed for that when the program ends.
    assert_eq!(read(&folder, NAME), "Head\n1\n2\n");
    write(&mut files, &[line("3"), first("4"), line("5")]);
    assert_eq!(read(&folder, NAME), "Head\n1\n2\n3\n");
    assert_eq!(
        read(&folder, "log_210219_112408_KNPA-2.csv"),
        "Head\n4\n5\n"
    );
    assert_eq!(folder.count(), 2);
}

/// [2: ADD-321]
#[test]
fn a_file_of_an_earlier_flight_stays_as_it_is() {
    let folder = Folder::new("flight-data-kept");
    std::fs::write(folder.file(NAME), "mine").unwrap();
    write(&mut Files::new(folder.0.clone()), &[first("1")]);
    assert_eq!(read(&folder, NAME), "mine");
    assert_eq!(read(&folder, "log_210219_112408_KNPA-2.csv"), "Head\n1\n");
}

/// A file that is open can be written to when its folder is gone, and what is written to it is nowhere.
///
/// [2: ADD-321 failure]
#[test]
fn a_file_that_was_taken_away_is_written_no_more() {
    let folder = Folder::new("flight-data-taken");
    let inside = folder.file("card");
    std::fs::create_dir(&inside).unwrap();
    let mut files = Files::new(inside.clone());
    write(&mut files, &[first("1"), line("2")]);
    std::fs::remove_dir_all(&inside).unwrap();
    let error = files.write_blocking(&line("3")).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotFound);
    assert!(!inside.exists());
}
