// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_cockpit::NewFile;

use super::*;
use crate::folder::Folder;

const NAME: &str = "log_210219_112408_KNPA.csv";

fn line(line: &str) -> LoggedLine {
    LoggedLine {
        begins: None,
        line: line.to_owned(),
    }
}

/// The first line of a file of that name.
fn first(text: &str) -> LoggedLine {
    let begins = Some(NewFile {
        name: NAME.to_owned(),
        head: String::from("Head"),
    });
    LoggedLine {
        begins,
        ..line(text)
    }
}

fn card(folder: &Folder) -> FlightData {
    FlightData::in_blocking(Some(folder.0.clone()))
}

fn read(folder: &Folder, name: &str) -> String {
    std::fs::read_to_string(folder.file(name)).unwrap()
}

/// [2: ADD-229, ADD-231]
#[test]
fn each_line_goes_into_the_file_that_was_begun_last() {
    let folder = Folder::new("flight-data");
    let mut card = card(&folder);
    assert!(card.is_there());
    card.write_blocking([first("1"), line("2")].into_iter());
    // What is written can be read at once, and nothing more is needed for that when the program ends.
    assert_eq!(read(&folder, NAME), "Head\n1\n2\n");
    card.write_blocking([line("3"), first("4"), line("5")].into_iter());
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
    card(&folder).write_blocking([first("1")].into_iter());
    assert_eq!(read(&folder, NAME), "mine");
    assert_eq!(read(&folder, "log_210219_112408_KNPA-2.csv"), "Head\n1\n");
}

/// [2: ADD-233 failure]
#[test]
fn a_folder_that_is_gone_is_no_card() {
    assert!(!FlightData::in_blocking(None).is_there());
    let folder = Folder::new("flight-data-gone");
    let inside = folder.file("card");
    let missing = FlightData::in_blocking(Some(inside.clone()));
    assert!(!missing.is_there());
    assert!(!inside.exists());
    std::fs::create_dir(&inside).unwrap();
    let mut card = FlightData::in_blocking(Some(inside.clone()));
    card.write_blocking([first("1")].into_iter());
    std::fs::remove_dir_all(&inside).unwrap();
    card.write_blocking([first("2"), line("3")].into_iter());
    assert!(!card.is_there());
    assert!(!inside.exists());
}
