// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the page with the active flight plan does with the way down.

use avionics_plan::LegId;

use super::MultiFunctionUnit;
use crate::altitude_entry::CrossingAltitude;
use crate::engine_strip::Counted;
use crate::plan_work::ACTIVE_PLAN;
use crate::softkeys::levels::Row;
use crate::unit::Act;
use crate::vertical_navigation::ProfileField;

/// The softkey that begins and ends to lead the crew down. It has the first label while nobody is led.
const KEY: [&str; 2] = ["ENBL VNV", "Cncl VNV"];

/// The option of the menu that does the same. The table has the second, as the figure of the menu does.
const OPTION: [&str; 2] = ["Enable VNV", "Cancel VNV"];

/// The softkey that puts the cursor into the box below the list, and the option that does.
const BOX: [&str; 2] = ["VNV Prof", "Select VNV Profile Window"];

/// The softkey, and the option, that begins the descent here. Both have the sign of the direct-to behind the letters.
const DIRECT: &str = "VNV";

/// The label that says what the key would do.
pub(super) fn labelled(mut row: Row, counted: &Counted) -> Row {
    let [enable, cancel] = KEY;
    if counted.vertical.is_on() {
        let mut keys = row.iter_mut().flatten();
        if let Some(key) = keys.find(|key| key.label == enable) {
            key.label = cancel;
        }
    }
    row
}

impl MultiFunctionUnit {
    /// Gives the option in the open menu the label that says what it would do.
    pub(super) fn label_option(&mut self, counted: &Counted) {
        if let Some(menu) = &mut self.shown.menu {
            let [enable, cancel] = OPTION;
            let is_on = counted.vertical.is_on();
            let [from, to] = if is_on {
                [enable, cancel]
            } else {
                [cancel, enable]
            };
            menu.rename(from, to);
        }
    }

    /// Whether the softkey or the option with this label does something with the way down now. While nobody is led
    /// only the one does that begins it: 02177-03b#fig-5-57.
    pub(super) fn offers_vertical(&self, label: &str, counted: &Counted) -> bool {
        if self.shown.page != ACTIVE_PLAN || self.key.is_direct() {
            return false;
        }
        if label == DIRECT {
            return self.below(counted).is_some();
        }
        if BOX.contains(&label) {
            return counted.vertical.has_angle();
        }
        label == KEY[0] || OPTION.contains(&label)
    }

    /// Does what the softkey or the option with this label does with the way down. False: it is for something else, or
    /// does nothing now.
    pub(super) fn press_vertical(&mut self, label: &str, counted: &mut Counted) -> bool {
        if !self.offers_vertical(label, counted) {
            return false;
        }
        if label == DIRECT {
            if let Some(to) = self.below(counted) {
                self.plan.ask_down(to, counted.plan.navigation());
            }
        } else if BOX.contains(&label) {
            // There is one cursor, and the knob belongs to it.
            self.plan.leave();
            self.turned = None;
            self.field = Some(ProfileField::Rate);
        } else {
            counted.turn_vertical();
        }
        self.shown.menu = None;
        true
    }

    fn below(&self, counted: &Counted) -> Option<(LegId, CrossingAltitude)> {
        let at = self.plan.leg(counted.plan.navigation());
        counted.vertical.below(&counted.plan, at)
    }

    /// What the cursor highlights in the box. It goes with the angle that could be changed, and when the crew does
    /// something in the list: requirement VNV-105.
    pub(super) fn field(&self, counted: &Counted) -> Option<ProfileField> {
        let is_there = self.shown.page == ACTIVE_PLAN
            && counted.vertical.has_angle()
            && !self.plan.is_working();
        self.field.filter(|_| is_there)
    }

    /// Works the box while the cursor is there and no menu is over it. False: the hand is for something else.
    pub(super) fn work_box(&mut self, act: Act, counted: &mut Counted) -> bool {
        self.field = self.field(counted);
        let Some(field) = self.field.filter(|_| self.shown.menu.is_none()) else {
            return false;
        };
        match act {
            Act::LargeFms(..=-1) => self.field = Some(ProfileField::Rate),
            Act::LargeFms(1..) => self.field = Some(ProfileField::Angle),
            Act::SmallFms(clicks) => counted.vertical.change(field, clicks),
            Act::PushFms => self.field = None,
            _ => return false,
        }
        true
    }

    /// Begins the descent that the crew has just confirmed.
    pub(super) fn go_down(&mut self, counted: &mut Counted) {
        if let Some(leg) = self.plan.take_down() {
            counted.vertical.begin(&counted.plan, leg);
        }
    }
}

impl Counted {
    /// Begins to lead the crew down, or ends it.
    pub(super) fn turn_vertical(&mut self) {
        self.vertical.turn(!self.vertical.is_on());
    }
}
