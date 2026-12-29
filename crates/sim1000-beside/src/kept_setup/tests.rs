// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::path::PathBuf;
use std::time::Duration;

use avionics_base::navdata::WantedSurface;
use avionics_base::readings::AltimeterSetting;
use sim1000_avionics::data_bar::Item;
use sim1000_avionics::setup::{
    ArrivalAlert, DataBar, NearAirports, North, PositionFormat, Qfe, QfeMode, QfeReference,
    ScaleChoice, Storage, TemperatureUnit, TimeFormat, TimeSetting, Transition, TransitionAlert,
    Units,
};

use super::*;
use crate::folder::Folder;

/// Each part otherwise than on a new display, and each number as far as the page lets it go.
fn all_else() -> Setup {
    Setup {
        units: Units {
            north: North::True,
            temperature: TemperatureUnit::Fahrenheit,
            position: PositionFormat::Seconds,
        },
        time: TimeSetting {
            format: TimeFormat::LocalTwelve,
            offset_min: -14 * 60,
        },
        transition: Transition {
            altitude: TransitionAlert {
                is_on: false,
                at: 50_000,
            },
            level: TransitionAlert {
                is_on: false,
                at: 500,
            },
        },
        arrival: ArrivalAlert {
            is_on: false,
            tenths_nm: 999,
        },
        data_bar: DataBar([
            Item::Bearing,
            Item::CrossTrack,
            Item::FuelOnBoard,
            Item::TimeOfArrival,
        ]),
        scale: ScaleChoice::ThreeTenths,
        near_airports: NearAirports {
            surface: WantedSurface::WaterOnly,
            runway_ft: 25_000,
        },
        storage: Storage::Temporary,
        qfe: Qfe::default(),
    }
}

/// What a program begins with that finds this `text`, and whether it says that something is lost.
fn found(folder: &Folder, text: &str) -> (Setup, bool) {
    std::fs::write(file(folder), text).unwrap();
    let kept = KeptSetup::read_blocking(Some(&folder.0));
    (kept.begins(), kept.is_lost())
}

fn file(folder: &Folder) -> PathBuf {
    folder.file("setup.json")
}

/// [2: SYS-446]
#[test]
fn what_the_crew_has_set_is_there_with_the_next_start() {
    let folder = Folder::new("setup");
    // The folder is made, and a new display has lost nothing.
    let inside = folder.file("memory");
    let begin = || KeptSetup::read_blocking(Some(&inside));
    let mut kept = begin();
    assert_eq!((kept.begins(), kept.is_lost()), (Setup::default(), false));
    kept.keep_blocking(&all_else());
    let kept = begin();
    assert_eq!((kept.begins(), kept.is_lost()), (all_else(), false));
}

/// The height above a field goes with the altimeter setting, which the program does not keep.
///
/// [2: SYS-446]
#[test]
fn heights_above_a_field_are_not_kept() {
    let folder = Folder::new("setup-qfe");
    let mut setup = all_else();
    setup.qfe = Qfe {
        reference: QfeReference::Destination,
        elevation_ft: Some(900),
        is_on: true,
    };
    let of_the_day = AltimeterSetting::Hectopascals { whole: 1_000 };
    assert_eq!(setup.qfe.mode(of_the_day), Some(QfeMode::Active));
    KeptSetup::read_blocking(Some(&folder.0)).keep_blocking(&setup);
    let kept = KeptSetup::read_blocking(Some(&folder.0));
    assert_eq!((kept.begins(), kept.is_lost()), (all_else(), false));
}

/// With a number just beyond what the page takes, or an item that there is not, all is lost.
///
/// [2: SYS-446 invalid] [2: ANN-109]
#[test]
fn a_file_with_what_the_crew_cannot_enter_is_lost() {
    let folder = Folder::new("setup-limits");
    KeptSetup::read_blocking(Some(&folder.0)).keep_blocking(&all_else());
    let whole = std::fs::read_to_string(file(&folder)).unwrap();
    assert_eq!(found(&folder, &whole), (all_else(), false));
    for (is, beyond) in [
        ("-840", "-841"),
        ("50000", "50001"),
        ("500}", "501}"),
        ("999", "1000"),
        ("25000", "25001"),
        ("\"CrossTrack\"", "\"Rain\""),
        ("}}", "}"),
    ] {
        assert!(whole.contains(is), "{is} in {whole}");
        let text = whole.replacen(is, beyond, 1);
        assert_eq!(found(&folder, &text), (Setup::default(), true), "{beyond}");
        // It is there for whoever wants to look into it, and the next one begins anew.
        let aside = folder.file("setup.unusable.json");
        assert_eq!(std::fs::read_to_string(aside).unwrap(), text);
        assert!(!file(&folder).exists());
    }
}

/// A file from before there was more to set is whole.
///
/// [2: SYS-446]
#[test]
fn what_a_file_does_not_name_is_as_on_a_new_display() {
    let folder = Folder::new("setup-less");
    let mut fahrenheit = Setup::default();
    fahrenheit.units.temperature = TemperatureUnit::Fahrenheit;
    let less = r#"{"units":{"temperature":"Fahrenheit"}}"#;
    assert_eq!(found(&folder, less), (fahrenheit, false));
}

/// Without a folder, and with one that cannot be, the program flies all the same.
///
/// [2: SYS-446 failure]
#[test]
fn a_folder_that_cannot_be_made_keeps_nothing_and_stops_nothing() {
    let folder = Folder::new("setup-nowhere");
    let taken = folder.file("taken");
    std::fs::write(&taken, "a file").unwrap();
    let inside = taken.join("memory");
    for place in [None, Some(inside.as_path())] {
        let mut kept = KeptSetup::read_blocking(place);
        let begun = Instant::now();
        kept.go_on_blocking(begun, &all_else());
        kept.go_on_blocking(begun + Duration::from_secs(60), &all_else());
        kept.keep_blocking(&all_else());
        assert_eq!(kept.begins(), Setup::default());
    }
    assert_eq!(folder.count(), 1);
}
