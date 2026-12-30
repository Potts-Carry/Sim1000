// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Deck-level tests for the ADF receiver half of the ADF/DME tuning window.

use std::vec::Vec;

use avionics_base::cause::FaultKind;
use avionics_base::memory::Ident;
use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{
    Adf as AdfReading, Bearing, Dme as DmeReading, Kilohertz, Message, Range, Reading, Readings,
    Report as Fault, UnitKind,
};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::STEP;
use avionics_base::tuning::Tune;

use super::*;
use crate::bearings::adf::{AdfMode, DEFAULT_VOLUME_PCT, TITLE_ALONE, TITLE_BOTH, TuningField};
use crate::bearings::dme::DmeWindow;
use crate::flight_display::Window;
use crate::softkeys::Display;
use crate::softkeys::levels::Look;
use crate::unit::Act;

struct Rig {
    deck: Deck,
    now: Time,
    adf: Option<AdfReading>,
    dme: Option<DmeReading>,
    adf_failed: bool,
}

impl Rig {
    fn new() -> Self {
        Self {
            deck: Deck::default(),
            now: Time::START,
            adf: None,
            dme: None,
            adf_failed: false,
        }
    }

    fn adf_reading(khz: u32, is_on: bool, is_heard: bool, rel_deg: Option<f64>) -> AdfReading {
        let freq_range = Range::<Kilohertz>::new(190.0, 1_750.0).unwrap();
        let brg_range = Range::<Bearing>::new(0.0, 360.0).unwrap();
        AdfReading {
            khz: Reading::measured(f64::from(khz), freq_range),
            is_on: Reading::told(is_on),
            is_heard: Reading::told(is_heard),
            letters: if is_heard {
                Reading::told(Ident::new("NDB").unwrap())
            } else {
                Reading::no_data()
            },
            relative_bearing: rel_deg
                .map_or_else(Reading::no_data, |deg| Reading::measured(deg, brg_range)),
        }
    }

    fn dme_reading(khz: u32) -> DmeReading {
        let freq_range = Range::<Kilohertz>::new(108_000.0, 118_000.0).unwrap();
        DmeReading {
            khz: Reading::measured(f64::from(khz), freq_range),
            is_on: Reading::told(true),
            is_heard: Reading::told(true),
            ..DmeReading::default()
        }
    }

    fn step(&mut self, acts: &[Act]) {
        let now = self.now;
        self.now = now.after(STEP);
        let adf_msgs: Vec<_> = self
            .adf
            .into_iter()
            .map(|reading| Message::measured(now, UnitKind::Adf, 1, reading))
            .collect();
        let faults: Vec<_> = self
            .adf_failed
            .then(|| {
                Message::measured(
                    now,
                    UnitKind::Adf,
                    1,
                    Fault {
                        fault: Reading::told(FaultKind::Hardware),
                    },
                )
            })
            .into_iter()
            .collect();
        let dme_msgs: Vec<_> = self
            .dme
            .into_iter()
            .map(|reading| Message::measured(now, UnitKind::Dme, 1, reading))
            .collect();
        let readings = Readings {
            adfs: &adf_msgs,
            dmes: &dme_msgs,
            faults: &faults,
            ..Readings::NONE
        };
        let hands: Vec<_> = acts
            .iter()
            .copied()
            .map(|act| Hand {
                on: Display::Flight,
                act,
            })
            .collect();
        self.deck
            .step(
                now,
                HandedOver::new(Events::new().last(), &readings),
                &hands,
                &EmptyNavDb,
            )
            .unwrap();
    }

    fn slot_seven(&self) -> Option<(&'static str, Look)> {
        self.deck.flight_display().unwrap().unit.shown().softkeys[6]
            .map(|key| (key.label, key.look))
    }

    fn window(&self) -> Option<DmeWindow> {
        match self.deck.flight_display().unwrap().unit.shown().window {
            Some(Window::Dme(window)) => Some(window),
            _ => None,
        }
    }

    fn adf_asks(&self) -> Vec<Tune> {
        self.deck
            .asks()
            .filter(|ask| ask.radio.kind == UnitKind::Adf)
            .collect()
    }
}

