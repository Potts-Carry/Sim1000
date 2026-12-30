// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Owned traffic feed supplied by a host between steps.

use sim1000_avionics::traffic::{ReceiverState, Traffic, TrafficFeed, TrafficService};

/// Owned copy of traffic receiver health, service level, and targets for a host to pass across steps.
#[derive(Debug, Clone, PartialEq)]
pub struct TrafficInput {
    /// Receiver health.
    pub receiver: ReceiverState,
    /// Available traffic service level.
    pub service: TrafficService,
    /// Targets heard on this step.
    pub targets: Vec<Traffic>,
}

impl Default for TrafficInput {
    fn default() -> Self {
        Self {
            receiver: ReceiverState::Operating,
            service: TrafficService::Full,
            targets: Vec::new(),
        }
    }
}

impl TrafficInput {
    /// Borrows this input as a [`TrafficFeed`] for [`Deck::step_with`](sim1000_avionics::deck::Deck::step_with).
    #[must_use]
    pub fn as_feed(&self) -> TrafficFeed<'_> {
        TrafficFeed {
            receiver: self.receiver,
            service: self.service,
            targets: &self.targets,
        }
    }
}
