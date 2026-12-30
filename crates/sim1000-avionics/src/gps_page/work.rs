// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew does on the page.
//!
//! The receiver that it looks at stays while the display has power, and the cursor goes with the page. Basis: assumed.

use super::{GpsPage, page};
use crate::deck::Given;
use crate::engine_strip::Counted;
use crate::integrity::augmentation::Service;
use crate::unit::Act;

/// The title of the page.
const TITLE: &str = "GPS Status";
/// The keys of the receivers, and the options of the menu, whose words are assumed.
const RECEIVERS: [(&str, u8); 2] = [("GPS1", 1), ("GPS2", 2)];
/// The key of the box with the services.
const SERVICES_KEY: &str = "SBAS";

/// What the display remembers of the page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Work {
    is_open: bool,
    receiver: u8,
    cursor: Option<Service>,
}

impl Default for Work {
    fn default() -> Self {
        Self {
            is_open: false,
            receiver: 1,
            cursor: None,
        }
    }
}

fn receiver(label: &str) -> Option<u8> {
    let its = RECEIVERS.iter().find(|(name, _)| *name == label);
    its.map(|(_, number)| *number)
}

impl Work {
    /// The page with this title is opened.
    pub(crate) fn turn_to(&mut self, title: &str) {
        self.is_open = title == TITLE;
        self.cursor = None;
    }

    pub(crate) fn page(&self, given: Given<'_>, counted: &Counted) -> Option<GpsPage> {
        self.is_open
            .then(|| page(given, counted, self.receiver, self.cursor))
    }

    /// Whether a softkey is on. None: it is no key of this page that does something.
    pub(crate) fn has(&self, label: &str) -> Option<bool> {
        if !self.is_open {
            return None;
        }
        if label == SERVICES_KEY {
            // The other box, for a place at a time to come, is not here yet.
            return Some(true);
        }
        receiver(label).map(|number| number == self.receiver)
    }

    /// Whether an option of the menu is one of this page that can be chosen now: the receiver that is not looked at.
    pub(crate) fn offers(&self, option: &str) -> bool {
        self.is_open && receiver(option).is_some_and(|number| number != self.receiver)
    }

    /// Does what this softkey or this option of the menu says. False: that is not of this page.
    pub(crate) fn work(&mut self, label: &str) -> bool {
        match receiver(label).filter(|_| self.is_open) {
            Some(number) => self.receiver = number,
            None => return self.is_open && label == SERVICES_KEY,
        }
        true
    }

    /// Does what a hand on the knob or a key beside it does there while no menu is open. False: it is for something else.
    pub(crate) fn hand(&mut self, act: Act, counted: &mut Counted) -> bool {
        if !self.is_open {
            return false;
        }
        match (act, self.cursor) {
            (Act::PushFms, None) => self.cursor = Service::ALL.first().copied(),
            (Act::PushFms, Some(_)) => self.cursor = None,
            (Act::LargeFms(clicks), Some(service)) => {
                let place = Service::ALL.iter().position(|one| *one == service);
                let to = place.unwrap_or_default();
                let to = to.saturating_add_signed(clicks.into());
                let to = to.min(Service::ALL.len().saturating_sub(1));
                self.cursor = Service::ALL.get(to).copied();
            }
            // The small ring has nothing to choose here.
            (Act::SmallFms(_), Some(_)) => {}
            (Act::Enter, Some(service)) => counted.augmentation.services.turn(service),
            _ => return false,
        }
        true
    }
}
