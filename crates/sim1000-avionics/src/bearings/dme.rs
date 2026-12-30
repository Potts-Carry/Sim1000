// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The distance measuring equipment and shared tuning window with the automatic direction finder.

use avionics_base::readings::{Kilohertz, Readings, Unit, UnitKind};
use avionics_base::time::Time;
use avionics_base::tuning::Tune;

use super::adf::{self, Adf, AdfWindow, DIGITS, TuningField, turn_digit};
use crate::navigation_source::radio;
use crate::radios::Which;
use crate::setup::{Follows, Pairing};
use crate::softkeys::levels::{KeyState, Row};
use crate::tuning::whole;
use crate::unit::{Act, has_broken, told};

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
    /// Heading matching the installed equipment (`ADF/DME Tuning`, `ADF Tuning`, or `DME Tuning`).
    pub title: &'static str,
    /// Whether the distance measuring equipment row is shown.
    pub has_dme: bool,
    /// The pairing that is in force.
    pub mode: Follows,
    /// The choice highlighted while the list is open.
    pub list: Option<Follows>,
    /// The automatic direction finder section, when installed.
    pub adf: Option<AdfWindow>,
    /// Which field carries the cursor.
    pub focus: TuningField,
    /// Whether the cursor is active.
    pub cursor_on: bool,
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
    /// Whether the equipment has been heard from since power came on.
    pub(crate) const fn is_installed(&self) -> bool {
        self.installed
    }

    /// Shows or hides the information window.
    pub(crate) const fn press_info(&mut self) {
        if self.installed {
            self.shown = !self.shown;
        }
    }

    /// How its softkey stands on `level`, considering whether the beacon receiver is installed too.
    pub(crate) fn state(&self, has_adf: bool, level: &str, label: &str) -> Option<KeyState> {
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
            return Some(if self.installed || has_adf {
                KeyState::Ready
            } else {
                KeyState::Missing
            });
        }
        None
    }

    /// Renames the tuning softkey according to which of the two units are installed.
    pub(crate) fn name_key(&self, has_adf: bool, row: &mut Row) {
        let label = match (has_adf, self.installed) {
            (true, true) => TUNING_KEY,
            (true, false) => adf::KEY_ALONE,
            (false, true) => TUNING_ALONE,
            (false, false) => return,
        };
        for key in row.iter_mut().flatten() {
            if key.label == TUNING_KEY {
                key.label = label;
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
        if has_broken(readings, UnitKind::Dme, 1, now) || is_on == Some(false) {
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
    cursor_on: bool,
    focus: TuningField,
    edit_digit: Option<u8>,
    draft_khz: Option<u32>,
    list: Option<Follows>,
}

impl Work {
    /// Whether the window is open.
    pub(crate) const fn is_open(&self) -> bool {
        self.is_open
    }

    /// Opens the window with the cursor on standby ADF frequency (when installed) or DME mode.
    pub(crate) const fn open(&mut self, has_adf: bool) {
        self.is_open = true;
        self.cursor_on = true;
        self.focus = if has_adf {
            TuningField::Standby
        } else {
            TuningField::DmeMode
        };
        self.edit_digit = None;
        self.draft_khz = None;
        self.list = None;
    }

    /// Closes the window and drops any choice not yet confirmed.
    pub(crate) const fn close(&mut self) {
        self.is_open = false;
        self.cursor_on = false;
        self.edit_digit = None;
        self.draft_khz = None;
        self.list = None;
    }

    /// Works a hand while the window is open.
    pub(crate) fn work(
        &mut self,
        act: Act,
        (pairing, nav): (&mut Pairing, [Option<u32>; 2]),
        (adf, has_dme): (&mut Adf, bool),
    ) {
        let has_adf = adf.is_installed();
        match act {
            Act::PushFms => {
                if self.list.is_some() {
                    self.list = None;
                } else if self.edit_digit.is_some() {
                    self.edit_digit = None;
                    self.draft_khz = None;
                } else if has_adf {
                    self.cursor_on = !self.cursor_on;
                } else {
                    self.close();
                }
            }
            Act::Clear => self.work_clear(adf),
            Act::LargeFms(clicks) if clicks != 0 && self.cursor_on => {
                if let Some(pos) = self.edit_digit {
                    let last = DIGITS.saturating_sub(1);
                    let next = i16::from(pos).saturating_add(i16::from(clicks));
                    self.edit_digit = Some(next.clamp(0, i16::from(last)) as u8);
                } else {
                    self.focus = self.focus.stepped(clicks, has_adf, has_dme);
                }
            }
            Act::SmallFms(clicks) if clicks != 0 && self.cursor_on => {
                self.work_small(clicks, pairing, adf);
            }
            Act::Enter if self.cursor_on => self.work_enter(pairing, nav, adf),
            _ => {}
        }
    }

    fn work_clear(&mut self, adf: &mut Adf) {
        if self.list.is_some() {
            self.list = None;
        } else if self.edit_digit.is_some() {
            self.edit_digit = None;
            self.draft_khz = None;
        } else if self.cursor_on
            && adf.is_installed()
            && self.focus == TuningField::Standby
            && adf.standby_khz() != 0
        {
            adf.clear_standby();
        } else {
            self.close();
        }
    }

    fn work_small(&mut self, clicks: i8, pairing: &mut Pairing, adf: &mut Adf) {
        match self.focus {
            TuningField::Standby => {
                let pos = self.edit_digit.unwrap_or(0);
                let base = self.draft_khz.unwrap_or_else(|| adf.standby_khz());
                self.edit_digit = Some(pos);
                self.draft_khz = Some(turn_digit(base, pos, clicks));
            }
            TuningField::Mode => adf.step_mode(clicks),
            TuningField::Volume => adf.step_volume(clicks),
            TuningField::DmeMode => {
                let from = self.list.unwrap_or(pairing.follows);
                self.list = Some(from.stepped(clicks));
            }
        }
    }

    fn work_enter(&mut self, pairing: &mut Pairing, nav: [Option<u32>; 2], adf: &mut Adf) {
        match self.focus {
            TuningField::Standby => {
                if let Some(draft) = self.draft_khz.take() {
                    self.edit_digit = None;
                    let _ok: bool = adf.set_standby(draft);
                } else {
                    adf.swap();
                }
            }
            TuningField::DmeMode => {
                if let Some(selected) = self.list.take() {
                    pairing.follows = selected;
                    pairing.follow(nav);
                }
            }
            TuningField::Mode | TuningField::Volume => {}
        }
    }

    /// What the window shows while it is open.
    pub(crate) const fn window(
        &self,
        pairing: Pairing,
        adf: &Adf,
        has_dme: bool,
    ) -> Option<DmeWindow> {
        if !self.is_open {
            return None;
        }
        let has_adf = adf.is_installed();
        let title = match (has_adf, has_dme) {
            (true, true) => adf::TITLE_BOTH,
            (true, false) => adf::TITLE_ALONE,
            _ => TITLE,
        };
        let adf_view = if has_adf {
            Some(adf.window(self.edit_digit, self.draft_khz))
        } else {
            None
        };
        Some(DmeWindow {
            title,
            has_dme,
            mode: pairing.follows,
            list: self.list,
            adf: adf_view,
            focus: self.focus,
            cursor_on: self.cursor_on,
        })
    }
}
