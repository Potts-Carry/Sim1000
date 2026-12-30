// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What a host keeps and lends to a step.

use crate::checklists::Checklists;
use crate::stored_plans::StoredPlans;

/// What the crew works with besides what the deck has in it, and what is too large for a copy of that.
#[derive(Debug, Default)]
pub struct Lent<'a> {
    /// The flight plans that are stored. None: there is no memory for them, and nothing can be stored.
    pub stored: Option<&'a mut StoredPlans>,
    /// The checklists of the aircraft, the same for as long as it has power. None: it has none.
    pub checklists: Option<&'a Checklists>,
    /// There is a card, and what [`Deck::log`](super::Deck::log) gives is written to it.
    pub has_card: bool,
}

impl Lent<'_> {
    /// The same for a part of the step.
    pub(crate) fn again(&mut self) -> Lent<'_> {
        Lent {
            stored: self.stored.as_deref_mut(),
            checklists: self.checklists,
            has_card: self.has_card,
        }
    }
}
