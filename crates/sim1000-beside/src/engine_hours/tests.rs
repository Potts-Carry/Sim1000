// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;
use crate::folder::Folder;

const HOUR: Duration = Duration::from_secs(3_600);

/// [2: EIS-023 normal]
#[test]
fn an_engine_goes_on_from_the_age_that_its_file_holds() {
    let folder = Folder::new("goes-on");
    let file = folder.file("engine");
    let mut hours = EngineHours::read_blocking(Some(&file)).unwrap();
    assert_eq!(hours.kept(), Duration::ZERO);
    hours.keep_blocking(HOUR);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "3600\n");
    let again = EngineHours::read_blocking(Some(&file)).unwrap();
    assert_eq!(again.kept(), HOUR);
    // Nothing stays beside it.
    assert_eq!(folder.count(), 1);
    // What a power cut left half written is not read, and does not stop the next time.
    std::fs::write(folder.file("engine.new"), "36").unwrap();
    let mut again = EngineHours::read_blocking(Some(&file)).unwrap();
    assert_eq!(again.kept(), HOUR);
    again.keep_blocking(HOUR * 2);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "7200\n");
    assert_eq!(folder.count(), 1);
}

#[test]
fn it_is_written_once_a_minute_and_at_the_end() {
    let folder = Folder::new("minute");
    let file = folder.file("engine");
    std::fs::write(&file, "3600").unwrap();
    let mut hours = EngineHours::read_blocking(Some(&file)).unwrap();
    let holds = || std::fs::read_to_string(&file).unwrap();
    hours.go_on_blocking(HOUR + Duration::from_millis(59_980));
    assert_eq!(holds(), "3600");
    hours.go_on_blocking(HOUR + Duration::from_secs(60));
    assert_eq!(holds(), "3660\n");
    hours.go_on_blocking(HOUR + Duration::from_secs(61));
    assert_eq!(holds(), "3660\n");
    hours.keep_blocking(HOUR + Duration::from_secs(61));
    assert_eq!(holds(), "3661\n");
}

/// The file of an engine that did not run is not touched.
#[test]
fn it_is_not_written_without_need() {
    let folder = Folder::new("need");
    let file = folder.file("engine");
    std::fs::write(&file, "3600").unwrap();
    let mut hours = EngineHours::read_blocking(Some(&file)).unwrap();
    hours.keep_blocking(HOUR + Duration::from_millis(980));
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "3600");
    let mut none = EngineHours::read_blocking(None).unwrap();
    none.keep_blocking(HOUR);
    assert_eq!(none.kept(), Duration::ZERO);
    assert_eq!(folder.count(), 1);
}

/// [2: EIS-023 invalid]
#[test]
fn a_file_with_something_else_is_refused_and_left_alone() {
    let folder = Folder::new("other");
    let file = folder.file("letter");
    for text in ["", "a letter", "-5", "12.5", "3600 7200"] {
        std::fs::write(&file, text).unwrap();
        let refused = EngineHours::read_blocking(Some(&file));
        assert!(
            matches!(refused, Err(EngineHoursError::Content(_))),
            "{text}"
        );
        assert_eq!(std::fs::read_to_string(&file).unwrap(), text);
    }
    let a_folder = EngineHours::read_blocking(Some(&folder.0));
    assert!(matches!(a_folder, Err(EngineHoursError::Read(..))));
}

/// [2: EIS-023 failure]
#[test]
fn a_file_that_cannot_be_written_does_not_end_the_flight() {
    let folder = Folder::new("nowhere");
    let file = folder.file("not-there/engine");
    let mut hours = EngineHours::read_blocking(Some(&file)).unwrap();
    hours.keep_blocking(HOUR);
    assert!(!file.exists());
    // It is not tried in every step, but when another minute is over.
    std::fs::create_dir(folder.file("not-there")).unwrap();
    hours.go_on_blocking(HOUR + Duration::from_secs(59));
    assert!(!file.exists());
    hours.go_on_blocking(HOUR + Duration::from_secs(60));
    assert!(file.exists());
}

/// A flight that is made up adds nothing to the age of a real engine.
#[test]
fn a_file_that_is_left_alone_is_read_and_never_written() {
    let folder = Folder::new("left-alone");
    let file = folder.file("engine");
    std::fs::write(&file, "7200\n").unwrap();
    let mut hours = EngineHours::read_blocking(Some(&file))
        .unwrap()
        .left_alone();
    assert_eq!(hours.kept(), HOUR * 2);
    hours.go_on_blocking(HOUR * 3);
    hours.keep_blocking(HOUR * 4);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "7200\n");
}
