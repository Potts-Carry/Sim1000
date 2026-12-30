// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What a host keeps and lends to a step.

use avionics_base::outlook::{Asked, Outlook};

use super::Given;
use crate::checklists::Checklists;
use crate::engine_strip::Counted;
use crate::map::{Layers, Maps};
use crate::setup::profiles::ProfileCard;
use crate::stored_plans::StoredPlans;
use crate::traffic::TrafficFeed;

/// What the crew works with besides what the deck has in it, and what is too large for a copy of that.
#[derive(Debug, Default)]
pub struct Lent<'a> {
    /// The flight plans that are stored. None: there is no memory for them, and nothing can be stored.
    pub stored: Option<&'a mut StoredPlans>,
    /// The checklists of the aircraft, the same for as long as it has power. None: it has none.
    pub checklists: Option<&'a Checklists>,
    /// The aircraft has a file for checklists, and it cannot be used.
    pub has_bad_checklists: bool,
    /// There is a card, and what [`Deck::log`](super::Deck::log) gives is written to it.
    pub has_card: bool,
    /// How far the dimmer of the avionics is turned up: the share of the most that it can be. None: nobody tells of one.
    pub dimmer: Option<f32>,
    /// What lies on the maps. It follows from the deck and the database and is drawn anew when they are others, but
    /// not all of it in one step: a deck that goes on gets the same again. None: the maps are empty.
    pub layers: Option<&'a mut Layers>,
    /// What tells what the satellites will give at another place and time. It gives the same answer to the same
    /// question, and a step asks it once at most. None: nobody knows their ways.
    pub almanac: Option<Almanac>,
    /// Traffic receiver health, service level, and targets for this step.
    pub traffic: Option<&'a TrafficFeed<'a>>,
    /// The crew profile files on the card in the top slot of the multi-function display.
    pub profile_card: Option<&'a mut (dyn ProfileCard + 'static)>,
}

/// Works out what a satellite receiver will have there and then. None: it cannot.
pub type Almanac = fn(Asked) -> Option<Outlook>;

impl Lent<'_> {
    /// The same for a part of the step.
    pub(crate) fn again(&mut self) -> Lent<'_> {
        Lent {
            stored: self.stored.as_deref_mut(),
            checklists: self.checklists,
            has_bad_checklists: self.has_bad_checklists,
            has_card: self.has_card,
            dimmer: self.dimmer,
            layers: self.layers.as_deref_mut(),
            almanac: self.almanac,
            traffic: self.traffic,
            profile_card: self
                .profile_card
                .as_mut()
                .map(|card| &mut **card as &mut (dyn ProfileCard + 'static)),
        }
    }

    /// Nothing lies on the maps any more.
    pub(super) fn clear_maps(&mut self) {
        if let Some(layers) = self.layers.as_deref_mut() {
            layers.clear();
        }
    }

    /// Goes on with the ranges of the maps and with what lies on them.
    pub(super) fn draw_maps(&mut self, given: Given<'_>, counted: &mut Counted) {
        Maps::zoom(given, counted);
        if let Some(layers) = self.layers.as_deref_mut() {
            layers.follow(given, counted);
        }
    }
}
