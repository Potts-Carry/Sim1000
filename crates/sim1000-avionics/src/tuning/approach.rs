// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The frequency of an approach goes into the radios by itself.

use avionics_base::time::Time;

use super::{Kind, Tuning};
use crate::approach_radio::ApproachEvent;
use crate::load_frequency::Place;
use crate::navigation_source::Source;
use crate::radios::Which;

impl Tuning {
    /// Tunes both radios to navigate by for an approach on so many kilohertz, once: 02177-03b#tab-4-1. The one by whose
    /// signal the aircraft is flown keeps its frequency until the approach is flown, and has that of the approach ready
    /// meanwhile. A radio that cannot be reached then is not asked again later: assumed.
    pub(crate) fn tune_for(&mut self, approach: Option<(ApproachEvent, u32)>, now: Time) {
        let Some((event, khz)) = approach else {
            return;
        };
        for radio in [Which::First, Which::Second] {
            let is_flown_by = self.source == Source::Radio(radio);
            let is_active = event == ApproachEvent::Activated || !is_flown_by;
            self.load((Kind::Nav, khz), Place { radio, is_active }, now);
        }
    }
}
