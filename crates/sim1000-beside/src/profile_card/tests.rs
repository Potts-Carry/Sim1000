// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::fs;

use sim1000_avionics::setup::{Setup, TemperatureUnit};

use super::*;
use crate::folder::Folder;

fn name(raw: &str) -> ProfileName {
    ProfileName::new(raw).unwrap()
}

#[test]
fn round_trips_profiles_and_ignores_invalid_entries() {
    let folder = Folder::new("profile-card-rt");
    let mut card = FolderProfileCard::in_blocking(Some(&folder.0)).unwrap();
    assert_eq!(card.count(), 0);

    let mut first = Setup::default();
    first.units.temperature = TemperatureUnit::Fahrenheit;
    card.write(&name("BRAVO"), &first, false).unwrap();
    card.write(&name("ALPHA"), &Setup::default(), false)
        .unwrap();
    assert_eq!(card.count(), 2);
    assert_eq!(card.name(0).unwrap().as_str(), "ALPHA");
    assert_eq!(card.name(1).unwrap().as_str(), "BRAVO");
    assert!(card.has(&name("BRAVO")));
    assert_eq!(card.read(&name("BRAVO")).unwrap(), first);

    let dir = folder.0.join(DIR_NAME);
    fs::write(dir.join("notes.txt"), b"ignore").unwrap();
    fs::write(dir.join(" leading.json"), b"{}").unwrap();
    let reloaded = FolderProfileCard::in_blocking(Some(&folder.0)).unwrap();
    assert_eq!(reloaded.count(), 2);
}

#[test]
fn enforces_overwrite_atomic_replace_traversal_and_corrupt_json() {
    let folder = Folder::new("profile-card-faults");
    let mut card = FolderProfileCard::in_blocking(Some(&folder.0)).unwrap();
    let original = Setup::default();
    let mut replacement = Setup::default();
    replacement.units.temperature = TemperatureUnit::Fahrenheit;

    card.write(&name("PILOT"), &original, false).unwrap();
    assert_eq!(
        card.write(&name("PILOT"), &replacement, false),
        Err(ProfileIoError::Exists)
    );
    assert_eq!(card.read(&name("PILOT")).unwrap(), original);

    card.write(&name("PILOT"), &replacement, true).unwrap();
    assert_eq!(card.read(&name("PILOT")).unwrap(), replacement);

    for bad in [
        "../escape",
        "a/b",
        "a:b",
        "CON",
        "trail.",
        "trail ",
        " leading",
        "",
    ] {
        assert!(!is_safe_name(bad), "{bad:?}");
    }
    let bad = name("CORRUPT");
    fs::write(folder.0.join(DIR_NAME).join("CORRUPT.json"), b"{bad").unwrap();
    assert_eq!(card.read(&bad), Err(ProfileIoError::Failed));
}

#[test]
fn returns_none_without_existing_directory() {
    let folder = Folder::new("profile-card-missing");
    assert!(FolderProfileCard::in_blocking(None).is_none());
    let missing = folder.0.join("absent");
    assert!(FolderProfileCard::in_blocking(Some(&missing)).is_none());
}
