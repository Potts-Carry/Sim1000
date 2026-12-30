// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Deck-level tests for the DME information window, tuning window, and pairing.

use std::vec::Vec;

use avionics_base::cause::FaultKind;
use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{
    Dme as DmeReading, Kilohertz, Message, NauticalMiles, Picture, Radio, Range, Reading, Readings,
    Report as Fault, Unit, UnitKind, Volts,
};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::STEP;
use avionics_base::tuning::Tune;

use super::*;
use crate::bearings::adf::TuningField;
use crate::bearings::dme::{DmeInfo, DmeWindow, TITLE};
use crate::flight_display::Window;
use crate::setup::{Follows, Pairing, Setup};
use crate::softkeys::Display;
use crate::unit::Act;

struct Rig {
    deck: Deck,
    now: Time,
    nav: [Option<u32>; 2],
    dme: Option<DmeReading>,
}

impl Rig {
    fn new() -> Self {
        Self {
            deck: Deck::default(),
            now: Time::START,
            nav: [Some(117_800), Some(111_400)],
            dme: None,
        }
    }

    fn dme_reading(
        khz: Option<u32>,
        is_on: bool,
        is_heard: bool,
        dist_nm: Option<f64>,
    ) -> DmeReading {
        let freq_range = Range::<Kilohertz>::new(108_000.0, 118_000.0).unwrap();
        let dist_range = Range::<NauticalMiles>::new(0.0, 400.0).unwrap();
        DmeReading {
            khz: khz.map_or_else(Reading::no_data, |k| {
                Reading::measured(f64::from(k), freq_range)
            }),
            is_on: Reading::told(is_on),
            is_heard: Reading::told(is_heard),
            distance: dist_nm.map_or_else(Reading::no_data, |d| Reading::measured(d, dist_range)),
            ..DmeReading::default()
        }
    }

