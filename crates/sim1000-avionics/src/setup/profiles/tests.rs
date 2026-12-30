// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::format;

use super::*;
use crate::setup::{
    Backlight, Follows, Intensity, Lit, Pairing, PositionFormat, Storage, TemperatureUnit,
};
use crate::softkeys::Display;

extern crate std;

fn name(text: &str) -> ProfileName {
    ProfileName::new(text).unwrap()
}

/// The setup with this position format and this temperature.
fn setup(position: PositionFormat, temperature: TemperatureUnit) -> Setup {
    let mut setup = Setup::default();
    setup.units.position = position;
    setup.units.temperature = temperature;
    setup
}

const DAY: (PositionFormat, TemperatureUnit) = (PositionFormat::Seconds, TemperatureUnit::Celsius);
const NIGHT: (PositionFormat, TemperatureUnit) =
    (PositionFormat::Minutes, TemperatureUnit::Fahrenheit);

/// [2: SYS-325]
#[test]
fn a_new_one_has_the_settings_of_its_basis_and_none_goes_over_to_it() {
    let mut all = CrewProfiles::default();
    let mut set = setup(DAY.0, DAY.1);
    // What counts now is that of the active one, whatever it was when that began.
    let copy = all
        .create(name("COPY"), Basis::Of(Profile::Default), &set)
        .unwrap();
    let new = all.create(name("NEW"), Basis::Factory, &set).unwrap();
    assert_eq!((all.active(), set), (Profile::Default, setup(DAY.0, DAY.1)));
    all.activate(new, &mut set).unwrap();
    assert_eq!(set, Setup::default());
    all.activate(copy, &mut set).unwrap();
    assert_eq!(set, setup(DAY.0, DAY.1));
    // One that is not active is a basis with what was set while it was.
    set = setup(NIGHT.0, NIGHT.1);
    all.activate(Profile::Default, &mut set).unwrap();
    assert_eq!(set, setup(DAY.0, DAY.1));
    let third = all.create(name("THIRD"), Basis::Of(copy), &set).unwrap();
    all.activate(third, &mut set).unwrap();
    assert_eq!(set, setup(NIGHT.0, NIGHT.1));
}

/// What no page with profiles sets is the same with every one of them.
///
/// [2: SYS-466]
#[test]
fn another_profile_leaves_what_is_set_elsewhere() {
    let mut all = CrewProfiles::default();
    let mut set = Setup::default();
    let new = all.create(name("NEW"), Basis::Factory, &set).unwrap();
    set.storage = Storage::Temporary;
    set.dme = Pairing {
        follows: Follows::Hold,
        khz: Some(117_800),
    };
    let dimmed = Backlight::Manual(Intensity::LEAST);
    set.backlights.set(Display::Flight, Lit::Screen, dimmed);
    let before = set;
    all.activate(new, &mut set).unwrap();
    assert_eq!(set, before);
    // Neither is it brought back by the one that was active before it was set.
    set.storage = Storage::Normal;
    set.dme = Pairing {
        follows: Follows::Second,
        khz: Some(111_400),
    };
    all.activate(Profile::Default, &mut set).unwrap();
    assert_eq!(set.storage, Storage::Normal);
    assert_eq!(
        set.dme,
        Pairing {
            follows: Follows::Second,
            khz: Some(111_400),
        }
    );
}

/// [2: SYS-314 limit]
#[test]
fn there_are_25_and_no_more() {
    let mut all = CrewProfiles::default();
    let mut set = Setup::default();
    let new = |all: &mut CrewProfiles, place: usize| {
        all.create(
            name(&format!("P{place}")),
            Basis::Factory,
            &Setup::default(),
        )
    };
    for place in 0..25 {
        assert_eq!(new(&mut all, place), Ok(Profile::Own(place)));
    }
    assert_eq!(new(&mut all, 25), Err(ProfileRefusal::Full));
    assert_eq!((all.len(), all.is_empty()), (25, false));
    all.delete(Profile::Own(3), &mut set).unwrap();
    assert_eq!(new(&mut all, 25), Ok(Profile::Own(24)));
    assert_eq!(all.name(Profile::Own(3)), "P4");
}

/// [2: SYS-325 invalid] [2: SYS-467 invalid]
#[test]
fn a_name_has_a_letter_first_and_belongs_to_one_profile() {
    let mut all = CrewProfiles::default();
    let set = Setup::default();
    let mut new = |text: &str| all.create(name(text), Basis::Factory, &set);
    let whole = "ABCDEFGHIJKLMNOP";
    assert_eq!(new(whole), Ok(Profile::Own(0)));
    for (text, refusal) in [
        ("", ProfileRefusal::NoName),
        (" A", ProfileRefusal::NoName),
        (whole, ProfileRefusal::Taken),
        (DEFAULT_NAME, ProfileRefusal::Taken),
        // In the list on which a new one is based this stands for the settings of a new display.
        (FACTORY_NAME, ProfileRefusal::Taken),
    ] {
        assert_eq!(new(text), Err(refusal), "{text:?}");
    }
    let second = new("SECOND").unwrap();
    // One keeps its own name, and does not get that of another.
    assert_eq!(all.rename(second, name("SECOND")), Ok(()));
    assert_eq!(all.rename(second, name(whole)), Err(ProfileRefusal::Taken));
    assert_eq!(all.rename(second, name("2ND")), Ok(()));
    assert_eq!((all.name(second), all.len()), ("2ND", 2));
}

/// [2: SYS-327] [2: SYS-468]
#[test]
fn the_one_that_is_always_there_keeps_its_name_and_takes_over_from_a_deleted_one() {
    let mut all = CrewProfiles::default();
    let mut set = setup(DAY.0, DAY.1);
    let its = Profile::Default;
    assert_eq!(all.rename(its, name("A")), Err(ProfileRefusal::Lasting));
    assert_eq!(all.delete(its, &mut set), Err(ProfileRefusal::Lasting));
    let [first, second, third] =
        ["A", "B", "C"].map(|text| all.create(name(text), Basis::Factory, &set).unwrap());
    all.activate(second, &mut set).unwrap();
    set = setup(NIGHT.0, NIGHT.1);
    // The active one moves up behind one that goes, and stays active.
    all.delete(first, &mut set).unwrap();
    assert_eq!(
        (all.name(all.active()), set),
        ("B", setup(NIGHT.0, NIGHT.1))
    );
    // One behind it goes, and nothing changes.
    all.delete(second, &mut set).unwrap();
    assert_eq!(
        (all.name(all.active()), set),
        ("B", setup(NIGHT.0, NIGHT.1))
    );
    assert_eq!(all.delete(third, &mut set), Err(ProfileRefusal::Unknown));
    all.delete(first, &mut set).unwrap();
    assert_eq!((all.active(), set), (its, setup(DAY.0, DAY.1)));
    assert!(all.is_empty());
}
