// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Importing and exporting crew profiles through a simulated card in the top slot.

use std::collections::BTreeMap;
use std::format;
use std::string::String;
use std::vec::Vec;

use super::*;
use crate::deck::Lent;
use crate::setup::profiles::{
    DEFAULT_NAME, EXPORT_DEFAULT_NAME, MOST, ProfileCard, ProfileIoError, ProfileName,
};
use crate::setup::{Setup, TemperatureUnit};
use crate::setup_page::{TransferKind, TransferLine, TransferNotice, TransferWindow};

const IMPORT: u8 = 8;
const EXPORT: u8 = 9;

#[derive(Debug, Default)]
struct FakeCard {
    files: BTreeMap<String, Setup>,
    fail_read: bool,
    fail_write: bool,
}

impl FakeCard {
    fn with_file(mut self, name: &str, setup: Setup) -> Self {
        self.files.insert(name.into(), setup);
        self
    }

    fn names(&self) -> Vec<&String> {
        self.files.keys().collect()
    }
}

impl ProfileCard for FakeCard {
    fn count(&self) -> usize {
        self.files.len()
    }

    fn name(&self, place: usize) -> Option<ProfileName> {
        self.names()
            .get(place)
            .and_then(|name| ProfileName::new(name).ok())
    }

    fn has(&self, name: &ProfileName) -> bool {
        self.files.contains_key(name.as_str())
    }

    fn read(&self, name: &ProfileName) -> Result<Setup, ProfileIoError> {
        if self.fail_read {
            return Err(ProfileIoError::Failed);
        }
        self.files
            .get(name.as_str())
            .copied()
            .ok_or(ProfileIoError::NotFound)
    }

    fn write(
        &mut self,
        name: &ProfileName,
        setup: &Setup,
        overwrite: bool,
    ) -> Result<(), ProfileIoError> {
        if self.fail_write {
            return Err(ProfileIoError::Failed);
        }
        if !overwrite && self.files.contains_key(name.as_str()) {
            return Err(ProfileIoError::Exists);
        }
        self.files.insert(name.as_str().into(), *setup);
        Ok(())
    }
}

impl Flight {
    fn set_up_with(&mut self, acts: &[Act], card: &mut FakeCard) {
        self.now = self.now.after(STEP);
        let handed = HandedOver::new(self.events.last(), &Readings::NONE);
        let hands: Vec<_> = acts
            .iter()
            .map(|act| Hand {
                on: Display::MultiFunction,
                act: *act,
            })
            .collect();
        let lent = Lent {
            profile_card: Some(card),
            ..Lent::default()
        };
        self.deck
            .step_with(self.now, handed, &hands, &EmptyNavDb, lent)
            .unwrap();
    }

    fn transfer(&self) -> Option<TransferWindow> {
        self.setup_page().profiles.transfer
    }
}

fn menu_choose(flight: &mut Flight, card: &mut FakeCard, target: &str) {
    flight.set_up_with(&[Act::Menu], card);
    for _ in 0..8 {
        let menu = flight.right().menu.as_ref().unwrap();
        if menu.chosen() == Some(target) {
            flight.set_up_with(&[Act::Enter], card);
            return;
        }
        flight.set_up_with(&[Act::SmallFms(1)], card);
    }
    panic!("menu option {target} not found");
}

/// [2: SYS-315] [2: SYS-330]
#[test]
fn empty_card_reports_no_crew_profile_files_and_closes() {
    let mut card = FakeCard::default();
    let mut flight = opened();
    flight.set_up_with(&[], &mut card);
    for slot in [IMPORT, EXPORT] {
        let key = flight.right().softkeys[usize::from(slot).saturating_sub(1)].unwrap();
        assert_eq!(key.look, Look::Plain);
    }
    flight.set_up_with(&[Act::Softkey(IMPORT)], &mut card);
    let shown = flight.transfer().unwrap();
    assert_eq!(shown.kind, TransferKind::Import);
    assert_eq!(shown.notice, Some((TransferNotice::NoFiles, true)));
    flight.set_up_with(&[Act::PushFms], &mut card);
    assert_eq!(flight.transfer(), None);

    menu_choose(&mut flight, &mut card, "Import Crew Profile");
    assert_eq!(
        flight.transfer().unwrap().notice,
        Some((TransferNotice::NoFiles, true))
    );
    flight.set_up_with(&[Act::Clear], &mut card);
    assert_eq!(flight.transfer(), None);
}

