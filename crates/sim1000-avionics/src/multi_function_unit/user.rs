// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the knob and the keys beside it do on the page with the waypoints of the crew.

use super::{MultiFunctionUnit, USER_POINTS};
use crate::around::Around;
use crate::deck::Given;
use crate::engine_strip::Counted;
use crate::unit::Act;
use crate::user_page::{here, is_on_ground};

impl MultiFunctionUnit {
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
        true
    }
}