/// Softkey 7 reflects which equipment is installed (`Missing`, `DME`, `ADF`, `ADF/DME`).
///
/// [2: SYS-201, CNS-098]
#[test]
fn softkey_seven_names_whichever_equipment_is_installed() {
    let mut none = Rig::new();
    none.step(&[]);
    assert_eq!(none.slot_seven(), None);

    let mut dme_only = Rig::new();
    dme_only.dme = Some(Rig::dme_reading(117_800));
    dme_only.step(&[]);
    assert_eq!(dme_only.slot_seven(), Some(("DME", Look::Plain)));

    let mut adf_only = Rig::new();
    adf_only.adf = Some(Rig::adf_reading(350, true, true, Some(45.0)));
    adf_only.step(&[]);
    assert_eq!(adf_only.slot_seven(), Some(("ADF", Look::Plain)));
    adf_only.step(&[Act::Softkey(7)]);
    assert_eq!(adf_only.window().unwrap().title, TITLE_ALONE);
    assert!(!adf_only.window().unwrap().has_dme);

    let mut both = Rig::new();
    both.adf = Some(Rig::adf_reading(350, true, true, Some(45.0)));
    both.dme = Some(Rig::dme_reading(117_800));
    both.step(&[]);
    assert_eq!(both.slot_seven(), Some(("ADF/DME", Look::Plain)));
    both.step(&[Act::Softkey(7)]);
    let window = both.window().unwrap();
    assert_eq!(window.title, TITLE_BOTH);
    assert!(window.has_dme);
}

/// Large knob moves across Standby, Mode, Volume, and DME Mode; PushFms toggles the cursor.
///
/// [2: CNS-014, CNS-100, CNS-101]
#[test]
fn tuning_window_steps_through_fields_and_toggles_cursor() {
    let mut rig = Rig::new();
    rig.adf = Some(Rig::adf_reading(350, true, true, Some(90.0)));
    rig.dme = Some(Rig::dme_reading(117_800));
    rig.step(&[]);
    rig.step(&[Act::Softkey(7)]);

    let win = rig.window().unwrap();
    assert_eq!(win.focus, TuningField::Standby);
    assert!(win.cursor_on);
    let adf = win.adf.unwrap();
    assert_eq!(adf.active_khz, Some(350));
    assert_eq!(adf.standby_khz, 190);
    assert_eq!(adf.mode, AdfMode::Adf);
    assert_eq!(adf.volume_pct, DEFAULT_VOLUME_PCT);

    rig.step(&[Act::LargeFms(1)]);
    assert_eq!(rig.window().unwrap().focus, TuningField::Mode);
    rig.step(&[Act::LargeFms(1)]);
    assert_eq!(rig.window().unwrap().focus, TuningField::Volume);
    rig.step(&[Act::LargeFms(1)]);
    assert_eq!(rig.window().unwrap().focus, TuningField::DmeMode);

    // PushFms toggles cursor off, ignoring knobs until pushed again.
    rig.step(&[Act::PushFms]);
    assert!(!rig.window().unwrap().cursor_on);
    rig.step(&[Act::LargeFms(-2)]);
    assert_eq!(rig.window().unwrap().focus, TuningField::DmeMode);
    rig.step(&[Act::PushFms]);
    assert!(rig.window().unwrap().cursor_on);
}

/// Digit entry validates `190..=1750`, CLR cancels, and ENT without edit swaps active/standby.
///
/// [2: CNS-102, CNS-103, CNS-104, CNS-106]
#[test]
fn standby_digit_entry_cancel_and_transfer() {
    let mut rig = Rig::new();
    rig.adf = Some(Rig::adf_reading(350, true, true, Some(30.0)));
    rig.step(&[]);
    rig.step(&[Act::Softkey(7)]);

    // Start editing 0190 -> bump thousands to 1190, then CLR reverts to 0190.
    rig.step(&[Act::SmallFms(1)]);
    assert_eq!(rig.window().unwrap().adf.unwrap().draft_khz, Some(1_190));
    rig.step(&[Act::Clear]);
    assert_eq!(rig.window().unwrap().adf.unwrap().draft_khz, None);
    assert_eq!(rig.window().unwrap().adf.unwrap().standby_khz, 190);

    // Enter 0290 (valid) and confirm.
    rig.step(&[Act::SmallFms(1)]); // start editing pos 0: 1190
    rig.step(&[Act::SmallFms(-1)]); // pos 0 back to 0: 0190
    rig.step(&[Act::LargeFms(1), Act::SmallFms(1)]); // pos 1 from 1 -> 2: 0290
    rig.step(&[Act::Enter]);
    assert_eq!(rig.window().unwrap().adf.unwrap().standby_khz, 290);

    // Enter 1890 (invalid, above 1750) -> rejected, standby stays 290.
    rig.step(&[Act::SmallFms(1)]); // 1290
    rig.step(&[Act::LargeFms(1), Act::SmallFms(6)]); // 1890
    rig.step(&[Act::Enter]);
    assert_eq!(rig.window().unwrap().adf.unwrap().standby_khz, 290);

    // Transfer 290 into active: asks ADF 1 for 290 kHz and puts old active 350 into standby.
    rig.step(&[Act::Enter]);
    assert_eq!(rig.window().unwrap().adf.unwrap().standby_khz, 350);
    let asks = rig.adf_asks();
    assert_eq!(asks.len(), 1);
    assert_eq!(asks[0].radio.number, 1);
    assert_eq!(asks[0].active, Some(Kilohertz(290.0)));
    assert_eq!(asks[0].standby, None);
}

