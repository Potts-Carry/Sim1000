// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The fields of the second page.

use crate::setup::{Audio, PageNavigation, Voice};

/// A field in the box for the way from page to page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd)]
pub enum PageField {
    /// Whether the first click goes to another page.
    FirstClick,
    /// How long the window of the page groups stays.
    Timeout,
}

/// A field in the box for what is heard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd)]
pub enum AudioField {
    /// The voice of the alerts.
    Voice,
    /// Whether the pilot hears each radio from a side of its own.
    PilotSpatial,
    /// Whether the two sides are exchanged for the pilot.
    PilotSwap,
    /// The first of the two for the copilot.
    CopilotSpatial,
    /// The second of the two for the copilot.
    CopilotSwap,
}

impl PageField {
    /// What the small ring does here, at once: the guide has no `ENT` for this box.
    pub(super) fn turn(self, set: &mut PageNavigation, clicks: i8) {
        match self {
            Self::FirstClick => set.changes_at_once = clicks > 0,
            Self::Timeout => set.lengthen(clicks),
        }
    }
}

impl AudioField {
    /// Chooses with the small ring. All of them wait for `ENT`: 02177-03b#s1-4-audio-alerts,
    /// 02177-03b#s4-5-enabling-disabling-3d-audio.
    pub(super) const fn turn(self, set: &mut Audio, clicks: i8) {
        let is_on = clicks > 0;
        match self {
            Self::Voice if is_on => set.voice = Voice::Male,
            Self::Voice => set.voice = Voice::Female,
            Self::PilotSpatial => set.pilot.is_spatial = is_on,
            Self::PilotSwap => set.pilot.is_swapped = is_on,
            Self::CopilotSpatial => set.copilot.is_spatial = is_on,
            Self::CopilotSwap => set.copilot.is_swapped = is_on,
        }
    }

    /// Puts what is chosen here, and nothing else of it, into what counts.
    pub(super) const fn put(self, chosen: &Audio, to: &mut Audio) {
        match self {
            Self::Voice => to.voice = chosen.voice,
            Self::PilotSpatial => to.pilot.is_spatial = chosen.pilot.is_spatial,
            Self::PilotSwap => to.pilot.is_swapped = chosen.pilot.is_swapped,
            Self::CopilotSpatial => to.copilot.is_spatial = chosen.copilot.is_spatial,
            Self::CopilotSwap => to.copilot.is_swapped = chosen.copilot.is_swapped,
        }
    }
}
