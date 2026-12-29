// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the page with the active flight plan does with the way down.

use super::MultiFunctionUnit;
use crate::engine_strip::Counted;
use crate::softkeys::levels::Row;

/// The softkey that begins and ends to lead the crew down. It has the first label while nobody is led.
const KEY: [&str; 2] = ["ENBL VNV", "Cncl VNV"];

/// The option of the menu that does the same. The table has the second, as the figure of the menu does.
const OPTION: [&str; 2] = ["Enable VNV", "Cancel VNV"];

/// Whether the key with this label is that one.
pub(super) fn is_key(label: &str) -> bool {
    label == KEY[0]
}

/// Whether the option with this label is that one, by the table and as it stands in the menu.
pub(super) fn is_option(label: &str) -> bool {
    OPTION.contains(&label)
}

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
}

impl Counted {
    /// Begins to lead the crew down, or ends it.
    pub(super) fn turn_vertical(&mut self) {
        self.vertical.turn(!self.vertical.is_on());
    }
}
