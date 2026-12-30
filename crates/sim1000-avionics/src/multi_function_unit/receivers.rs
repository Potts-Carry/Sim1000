// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the knob and the keys beside it do on the page with the satellite receivers.

use super::MultiFunctionUnit;
use crate::deck::{Almanac, Given};
use crate::engine_strip::Counted;
use crate::unit::Act;

impl MultiFunctionUnit {
    /// Works that page while it is open and no menu is over it. False: the hand is for something else.
    pub(super) fn work_receivers(
        &mut self,
        act: Act,
        given: Given<'_>,
        counted: &mut Counted,
    ) -> bool {
        let is_done = self.shown.menu.is_none() && self.gps.hand(act, given, counted);
        match act {
            // The knob belongs to the cursor now, and no longer to the window of the pages.
            Act::PushFms if is_done => self.turned = None,
            // Held, the key goes on to lead to the map.
            Act::Clear if is_done => self.clear_held = Some(given.now),
            _ => {}
        }
        is_done
    }

    /// Lets that page go on with what it works out by the almanac.
    pub(crate) fn foresee(
        &mut self,
        given: Given<'_>,
        counted: &Counted,
        almanac: Option<Almanac>,
    ) {
        self.gps.foresee(given, counted, almanac);
    }
}
