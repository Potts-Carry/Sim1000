// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the knob, the keys beside it and the softkeys do on the page with the waypoints of the crew.

use super::{MultiFunctionUnit, USER_POINTS};
use crate::around::Around;
use crate::deck::Given;
use crate::engine_strip::Counted;
use crate::unit::Act;
use crate::user_page::{Offer, here, is_on_ground};

impl MultiFunctionUnit {
    /// Presses the softkey with this label, if it is one of that page.
    pub(super) fn press_user(&mut self, label: &str, given: Given<'_>, counted: &mut Counted) {
        if let Some(offer) = self.offer(label, counted) {
            self.shown.menu = None;
            self.user.take(offer, &mut Around::of(given, counted));
            self.user.stand(&counted.points);
        }
    }

    /// What this softkey does on that page. None: it is not open, or the key does nothing now.
    pub(super) fn offer(&self, label: &str, counted: &Counted) -> Option<Offer> {
        let is_free = self.shown.page == USER_POINTS && !self.key.is_open();
        // No key does what needs the place of the aircraft.
        let offer = || self.user.offers(label, &counted.points, (None, false));
        is_free.then(offer).flatten()
    }

    /// Works that page while it is open and no menu is over it. False: the hand is for something else.
    pub(super) fn work_user(&mut self, act: Act, given: Given<'_>, counted: &mut Counted) -> bool {
        if self.shown.page != USER_POINTS || self.shown.menu.is_some() {
            return false;
        }
        let has_cursor = self.user.has_cursor();
        let format = counted.setup.units.position;
        let mut around = Around::of(given, counted);
        match act {
            Act::PushFms => {
                self.user.push();
                self.turned = None;
            }
            Act::LargeFms(clicks) if has_cursor => self.user.large(clicks, &around),
            Act::SmallFms(clicks) if has_cursor => self.user.small(clicks, &around, format),
            Act::Enter if has_cursor => {
                let (now, readings) = (given.now, given.readings);
                let (at, on_ground) = (here(readings, now), is_on_ground(readings, now));
                self.user.enter(&mut around, at, on_ground, format);
            }
            Act::Clear => {
                self.clear_held = Some(given.now);
                self.user.clear(around.points);
            }
            _ => return false,
        }
        self.user.stand(&counted.points);
        true
    }
}
