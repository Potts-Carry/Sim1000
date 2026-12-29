// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The menu of the window.

use super::DirectTo;
use crate::around::Around;
use crate::flight_plan::FlightPlan;
use crate::menu::{Menu, MenuOption};

/// What it offers, from the top. The order is assumed: requirement VNV-108.
const CLEAR: &str = "Clear Vertical Constraints";
const CANCEL: &str = "Cancel Direct-To NAV";

/// The menu while it is open: the option to which the knob has gone, or none yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Options(Option<&'static str>);

impl DirectTo {
    /// The menu as it is now. What the knob has highlighted stays so while it can be chosen, and otherwise it is the
    /// first that can.
    pub(super) fn options(&self, plan: &FlightPlan) -> Option<Menu> {
        let Options(at) = self.menu?;
        let options = [
            (CLEAR, self.crossing(plan).altitude.is_some()),
            (CANCEL, plan.is_direct()),
        ];
        let options = options.map(|(label, is_available)| MenuOption {
            label,
            is_available,
        });
        let can_be = || options.iter().filter(|option| option.is_available);
        let chosen = can_be().find(|option| Some(option.label) == at);
        let chosen = chosen.or_else(|| can_be().next());
        let line = chosen.and_then(|chosen| options.iter().position(|option| option == chosen));
        Some(Menu::new(options, line))
    }

    /// Turns the knob while the menu is open.
    pub(super) fn turn_options(&mut self, clicks: i8, plan: &FlightPlan) {
        if let Some(mut menu) = self.options(plan) {
            menu.turn(clicks);
            self.menu = Some(Options(menu.chosen()));
        }
    }

    /// Does what is highlighted. The menu stays while nothing in it can be chosen. False: the window closes with it.
    pub(super) fn choose_option(&mut self, around: &mut Around<'_>) -> bool {
        let chosen = self.options(around.plan).and_then(|menu| menu.chosen());
        match chosen {
            Some(CLEAR) => {
                self.clear_crossing(around);
                self.menu = None;
                true
            }
            Some(_) => !around.plan.cancel_direct(around.here),
            None => true,
        }
    }
}