/// [2: SYS-321] [2: SYS-330] [2: SYS-332]
#[test]
fn import_loads_selected_profile_and_activates_it() {
    let mut alpha = Setup::default();
    alpha.units.temperature = TemperatureUnit::Fahrenheit;
    let mut card = FakeCard::default()
        .with_file("ALPHA", alpha)
        .with_file("BRAVO", fahrenheit());
    let mut flight = opened();
    flight.set_up_with(&[Act::Softkey(IMPORT)], &mut card);
    let shown = flight.transfer().unwrap();
    assert_eq!(shown.line, TransferLine::Do);
    assert_eq!(shown.profile.as_str(), "ALPHA");

    flight.set_up_with(&[Act::LargeFms(-1), Act::SmallFms(1)], &mut card);
    let list = flight.setup_page().profiles.list.unwrap();
    assert_eq!(list.all, 2);
    assert_eq!(list.chosen, 1);
    flight.set_up_with(&[Act::Enter, Act::Enter], &mut card);
    let shown = flight.transfer().unwrap();
    assert_eq!(shown.notice, Some((TransferNotice::ImportSucceeded, true)));
    assert_eq!(flight.setup_page().profiles.name.as_str(), "BRAVO");
    assert_eq!(
        flight.setup_page().setup.units.temperature,
        TemperatureUnit::Fahrenheit
    );
    flight.set_up_with(&[Act::PushFms], &mut card);
    assert_eq!(flight.transfer(), None);
}

/// [2: SYS-316] [2: SYS-331] [2: SYS-319] [2: SYS-320] [2: SYS-317]
#[test]
fn import_handles_overwrite_full_failure_and_invalid_name() {
    let mut card = FakeCard::default().with_file("PILOT", fahrenheit());
    let mut flight = opened();
    flight.set_up_with(&[Act::Softkey(IMPORT)], &mut card);
    flight.set_up_with(&[Act::Enter, Act::Enter], &mut card);
    assert_eq!(flight.setup_page().profiles.made, 1);

    // Cancel overwrite leaves original settings untouched.
    let updated = Setup::default();
    card.files.insert("PILOT".into(), updated);
    flight.set_up_with(&[Act::Softkey(IMPORT), Act::Enter], &mut card);
    assert_eq!(
        flight.transfer().unwrap().notice,
        Some((TransferNotice::OverwriteProfile, true))
    );
    flight.set_up_with(&[Act::LargeFms(1), Act::Enter], &mut card);
    assert!(flight.transfer().unwrap().notice.is_none());
    assert_eq!(
        flight.setup_page().setup.units.temperature,
        TemperatureUnit::Fahrenheit
    );

    // Confirm overwrite replaces settings.
    flight.set_up_with(&[Act::Enter, Act::Enter], &mut card);
    assert_eq!(
        flight.transfer().unwrap().notice,
        Some((TransferNotice::ImportSucceeded, true))
    );
    assert_eq!(
        flight.setup_page().setup.units.temperature,
        TemperatureUnit::Celsius
    );
    flight.set_up_with(&[Act::Enter], &mut card);

    // Read failure reports import failed.
    let mut bad = FakeCard::default().with_file("BROKEN", Setup::default());
    bad.fail_read = true;
    flight.set_up_with(&[Act::Softkey(IMPORT), Act::Enter], &mut bad);
    assert_eq!(
        flight.transfer().unwrap().notice,
        Some((TransferNotice::ImportFailed, true))
    );
    flight.set_up_with(&[Act::Enter, Act::Clear], &mut bad);

    // Invalid name reports invalid name.
    let mut reserved = FakeCard::default().with_file(DEFAULT_NAME, Setup::default());
    flight.set_up_with(&[Act::Softkey(IMPORT), Act::Enter], &mut reserved);
    assert_eq!(
        flight.transfer().unwrap().notice,
        Some((TransferNotice::InvalidName, true))
    );
}

