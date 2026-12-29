// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the knob and the keys beside it do on the page that works out a trip.

use super::MultiFunctionUnit;
use crate::deck::Given;
use crate::engine_strip::Counted;
use crate::stored_plans::StoredPlans;
use crate::unit::Act;

impl MultiFunctionUnit {
    /// Works that page while it is open and no menu is over it. False: the hand is for something else.
    pub(super) fn work_trip(
        &mut self,
        act: Act,
        given: Given<'_>,
        counted: &Counted,
        stored: Option<&StoredPlans>,
    ) -> bool {
        if !self.trip.is_open() || self.shown.menu.is_some() {
            return false;
        }
        let has_cursor = self.trip.has_cursor();
        let index = given.index(&counted.points, &counted.plan);
        match act {
            Act::PushFms => {
                self.trip.push();
                self.turned = None;
            }
            Act::LargeFms(clicks) if has_cursor => self.trip.large(clicks, index),
            Act::SmallFms(clicks) if has_cursor => {
                self.trip.small(clicks, index, counted, stored);
            }
            Act::Enter if has_cursor => self.trip.enter(index, counted),
            Act::Clear => {
                self.clear_held = Some(given.now);
                self.trip.clear();
            }
            _ => return false,
        }
        true
    }
}
