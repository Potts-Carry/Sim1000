// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The distance measuring equipment: its window beside the compass, its pairing, and the tuning window.
//!
//! Not here yet: the receiver for beacons in the same tuning window, which waits on the core.

use avionics_base::readings::{Kilohertz, Readings, Unit, UnitKind};
use avionics_base::time::Time;
use avionics_base::tuning::Tune;

use crate::navigation_source::radio;
use crate::radios::Which;
use crate::setup::{Follows, Pairing};
use crate::softkeys::levels::{KeyState, Row};
use crate::tuning::whole;
use crate::unit::{Act, told};

/// The softkey in the options of the flight display that shows and hides the information window.
pub(crate) const INFO_KEY: &str = "DME";
/// The softkey in the top row of the flight display that opens and closes the tuning window.
pub(crate) const TUNING_KEY: &str = "ADF/DME";
/// What that softkey reads while only the distance measuring equipment is installed.
pub(crate) const TUNING_ALONE: &str = "DME";
/// The level of the options softkey and that of the tuning softkey.
pub(crate) const INFO_LEVEL: &str = "PFD Opt";
pub(crate) const TUNING_LEVEL: &str = "Top";
/// The heading of the tuning window while only this equipment is installed.
pub const TITLE: &str = "DME Tuning";

/// What the information window shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DmeInfo {
    /// Whether the equipment follows the first radio, the second, or holds.
    pub mode: Follows,
    /// The frequency the equipment itself reports, in kilohertz; nothing while unreceived.
    pub khz: Option<u32>,
    /// The distance to the station in nautical miles; nothing when invalid, unheard, or on another frequency.
    pub distance_nm: Option<f64>,
}

/// What the tuning window shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DmeWindow {
    /// The pairing that is in force.
    pub mode: Follows,
    /// The choice highlighted while the list is open.
    pub list: Option<Follows>,
}

/// The active frequencies of both navigation radios, in kilohertz.
pub(crate) fn nav_frequencies(readings: &Readings<'_>, now: Time) -> [Option<u32>; 2] {
    [Which::First, Which::Second].map(|which| radio(readings, which, now).active.valid().map(whole))
}

/// What the deck knows of the distance measuring equipment.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Dme {
    /// It has been heard from at least once since power came on.
    installed: bool,
    /// The crew wants the information window shown.
    shown: bool,
    reported_khz: Option<u32>,
    distance_nm: Option<f64>,
    /// The frequency last asked of the equipment while it stays different.
    asked: Option<u32>,
    /// The frequency to ask for after this step alone.
    pending: Option<u32>,
}

impl Dme {
    /// Shows or hides the information window.
    pub(crate) const fn press_info(&mut self) {
        if self.installed {
            self.shown = !self.shown;
        }
    }

    /// How its softkey stands on `level`, if this is one of its keys.
    pub(crate) fn state(&self, level: &str, label: &str) -> Option<KeyState> {
        if level == INFO_LEVEL && label == INFO_KEY {
            return Some(if !self.installed {
                KeyState::Missing
            } else if self.shown {
                KeyState::On
            } else {
                KeyState::Ready
            });
        }
        if level == TUNING_LEVEL && label == TUNING_KEY {
            return Some(if self.installed {
                KeyState::Ready
            } else {
                KeyState::Missing
            });
        }
        None
    }

    /// Renames the tuning softkey once this equipment is installed, since no receiver for beacons is.
    pub(crate) fn name_key(&self, row: &mut Row) {
        if !self.installed {
            return;
        }
        for key in row.iter_mut().flatten() {
            if key.label == TUNING_KEY {
                key.label = TUNING_ALONE;
            }
        }
    }

    /// Reads the equipment and the paired navigation radio, and asks once when they differ.
    pub(crate) fn hear(&mut self, now: Time, readings: &Readings<'_>, pairing: &mut Pairing) {
        self.pending = None;
        let seen = readings.dmes.iter().any(|message| {
            let unit = message.from().unit();
            unit.kind == UnitKind::Dme && unit.number == 1
        });
        if seen {
            self.installed = true;
        }
        if !self.installed {
            return;
        }
        pairing.follow(nav_frequencies(readings, now));
        let unit = told(readings.dmes, UnitKind::Dme, 1, now);
        let is_on = unit.is_on.known();
        if is_on == Some(false) {
            self.reported_khz = None;
            self.distance_nm = None;
            self.asked = None;
            return;
        }
        self.reported_khz = unit.khz.valid().map(whole);
        let matches = pairing
            .khz
            .is_none_or(|want| self.reported_khz == Some(want));
        let hears = unit.is_heard.known() == Some(true);
        self.distance_nm = (hears && matches)
            .then(|| unit.distance.valid().map(|nm| nm.0))
            .flatten()
            .filter(|nm| *nm >= 0.0);
        let Some(want) = pairing.khz else {
            self.asked = None;
            return;
        };
        if self.reported_khz == Some(want) {
            self.asked = None;
        } else if self.asked != Some(want) {
            self.asked = Some(want);
            self.pending = Some(want);
        }
    }

    /// What the last step asks of the equipment, if anything.
    pub(crate) fn ask(&self) -> Option<Tune> {
        self.pending.map(|khz| Tune {
            radio: Unit {
                kind: UnitKind::Dme,
                number: 1,
            },
            active: Some(Kilohertz(f64::from(khz))),
            standby: None,
        })
    }

    /// Forgets what was asked, so that the next step asks again if needed.
    pub(crate) const fn forget(&mut self) {
        self.pending = None;
        self.asked = None;
    }

    /// What the information window shows, if it is open and the equipment is installed.
    pub(crate) const fn shown(&self, pairing: Pairing) -> Option<DmeInfo> {
        if self.installed && self.shown {
            Some(DmeInfo {
                mode: pairing.follows,
                khz: self.reported_khz,
                distance_nm: self.distance_nm,
            })
        } else {
            None
        }
    }
}

/// What the crew is doing in the tuning window on one flight display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Work {
    is_open: bool,
    list: Option<Follows>,
}

impl Work {
    /// Whether the window is open.
    pub(crate) const fn is_open(&self) -> bool {
        self.is_open
    }

    /// Opens the window with the list closed.
    pub(crate) const fn open(&mut self) {
        self.is_open = true;
        self.list = None;
    }

    /// Closes the window and drops any choice not yet confirmed.
    pub(crate) const fn close(&mut self) {
        self.is_open = false;
        self.list = None;
    }

    /// Works a hand while the window is open.
    pub(crate) fn work(&mut self, act: Act, pairing: &mut Pairing, nav: [Option<u32>; 2]) {
        match act {
            Act::SmallFms(clicks) if clicks != 0 => {
                let from = self.list.unwrap_or(pairing.follows);
                self.list = Some(from.stepped(clicks));
            }
            Act::Enter => {
                if let Some(selected) = self.list.take() {
                    pairing.follows = selected;
                    pairing.follow(nav);
                }
            }
            Act::Clear | Act::PushFms => {
                if self.list.is_some() {
                    self.list = None;
                } else {
                    self.is_open = false;
                }
            }
            _ => {}
        }
    }

    /// What the window shows while it is open.
    pub(crate) const fn window(&self, pairing: Pairing) -> Option<DmeWindow> {
        if self.is_open {
            Some(DmeWindow {
                mode: pairing.follows,
                list: self.list,
            })
        } else {
            None
        }
    }
}