/// [2: SYS-316] [2: SYS-319] [2: SYS-321]
#[test]
fn full_deck_refuses_new_import_before_read_but_allows_overwrite() {
    let mut flight = opened();
    let mut all = flight.deck.crew_profiles().clone();
    let mut setup = Setup::default();
    let pilot = ProfileName::new("PILOT").unwrap();
    all.import(pilot, setup, &mut setup, false).unwrap();
    for number in 1..MOST {
        let name = ProfileName::new(&format!("P{number}")).unwrap();
        all.import(name, setup, &mut setup, false).unwrap();
    }
    flight.deck.take_crew_profiles(&all);

    // Full deck refuses a new profile without reading it from the card.
    let mut extra = FakeCard::default().with_file("EXTRA", Setup::default());
    extra.fail_read = true;
    flight.set_up_with(&[Act::Softkey(IMPORT), Act::Enter], &mut extra);
    assert_eq!(
        flight.transfer().unwrap().notice,
        Some((TransferNotice::Full, true))
    );
    flight.set_up_with(&[Act::Enter, Act::Clear], &mut extra);

    // Overwriting an existing profile succeeds even when all 25 slots are used.
    let mut existing = FakeCard::default().with_file("PILOT", fahrenheit());
    flight.set_up_with(&[Act::Softkey(IMPORT), Act::Enter], &mut existing);
    assert_eq!(
        flight.transfer().unwrap().notice,
        Some((TransferNotice::OverwriteProfile, true))
    );
    flight.set_up_with(&[Act::Enter], &mut existing);
    assert_eq!(
        flight.transfer().unwrap().notice,
        Some((TransferNotice::ImportSucceeded, true))
    );
    assert_eq!(
        flight.setup_page().setup.units.temperature,
        TemperatureUnit::Fahrenheit
    );
}

/// [2: SYS-322] [2: SYS-323] [2: SYS-324] [2: SYS-333] [2: SYS-334] [2: SYS-335]
#[test]
fn export_uses_default_copy_prompts_overwrite_and_reports_failure() {
    let mut card = FakeCard::default();
    let mut flight = opened();
    let mut custom = Setup::default();
    custom.units.temperature = TemperatureUnit::Fahrenheit;
    flight.deck.take_setup(custom);

    menu_choose(&mut flight, &mut card, "Export Crew Profile");
    let shown = flight.transfer().unwrap();
    assert_eq!(shown.kind, TransferKind::Export);
    assert_eq!(shown.line, TransferLine::Do);
    assert_eq!(shown.profile.as_str(), DEFAULT_NAME);
    assert_eq!(shown.name.as_str(), EXPORT_DEFAULT_NAME);

    flight.set_up_with(&[Act::Enter], &mut card);
    assert_eq!(
        flight.transfer().unwrap().notice,
        Some((TransferNotice::ExportSucceeded, true))
    );
    assert_eq!(
        card.files
            .get(EXPORT_DEFAULT_NAME)
            .unwrap()
            .units
            .temperature,
        TemperatureUnit::Fahrenheit
    );
    flight.set_up_with(&[Act::Enter], &mut card);
    assert_eq!(flight.transfer(), None);

    // Export again asks overwrite; cancel preserves previous file.
    flight.deck.take_setup(Setup::default());
    flight.set_up_with(&[Act::Softkey(EXPORT), Act::Enter], &mut card);
    assert_eq!(
        flight.transfer().unwrap().notice,
        Some((TransferNotice::OverwriteFile, true))
    );
    flight.set_up_with(&[Act::Clear], &mut card);
    assert!(flight.transfer().unwrap().notice.is_none());
    assert_eq!(
        card.files
            .get(EXPORT_DEFAULT_NAME)
            .unwrap()
            .units
            .temperature,
        TemperatureUnit::Fahrenheit
    );
    flight.set_up_with(&[Act::Enter, Act::Enter], &mut card);
    assert_eq!(
        card.files
            .get(EXPORT_DEFAULT_NAME)
            .unwrap()
            .units
            .temperature,
        TemperatureUnit::Celsius
    );
    flight.set_up_with(&[Act::Enter], &mut card);

    // Write failure reports export failed.
    let mut fail = FakeCard::default();
    fail.fail_write = true;
    flight.set_up_with(&[Act::Softkey(EXPORT), Act::Enter], &mut fail);
    assert_eq!(
        flight.transfer().unwrap().notice,
        Some((TransferNotice::ExportFailed, true))
    );
}
