// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::path::PathBuf;
use std::time::Duration;

use avionics_base::navdata::{EmptyNavDb, WantedSurface};
use avionics_base::readings::{AltimeterSetting, Readings};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::{STEP, Time};
use sim1000_avionics::data_bar::Item;
use sim1000_avionics::deck::{Deck, Hand};
use sim1000_avionics::map::{
    AutoZoomSetup, CalloutSetup, LookAhead, MapRange, MapSetup, NorthUpAbove, Orientation, Symbol,
    Symbols, VectorSetup, ZoomedDisplays,
};
use sim1000_avionics::setup::profiles::MOST;
use sim1000_avionics::setup::{
    AirspaceAlerts, ArrivalAlert, Audio, Backlights, ChannelSpacing, DataBar, Follows, Headset,
    Lit, NearAirports, North, PageNavigation, Pairing, PositionFormat, Qfe, QfeMode, QfeReference,
    ScaleChoice, Storage, TemperatureUnit, TimeFormat, TimeSetting, Transition, TransitionAlert,
    Units, Voice,
};
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;

use super::*;
use crate::folder::Folder;

const HELD_DME: Pairing = Pairing {
    follows: Follows::Hold,
    khz: Some(115_300),
};

const ALL_AIRSPACES: AirspaceAlerts = AirspaceAlerts {
    buffer_ft: 500,
    class_b: true,
    class_c: true,
    class_d: true,
    restricted: true,
    military: true,
    other: true,
};

const OTHER_AUDIO: Audio = Audio {
    voice: Voice::Male,
    pilot: Headset {
        is_spatial: true,
        is_swapped: false,
    },
    copilot: Headset {
        is_spatial: false,
        is_swapped: true,
    },
};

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
        channels: ChannelSpacing::Narrow,
        pages: PageNavigation {
            changes_at_once: true,
            seconds: 10,
        },
        audio: OTHER_AUDIO,
        near_airports: NearAirports {
            surface: WantedSurface::WaterOnly,
            runway_ft: 25_000,
        },
        map: map_setup(),
        storage: Storage::Temporary,
        dme: HELD_DME,
        airspaces: ALL_AIRSPACES,
        qfe: Qfe::default(),
        backlights: Backlights::default(),
    }
}

fn map_setup() -> MapSetup {
    MapSetup {
        missed_approach: false,
        symbols: Symbols {
            compass_rose: false,
            low_airway: Symbol {
                is_on: true,
                longest: MapRange::SMALLEST,
            },
            ..Symbols::default()
        },
        orientation: Orientation::Heading,
        north_up_above: NorthUpAbove {
            is_on: true,
            range: MapRange::SMALLEST,
        },
        callouts: CalloutSetup {
            is_on: false,
            longest: MapRange::SMALLEST,
            has_all: true,
        },
        auto_zoom: AutoZoomSetup {
            is_on: true,
            displays: ZoomedDisplays::Flight,
            most_min: 999,
            least_min: 99,
            time_out_min: 98,
        },
        vectors: VectorSetup {
            track: true,
            look: LookAhead::TwentyMinutes,
            altitude: true,
            wind: true,
            fuel: true,
            reserve_min: 1_439,
        },
        ..MapSetup::default()
    }
}

/// What a program begins with that finds this `text`, and whether it says that something is lost.
fn found(folder: &Folder, text: &str) -> (Setup, bool) {
    std::fs::write(file(folder), text).unwrap();
    let kept = KeptSetup::read_blocking(Some(&folder.0));
    (kept.begins(), kept.is_lost())
}

/// A crew that has made no profile.
fn none() -> CrewProfiles {
    CrewProfiles::default()
}

/// The profiles of a deck on whose page the crew has made one of the name `A` and gone over to it.
fn one() -> CrewProfiles {
    let mut deck = Deck::default();
    let mut now = Time::START;
    let open = [Act::LargeFms(3), Act::SmallFms(3), Act::PushFms];
    let make = [
        Act::LargeFms(1),
        Act::Enter,
        Act::SmallFms(1),
        Act::Enter,
        Act::Enter,
        Act::LargeFms(1),
        Act::Enter,
    ];
    for act in open.into_iter().chain(make) {
        now = now.after(STEP);
        let hand = Hand {
            on: Display::MultiFunction,
            act,
        };
        let handed = HandedOver::new(Events::new().last(), &Readings::NONE);
        deck.step(now, handed, &[hand], &EmptyNavDb).unwrap();
    }
    let profiles = deck.crew_profiles().clone();
    assert_eq!(profiles.name(profiles.active()), "A");
    profiles
}

