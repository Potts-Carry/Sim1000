// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the knob and the keys beside it do on the page with the satellite receivers.

use super::MultiFunctionUnit;
use crate::engine_strip::Counted;
use crate::unit::Act;

impl MultiFunctionUnit {
    /// Works that page while it is open and no menu is over it. False: the hand is for something else.
    pub(super) fn work_receivers(&mut self, act: Act, counted: &mut Counted) -> bool {
        let is_done = self.shown.menu.is_none() && self.gps.hand(act, counted);
        if is_done && act == Act::PushFms {
            // The knob belongs to the cursor now, and no longer to the window of the pages.
            self.turned = None;
        }
        is_done
    }
}