    fn step(&mut self, acts: &[Act]) {
        let now = self.now;
        self.now = self.now.after(STEP);
        let freq_range = Range::<Kilohertz>::new(108_000.0, 118_000.0).unwrap();
        let volt_range = Range::<Volts>::new(0.0, 40.0).unwrap();
        let nav_msgs = [1_u8, 2_u8].map(|num| {
            let active = self
                .nav
                .get(usize::from(num.saturating_sub(1)))
                .copied()
                .flatten();
            Message::measured(
                now,
                UnitKind::Nav,
                num,
                Radio {
                    active: active.map_or_else(Reading::no_data, |k| {
                        Reading::measured(f64::from(k), freq_range)
                    }),
                    standby: Reading::no_data(),
                    ..Radio::default()
                },
            )
        });
        let pfd = Message::measured(
            now,
            UnitKind::Display,
            1,
            avionics_base::readings::Display {
                picture: Reading::told(Picture::Shown),
                supply: Reading::measured(28.0, volt_range),
            },
        );
        let dme_msgs: Vec<Message<DmeReading>> = self
            .dme
            .into_iter()
            .map(|reading| Message::measured(now, UnitKind::Dme, 1, reading))
            .collect();
        let readings = Readings {
            displays: &[pfd],
            radios: &nav_msgs,
            dmes: &dme_msgs,
            ..Readings::NONE
        };
        let hands: Vec<Hand> = acts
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

    fn press_label(&mut self, label: &str) {
        let slot = self
            .deck
            .flight_display()
            .unwrap()
            .unit
            .shown()
            .softkeys
            .iter()
            .position(|key| key.is_some_and(|key| key.label == label))
            .map(|idx| u8::try_from(idx.saturating_add(1)).unwrap())
            .unwrap();
        self.step(&[Act::Softkey(slot)]);
    }

    fn has_label(&self, label: &str) -> bool {
        self.deck
            .flight_display()
            .unwrap()
            .unit
            .shown()
            .softkeys
            .iter()
            .any(|key| key.is_some_and(|key| key.label == label))
    }

    fn dme_info(&self) -> Option<DmeInfo> {
        self.deck
            .flight_display()
            .unwrap()
            .unit
            .shown()
            .stations
            .dme
    }

    fn dme_window(&self) -> Option<DmeWindow> {
        match self.deck.flight_display().unwrap().unit.shown().window {
            Some(Window::Dme(window)) => Some(window),
            _ => None,
        }
    }

    fn dme_asks(&self) -> Vec<Tune> {
        self.deck
            .asks()
            .filter(|tune| {
                tune.radio
                    == Unit {
                        kind: UnitKind::Dme,
                        number: 1,
                    }
            })
            .collect()
    }
}

/// Without a DME reading the softkeys stay hidden; once heard, slot 7 reads DME.
///
/// [2: SYS-191, PFD-115]
#[test]
fn dme_is_hidden_until_heard_from_and_toggles_via_pfd_opt() {
    let mut rig = Rig::new();
    rig.step(&[]);
    assert!(!rig.has_label("DME"));
    assert!(!rig.has_label("ADF/DME"));
    rig.press_label("PFD Opt");
    assert!(!rig.has_label("DME"));

    // Now the unit answers.
    rig.dme = Some(Rig::dme_reading(Some(117_800), true, true, Some(43.3)));
    rig.step(&[]);
    assert!(rig.has_label("DME"));
    assert_eq!(rig.dme_info(), None);

    rig.press_label("DME");
    assert_eq!(
        rig.dme_info(),
        Some(DmeInfo {
            mode: Follows::First,
            khz: Some(117_800),
            distance_nm: Some(43.3),
        })
    );

    rig.press_label("DME");
    assert_eq!(rig.dme_info(), None);
}

/// Invalid, off, unheard, or mismatched DME shows dashes for distance while reporting its own frequency.
///
/// [2: PFD-113] [2: PFD-114 invalid] [2: PFD-114 failure]
#[test]
fn dme_shows_dashes_when_invalid_off_unheard_or_mismatched() {
    let mut rig = Rig::new();
    rig.dme = Some(Rig::dme_reading(Some(117_800), true, true, Some(43.3)));
    rig.step(&[]);
    rig.press_label("PFD Opt");
    rig.press_label("DME");

    // Mismatched frequency: show device's actual frequency, distance blanked.
    rig.dme = Some(Rig::dme_reading(Some(110_000), true, true, Some(12.0)));
    rig.step(&[]);
    assert_eq!(
        rig.dme_info(),
        Some(DmeInfo {
            mode: Follows::First,
            khz: Some(110_000),
            distance_nm: None,
        })
    );

    // Powered off: both frequency and distance blanked.
    rig.dme = Some(Rig::dme_reading(Some(117_800), false, true, Some(43.3)));
    rig.step(&[]);
    assert_eq!(
        rig.dme_info(),
        Some(DmeInfo {
            mode: Follows::First,
            khz: None,
            distance_nm: None,
        })
    );

    // On but unheard: frequency shown, distance blanked.
    rig.dme = Some(Rig::dme_reading(Some(117_800), true, false, Some(43.3)));
    rig.step(&[]);
    assert_eq!(
        rig.dme_info(),
        Some(DmeInfo {
            mode: Follows::First,
            khz: Some(117_800),
            distance_nm: None,
        })
    );

    // Missing message after being installed: stays installed and shows dashes.
    rig.dme = None;
    rig.step(&[]);
    assert_eq!(
        rig.dme_info(),
        Some(DmeInfo {
            mode: Follows::First,
            khz: None,
            distance_nm: None,
        })
    );
}

/// DME emits a single Tune when desired frequency differs from reported, follows NAV1/NAV2, and holds on HOLD.
///
/// [2: CNS-099, CNS-113, CNS-114, CNS-115]
#[test]
fn dme_follows_nav1_nav2_and_holds_and_tunes_once_per_mismatch() {
    let mut rig = Rig::new();
    rig.dme = Some(Rig::dme_reading(Some(117_800), true, true, Some(43.3)));
    rig.step(&[]);
    assert!(rig.dme_asks().is_empty());

    // Change NAV1 active: emits one Tune to 112_200, does not spam while DME still reports old freq.
    rig.nav[0] = Some(112_200);
    rig.step(&[]);
    assert_eq!(rig.dme_asks().len(), 1);
    assert_eq!(rig.dme_asks()[0].active, Some(Kilohertz(112_200.0)));
    rig.step(&[]);
    assert!(rig.dme_asks().is_empty());

    // Device catches up.
    rig.dme = Some(Rig::dme_reading(Some(112_200), true, true, Some(20.0)));
    rig.step(&[]);
    assert!(rig.dme_asks().is_empty());

    // Switch to NAV2 (111_400) via the tuning window.
    rig.press_label("DME");
    rig.step(&[Act::SmallFms(1), Act::Enter]);
    assert_eq!(rig.deck.setup().dme.follows, Follows::Second);
    assert_eq!(rig.deck.setup().dme.khz, Some(111_400));
    assert_eq!(rig.dme_asks().len(), 1);
    assert_eq!(rig.dme_asks()[0].active, Some(Kilohertz(111_400.0)));

    // Switch to HOLD; changing both NAV radios must not alter desired frequency or emit a Tune.
    rig.dme = Some(Rig::dme_reading(Some(111_400), true, true, Some(6.0)));
    rig.step(&[Act::SmallFms(1), Act::Enter]);
    assert_eq!(rig.deck.setup().dme.follows, Follows::Hold);
    rig.nav = [Some(115_000), Some(116_000)];
    rig.step(&[]);
    assert_eq!(rig.deck.setup().dme.khz, Some(111_400));
    assert!(rig.dme_asks().is_empty());
}

/// Small knob opens and moves list; ENT confirms; CLR or FMS push cancels list or exits window.
///
/// [2: CNS-116]
#[test]
fn dme_tuning_window_confirms_and_cancels_cleanly() {
    let mut rig = Rig::new();
    rig.dme = Some(Rig::dme_reading(Some(117_800), true, true, Some(43.3)));
    rig.step(&[]);

    let win = |list| {
        Some(DmeWindow {
            title: TITLE,
            has_dme: true,
            mode: Follows::First,
            list,
            adf: None,
            focus: TuningField::DmeMode,
            cursor_on: true,
        })
    };
    rig.press_label("DME");
    assert_eq!(rig.dme_window(), win(None));

    // Small knob opens list and moves selection; CLR restores former mode.
    rig.step(&[Act::SmallFms(1)]);
    assert_eq!(rig.dme_window(), win(Some(Follows::Second)));
    rig.step(&[Act::Clear]);
    assert_eq!(rig.dme_window(), win(None));
    assert_eq!(rig.deck.setup().dme.follows, Follows::First);

    // PushFms while list is open also restores former mode.
    rig.step(&[Act::SmallFms(2)]);
    assert_eq!(rig.dme_window().unwrap().list, Some(Follows::Hold));
    rig.step(&[Act::PushFms]);
    assert_eq!(rig.dme_window(), win(None));
    assert_eq!(rig.deck.setup().dme.follows, Follows::First);

    // PushFms or CLR with list closed exits the tuning window.
    rig.step(&[Act::PushFms]);
    assert_eq!(rig.dme_window(), None);
    rig.press_label("DME");
    assert!(rig.dme_window().is_some());
    rig.step(&[Act::Clear]);
    assert_eq!(rig.dme_window(), None);
}

/// DME mode and last paired frequency survive power-up via Setup.
///
/// [2: CNS-097]
#[test]
fn dme_pairing_is_restored_at_power_up() {
    let saved = Setup {
        dme: Pairing {
            follows: Follows::Hold,
            khz: Some(115_300),
        },
        ..Setup::default()
    };
    let mut rig = Rig::new();
    rig.deck.take_setup(saved);
    rig.dme = Some(Rig::dme_reading(Some(108_000), true, false, None));
    rig.step(&[]);
    assert_eq!(rig.deck.setup().dme.follows, Follows::Hold);
    assert_eq!(rig.deck.setup().dme.khz, Some(115_300));
    assert_eq!(rig.dme_asks().len(), 1);
    assert_eq!(rig.dme_asks()[0].active, Some(Kilohertz(115_300.0)));

    // Losing power on both displays clears installed/pending state while Setup::dme stays.
    let now = rig.now;
    rig.now = rig.now.after(STEP);
    let off = [1_u8, 2_u8].map(|num| {
        Message::measured(
            now,
            UnitKind::Display,
            num,
            avionics_base::readings::Display {
                picture: Reading::told(Picture::Dark),
                supply: Reading::no_data(),
            },
        )
    });
    let dark = Readings {
        displays: &off,
        ..Readings::NONE
    };
    rig.deck
        .step(
            now,
            HandedOver::new(Events::new().last(), &dark),
            &[],
            &EmptyNavDb,
        )
        .unwrap();
    assert!(rig.dme_asks().is_empty());

    // When power returns and DME reports 108_000 again, the deck asks once to restore 115_300.
    rig.step(&[]);
    assert_eq!(rig.deck.setup().dme.follows, Follows::Hold);
    assert_eq!(rig.deck.setup().dme.khz, Some(115_300));
    assert_eq!(rig.dme_asks().len(), 1);
    assert_eq!(rig.dme_asks()[0].active, Some(Kilohertz(115_300.0)));
}

/// When DME unit 1 reports a fault, its distance and frequency clear and no retune is asked.
#[test]
fn a_broken_dme_clears_distance_and_asks_no_tune() {
    let mut rig = Rig::new();
    rig.dme = Some(Rig::dme_reading(Some(117_800), true, true, Some(43.3)));
    rig.step(&[]);
    rig.press_label("PFD Opt");
    rig.press_label("DME");
    assert_eq!(rig.dme_info().unwrap().distance_nm, Some(43.3));

    // Change NAV1 to trigger a retune if the DME were healthy, while reporting DME failed.
    rig.nav[0] = Some(115_300);
    let now = rig.now;
    rig.now = rig.now.after(STEP);
    let broken_dme = [Message::measured(
        now,
        UnitKind::Dme,
        1,
        Rig::dme_reading(Some(117_800), true, true, Some(43.3)),
    )];
    let faults = [Message::measured(
        now,
        UnitKind::Dme,
        1,
        Fault {
            fault: Reading::told(FaultKind::Hardware),
        },
    )];
    let nav_msgs = [Message::measured(
        now,
        UnitKind::Nav,
        1,
        Radio {
            active: Reading::measured(
                115_300.0,
                Range::<Kilohertz>::new(108_000.0, 118_000.0).unwrap(),
            ),
            ..Radio::default()
        },
    )];
    let readings = Readings {
        radios: &nav_msgs,
        dmes: &broken_dme,
        faults: &faults,
        ..Readings::NONE
    };
    rig.deck
        .step(
            now,
            HandedOver::new(Events::new().last(), &readings),
            &[],
            &EmptyNavDb,
        )
        .unwrap();
    assert!(rig.dme_asks().is_empty());
    let info = rig.dme_info().unwrap();
    assert_eq!(info.khz, None);
    assert_eq!(info.distance_nm, None);
}