/// [2: SYS-470] [2: SYS-446]
#[test]
fn the_profiles_of_the_crew_are_there_with_the_next_start() {
    let folder = Folder::new("setup-profiles");
    let begin = || KeptSetup::read_blocking(Some(&folder.0));
    begin().keep_blocking(&all_else(), &one());
    let kept = begin();
    assert_eq!((kept.begins(), kept.is_lost()), (all_else(), false));
    assert_eq!(*kept.profiles(), one());
    // While the program runs they are written too, whichever of the two has changed.
    let mut kept = begin();
    let begun = Instant::now();
    kept.go_on_blocking(begun, &all_else(), &none());
    kept.go_on_blocking(begun + Duration::from_secs(60), &all_else(), &none());
    assert_eq!(*begin().profiles(), none());
}

/// The active one of the profiles has to be there. Without that nobody knows whose settings the rest are. Two of one
/// name could not be told apart, and nobody knows which of too many to leave out.
///
/// [2: SYS-470 invalid] [2: ANN-109]
#[test]
fn profiles_that_make_no_sense_are_lost() {
    let folder = Folder::new("setup-profiles-damaged");
    KeptSetup::read_blocking(Some(&folder.0)).keep_blocking(&all_else(), &one());
    let whole = std::fs::read_to_string(file(&folder)).unwrap();
    // The list of them has only the one.
    let begins = whole.find("\"own\":[").unwrap() + "\"own\":[".len();
    let ends = begins + whole[begins..].find("],\"active\"").unwrap();
    let one = &whole[begins..ends];
    let with = |names: &[String]| {
        let all = names.iter();
        let all =
            all.map(|name| one.replacen("\"name\":\"A\"", &format!("\"name\":\"{name}\""), 1));
        let all = all.collect::<Vec<_>>().join(",");
        format!("{}{all}{}", &whole[..begins], &whole[ends..])
    };
    let named = |count: usize| {
        (0..count)
            .map(|place| format!("P{place}"))
            .collect::<Vec<_>>()
    };
    assert_eq!(with(&["A".into()]), whole);
    let (_, is_lost) = found(&folder, &with(&named(MOST)));
    assert!(!is_lost);
    for damaged in [
        whole.replacen("\"active\":0", "\"active\":1", 1),
        with(&["".into()]),
        with(&["DEFAULT PROFILE".into()]),
        with(&["A".into(), "A".into()]),
        with(&named(MOST + 1)),
    ] {
        assert_ne!(damaged, whole);
        let (_, is_lost) = found(&folder, &damaged);
        assert!(is_lost, "{damaged}");
        let kept = KeptSetup::read_blocking(Some(&folder.0));
        assert_eq!(*kept.profiles(), none(), "{damaged}");
    }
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
    kept.keep_blocking(&all_else(), &none());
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
    KeptSetup::read_blocking(Some(&folder.0)).keep_blocking(&setup, &none());
    let kept = KeptSetup::read_blocking(Some(&folder.0));
    assert_eq!((kept.begins(), kept.is_lost()), (all_else(), false));
}

/// A screen that was turned down for the night is as light as it can be with the next start.
///
/// [2: SYS-465]
#[test]
fn the_light_of_the_displays_is_not_kept() {
    let mut deck = Deck::default();
    let acts = [Act::Menu, Act::SmallFms(1), Act::Enter, Act::LargeFms(-9)];
    let hands = acts.map(|act| Hand {
        on: Display::Flight,
        act,
    });
    let handed = HandedOver::new(Events::new().last(), &Readings::NONE);
    deck.step(Time::START.after(STEP), handed, &hands, &EmptyNavDb)
        .unwrap();
    let light = |setup: &Setup| {
        let screen = setup.backlights.intensity(Display::Flight, Lit::Screen);
        screen.light()
    };
    assert_eq!(light(deck.setup()), 0.1);
    let folder = Folder::new("setup-light");
    KeptSetup::read_blocking(Some(&folder.0)).keep_blocking(deck.setup(), &none());
    let kept = KeptSetup::read_blocking(Some(&folder.0));
    assert_eq!((light(&kept.begins()), kept.is_lost()), (1.0, false));
}

/// With a number just beyond what the page takes, or an item that there is not, all is lost.
///
/// [2: SYS-446 invalid] [2: ANN-109]
#[test]
fn a_file_with_what_the_crew_cannot_enter_is_lost() {
    let folder = Folder::new("setup-limits");
    KeptSetup::read_blocking(Some(&folder.0)).keep_blocking(&all_else(), &none());
    let whole = std::fs::read_to_string(file(&folder)).unwrap();
    assert_eq!(found(&folder, &whole), (all_else(), false));
    for (is, beyond) in [
        ("-840", "-841"),
        ("50000", "50001"),
        ("500}", "501}"),
        ("999", "1000"),
        ("25000", "25001"),
        ("\"seconds\":10", "\"seconds\":11"),
        ("\"seconds\":10", "\"seconds\":1"),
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
        kept.go_on_blocking(begun, &all_else(), &none());
        kept.go_on_blocking(begun + Duration::from_secs(60), &all_else(), &none());
        kept.keep_blocking(&all_else(), &none());
        assert_eq!(kept.begins(), Setup::default());
    }
    assert_eq!(folder.count(), 1);
}