/// Mode cycles ANT / ADF / ADF/BFO / ANT/BFO; volume steps by 5% and clamps 0..=100.
///
/// [2: CNS-107, CNS-108, CNS-109, CNS-110, CNS-111, CNS-112]
#[test]
fn mode_and_volume_adjust_and_clamp() {
    let mut rig = Rig::new();
    rig.adf = Some(Rig::adf_reading(350, true, true, Some(120.0)));
    rig.step(&[]);
    rig.step(&[Act::Softkey(7), Act::LargeFms(1)]);

    rig.step(&[Act::SmallFms(-5)]);
    assert_eq!(rig.window().unwrap().adf.unwrap().mode, AdfMode::Ant);
    assert!(!AdfMode::Ant.shows_bearing());
    rig.step(&[Act::SmallFms(2)]);
    assert_eq!(rig.window().unwrap().adf.unwrap().mode, AdfMode::AdfBfo);
    assert!(AdfMode::AdfBfo.shows_bearing());
    rig.step(&[Act::SmallFms(5)]);
    assert_eq!(rig.window().unwrap().adf.unwrap().mode, AdfMode::AntBfo);
    assert!(!AdfMode::AntBfo.shows_bearing());

    rig.step(&[Act::LargeFms(1), Act::SmallFms(20)]);
    assert_eq!(rig.window().unwrap().adf.unwrap().volume_pct, 100);
    rig.step(&[Act::SmallFms(-25)]);
    assert_eq!(rig.window().unwrap().adf.unwrap().volume_pct, 0);
}

/// A failed ADF receiver clears its reported active frequency and bearing.
#[test]
fn a_broken_adf_clears_its_active_frequency() {
    let mut rig = Rig::new();
    rig.adf = Some(Rig::adf_reading(350, true, true, Some(60.0)));
    rig.step(&[]);
    rig.step(&[Act::Softkey(7)]);
    assert_eq!(rig.window().unwrap().adf.unwrap().active_khz, Some(350));

    rig.adf_failed = true;
    rig.step(&[]);
    assert_eq!(rig.window().unwrap().adf.unwrap().active_khz, None);
    assert!(rig.adf_asks().is_empty());
}

/// CLR while the cursor flashes on standby sets the field to `0000.0`; ENT does not tune `0`.
///
/// [2: CNS-105]
#[test]
fn clear_while_cursor_flashes_sets_standby_to_zero() {
    let mut rig = Rig::new();
    rig.adf = Some(Rig::adf_reading(350, true, true, Some(45.0)));
    rig.step(&[]);
    rig.step(&[Act::Softkey(7)]);
    assert_eq!(rig.window().unwrap().adf.unwrap().standby_khz, 190);

    // CLR with cursor flashing on standby clears it to 0000.0 and keeps the window open.
    rig.step(&[Act::Clear]);
    let win = rig.window().unwrap();
    assert!(win.cursor_on);
    assert_eq!(win.adf.unwrap().standby_khz, 0);

    // ENT on 0000.0 does not request an invalid tune or alter standby.
    rig.step(&[Act::Enter]);
    assert_eq!(rig.window().unwrap().adf.unwrap().standby_khz, 0);
    assert!(rig.adf_asks().is_empty());

    // Entering a valid frequency from 0000.0 works normally.
    rig.step(&[Act::SmallFms(1), Act::Enter]);
    assert_eq!(rig.window().unwrap().adf.unwrap().standby_khz, 1_000);

    // CLR while the cursor is off closes the window without clearing standby.
    rig.step(&[Act::PushFms]);
    assert!(!rig.window().unwrap().cursor_on);
    rig.step(&[Act::Clear]);
    assert!(rig.window().is_none());

    // Reopening confirms standby stayed 1000; clearing twice sets 0000.0 then closes.
    rig.step(&[Act::Softkey(7)]);
    assert_eq!(rig.window().unwrap().adf.unwrap().standby_khz, 1_000);
    rig.step(&[Act::Clear]);
    assert_eq!(rig.window().unwrap().adf.unwrap().standby_khz, 0);
    rig.step(&[Act::Clear]);
    assert!(rig.window().is_none());
}
